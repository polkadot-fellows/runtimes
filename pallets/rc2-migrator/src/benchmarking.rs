// Copyright (C) Parity Technologies (UK) Ltd.
// SPDX-License-Identifier: Apache-2.0

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// 	http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Benchmarks of `pallet-rc2-migrator`: its calls, its transaction extension, the blocks of its
//! stage machine that do one fixed thing, and the units of work a data stage spends its
//! [`WorkBudget`] on.
//!
//! A unit of work is measured on the heaviest item of its kind, alone in its map, by running the
//! stage's own loop over it. So the weight of a unit covers reading the item as well as working
//! on it.

use crate::{
	accounts::{AccountsMigrator, ExpectedReserve},
	proxy::ProxyMigrator,
	sweep::SweepMigrator,
	*,
};
use codec::Encode;
use frame_benchmarking::{account, v2::*};
use frame_support::{
	dispatch::{DispatchInfo, GetDispatchInfo, PostDispatchInfo},
	traits::{
		fungible::{Inspect, Mutate},
		Hooks, IsSubType, LockableCurrency, ReservableCurrency, WithdrawReasons,
	},
	BoundedVec,
};
use frame_system::RawOrigin;
use migrator_types::PortableProxyDelegate;
use pallet_proxy::ProxyDefinition;
use sp_runtime::traits::{
	AsSystemOriginSigner, AsTransactionAuthorizedOrigin, DispatchTransaction, Dispatchable, Zero,
};

type Balances<T> = pallet_balances::Pallet<T>;
type RuntimeCallOf<T> = <T as frame_system::Config>::RuntimeCall;

/// The Relay Chain's limit on the size of a downward message, on the live networks.
const MAX_DOWNWARD_MESSAGE_SIZE: u32 = 51_200;

/// A balance that covers any deposit a benchmark has an account pay.
const PLENTY: u128 = 1 << 90;

/// `pallet-xcm`'s default XCM version. The router needs it to write a message for a chain whose
/// version it does not know.
#[frame_support::storage_alias(verbatim)]
type SafeXcmVersion = StorageValue<XcmPallet, u32>;

/// Let this chain send to the Coretime chain and to Asset Hub.
fn open_downward_queues<T: Config>() {
	configuration::ActiveConfig::<T>::mutate(|config| {
		config.max_downward_message_size = MAX_DOWNWARD_MESSAGE_SIZE
	});
	for para in [T::CtParaId::get(), T::AhParaId::get()] {
		T::SendXcm::ensure_successful_delivery(Some(Location::new(0, [Parachain(para)])));
	}
	SafeXcmVersion::put(XCM_VERSION);
}

/// Book the total issuance as kept on this chain, which is what a block of the data stages
/// checks before anything else. To call once the benchmark has minted what it needs.
fn settle_ledger<T: Config>() {
	RcMigratedBalance::<T>::mutate(|migrated| {
		migrated.kept = pallet_balances::TotalIssuance::<T>::get();
	});
}

/// Run the stage machine for one block.
fn run_block<T: Config>() {
	let now = frame_system::Pallet::<T>::block_number();
	<Pallet<T> as Hooks<BlockNumberFor<T>>>::on_initialize(now);
}

/// Set a manager, the origin the calls are expected from.
fn manager<T: Config>() -> T::AccountId {
	let who: T::AccountId = account("manager", 0, 0);
	Manager::<T>::put(&who);
	who
}

fn fund<T: Config>(who: &T::AccountId, amount: u128) {
	<Balances<T> as Mutate<T::AccountId>>::set_balance(who, amount);
}

fn existential_deposit<T: Config>() -> u128 {
	<Balances<T> as Inspect<T::AccountId>>::minimum_balance()
}

/// The proxy permission that is `Any` on the Coretime chain: the one a pure proxy is created
/// with.
fn any_proxy_type<T: Config>() -> Result<<T as pallet_proxy::Config>::ProxyType, BenchmarkError> {
	let any = <T as pallet_proxy::Config>::ProxyType::default();
	if AccountsMigrator::<T>::portable(&any) != Some(PortableProxyType::Any) {
		return Err(BenchmarkError::Stop("the default proxy type is expected to be `Any`"));
	}
	Ok(any)
}

/// As many definitions as a proxy entry holds, all `Any`.
fn full_proxy_set<T: Config>(
	any: &<T as pallet_proxy::Config>::ProxyType,
) -> BoundedVec<accounts::ProxyDefinitionOf<T>, <T as pallet_proxy::Config>::MaxProxies> {
	let definitions: Vec<_> = (0..<T as pallet_proxy::Config>::MaxProxies::get())
		.map(|i| ProxyDefinition {
			delegate: account("delegate", i, 0),
			proxy_type: any.clone(),
			delay: Zero::zero(),
		})
		.collect();
	BoundedVec::truncate_from(definitions)
}

/// An account of this chain, as a claimer of trapped assets.
fn claimer() -> Location {
	Location::new(0, [Junction::AccountId32 { network: None, id: [1; 32] }])
}

#[benchmarks(where
	T: Send + Sync,
	RuntimeCallOf<T>: From<Call<T>>
		+ IsSubType<Call<T>>
		+ GetDispatchInfo
		+ Dispatchable<Info = DispatchInfo, PostInfo = PostDispatchInfo>,
	<RuntimeCallOf<T> as Dispatchable>::RuntimeOrigin:
		AsSystemOriginSigner<T::AccountId> + AsTransactionAuthorizedOrigin + Clone,
)]
mod benchmarks {
	use super::*;

	// The calls, as the manager: the origin they are expected from, and the one that takes the
	// most to check.

	#[benchmark]
	fn schedule_migration() {
		let manager = manager::<T>();
		let start = T::TimeProvider::now() + 1u32.into();

		#[extrinsic_call]
		_(RawOrigin::Signed(manager), start, 1u32.into(), 1u32.into(), 1);

		assert_eq!(RcMigrationStage::<T>::get(), MigrationStage::Scheduled { start });
	}

	/// To a stage outside the run, which ends the pause too.
	#[benchmark]
	fn force_set_stage() {
		let manager = manager::<T>();
		RcMigrationStage::<T>::put(MigrationStage::ProxyOngoing);
		Paused::<T>::put(true);

		#[extrinsic_call]
		_(RawOrigin::Signed(manager), MigrationStage::Pending);

		assert_eq!(RcMigrationStage::<T>::get(), MigrationStage::Pending);
		assert!(!Paused::<T>::get());
	}

	/// The origin is first tried as the Coretime chain's, which the manager is not.
	#[benchmark]
	fn ct_ready() {
		let manager = manager::<T>();
		RcMigrationStage::<T>::put(MigrationStage::WaitingForCt);

		#[extrinsic_call]
		_(RawOrigin::Signed(manager));

		assert!(matches!(RcMigrationStage::<T>::get(), MigrationStage::WarmUp { .. }));
	}

	#[benchmark]
	fn cancel_migration() {
		let manager = manager::<T>();
		let start = T::TimeProvider::now() + 1u32.into();
		RcMigrationStage::<T>::put(MigrationStage::Scheduled { start });

		#[extrinsic_call]
		_(RawOrigin::Signed(manager));

		assert_eq!(RcMigrationStage::<T>::get(), MigrationStage::Pending);
	}

	/// By Root, as the manager cannot name another.
	#[benchmark]
	fn set_manager() {
		manager::<T>();
		let new: T::AccountId = account("new", 0, 0);

		#[extrinsic_call]
		_(RawOrigin::Root, Some(new.clone()));

		assert_eq!(Manager::<T>::get(), Some(new));
	}

	#[benchmark]
	fn pause_migration() {
		let manager = manager::<T>();
		RcMigrationStage::<T>::put(MigrationStage::WaitingForCt);

		#[extrinsic_call]
		_(RawOrigin::Signed(manager));

		assert!(Paused::<T>::get());
	}

	#[benchmark]
	fn resume_migration() {
		let manager = manager::<T>();
		RcMigrationStage::<T>::put(MigrationStage::WaitingForCt);
		Paused::<T>::put(true);

		#[extrinsic_call]
		_(RawOrigin::Signed(manager));

		assert!(!Paused::<T>::get());
	}

	#[benchmark]
	fn set_limits() {
		let manager = manager::<T>();
		// the largest message this chain sends is read, to check the limits against
		open_downward_queues::<T>();
		let limits = BlockLimits { items_per_xcm: 1, xcm_per_block: 1 };

		#[extrinsic_call]
		_(RawOrigin::Signed(manager), limits);

		assert_eq!(Limits::<T>::get(), limits);
	}

	#[benchmark]
	fn set_max_ti_correction() {
		let manager = manager::<T>();

		#[extrinsic_call]
		_(RawOrigin::Signed(manager), 1);

		assert_eq!(MaxTiCorrection::<T>::get(), 1);
	}

	/// A call to this pallet signed by the manager once the migration has started: the stage is
	/// read, and then the manager, to let the call through.
	#[benchmark]
	fn deny_signed_once_migration_starts() {
		let manager = manager::<T>();
		RcMigrationStage::<T>::put(MigrationStage::WaitingForCt);
		let call: RuntimeCallOf<T> = Call::<T>::pause_migration {}.into();
		let info = call.get_dispatch_info();

		#[block]
		{
			DenySignedOnceMigrationStarts::<T>::new()
				.test_run(RawOrigin::Signed(manager).into(), &call, &info, 0, 0, |_| Ok(().into()))
				.expect("the manager's call is let through")
				.expect("the call that stands in succeeds");
		}
	}

	// Whole blocks of the stage machine.

	/// The cool-off, which waits like the other idle stages and also checks the issuance.
	#[benchmark]
	fn on_initialize_idle() {
		let end_at = frame_system::Pallet::<T>::block_number() + 100u32.into();
		RcMigrationStage::<T>::put(MigrationStage::CoolOff { end_at });
		settle_ledger::<T>();

		#[block]
		{
			run_block::<T>();
		}

		assert_eq!(RcMigrationStage::<T>::get(), MigrationStage::CoolOff { end_at });
	}

	#[benchmark]
	fn on_initialize_transition() {
		RcMigrationStage::<T>::put(MigrationStage::ProxyInit);
		settle_ledger::<T>();

		#[block]
		{
			run_block::<T>();
		}

		assert_eq!(RcMigrationStage::<T>::get(), MigrationStage::ProxyOngoing);
	}

	/// The start signal. The end of the lockdown is sent the same way.
	#[benchmark]
	fn on_initialize_signal_ct() {
		open_downward_queues::<T>();
		RcMigrationStage::<T>::put(MigrationStage::Scheduled { start: T::TimeProvider::now() });

		#[block]
		{
			run_block::<T>();
		}

		assert_eq!(RcMigrationStage::<T>::get(), MigrationStage::WaitingForCt);
	}

	/// `r` records of the kind that takes the most to index: the entry of a pure proxy, whose
	/// deposit is part on its creator and part on itself. And `p` preimage deposits, each of
	/// another account.
	#[benchmark]
	fn on_initialize_accounts_init(
		r: Linear<0, 1_000>,
		p: Linear<0, 100>,
	) -> Result<(), BenchmarkError> {
		let any = any_proxy_type::<T>()?;
		let ed = existential_deposit::<T>();
		for i in 0..r {
			let pure: T::AccountId = account("pure", i, 0);
			let creator: T::AccountId = account("creator", i, 0);
			fund::<T>(&pure, 3 * ed);
			<Balances<T> as ReservableCurrency<T::AccountId>>::reserve(&pure, ed)?;
			let definition =
				ProxyDefinition { delegate: creator, proxy_type: any.clone(), delay: Zero::zero() };
			pallet_proxy::Proxies::<T>::insert(
				&pure,
				(BoundedVec::truncate_from(vec![definition]), 2 * ed),
			);
		}
		for i in 0..p {
			let depositor: T::AccountId = account("depositor", i, 0);
			fund::<T>(&depositor, PLENTY);
			pallet_preimage::Pallet::<T>::note_preimage(
				RawOrigin::Signed(depositor).into(),
				i.encode(),
			)
			.map_err(|e| e.error)?;
		}
		RcMigrationStage::<T>::put(MigrationStage::AccountsInit);

		#[block]
		{
			run_block::<T>();
		}

		assert_eq!(
			RcMigrationStage::<T>::get(),
			MigrationStage::AccountsOngoing { last_key: None }
		);
		assert!(AccountsMigrator::<T>::preimage_deposits().is_empty());
		Ok(())
	}

	/// `n` deposit records with nothing reserved behind them, left for this block to clear.
	#[benchmark]
	fn on_initialize_accounts_done(n: Linear<0, 1_000>) {
		for i in 0..n {
			let who: T::AccountId = account("leftover", i, 0);
			ExpectedReserves::<T>::insert(
				&who,
				ExpectedReserve { refund: 1, ..Default::default() },
			);
		}
		RcMigrationStage::<T>::put(MigrationStage::AccountsDone);
		settle_ledger::<T>();

		#[block]
		{
			run_block::<T>();
		}

		assert_eq!(RcMigrationStage::<T>::get(), MigrationStage::ProxyInit);
		assert_eq!(ExpectedReserves::<T>::iter().count(), 0);
	}

	/// A block of the accounts stage, which keeps the most books of the data stages, with no
	/// account left to withdraw.
	#[benchmark]
	fn on_initialize_data_stage() {
		manager::<T>();
		let _ = frame_system::Account::<T>::clear(u32::MAX, None);
		RcMigrationStage::<T>::put(MigrationStage::AccountsOngoing { last_key: None });
		settle_ledger::<T>();

		#[block]
		{
			run_block::<T>();
		}

		assert_eq!(RcMigrationStage::<T>::get(), MigrationStage::AccountsDone);
	}

	/// Every pot of the runtime, each with a balance to burn.
	#[benchmark]
	fn on_initialize_sweep() {
		open_downward_queues::<T>();
		let pots = T::SweptAccounts::get();
		for pot in &pots {
			fund::<T>(pot, 2 * existential_deposit::<T>());
		}
		RcMigrationStage::<T>::put(MigrationStage::Sweep);
		settle_ledger::<T>();

		#[block]
		{
			run_block::<T>();
		}

		assert_eq!(RcMigrationStage::<T>::get(), MigrationStage::SweepDust { last_key: None });
		for pot in &pots {
			assert!(<Balances<T> as Inspect<T::AccountId>>::balance(pot).is_zero());
		}
	}

	/// More issuance that no account held than may be burned, so the correction is capped too.
	#[benchmark]
	fn on_initialize_ti_correction() {
		let ed = existential_deposit::<T>();
		fund::<T>(&account("holder", 0, 0), 10 * ed);
		let issuance = pallet_balances::TotalIssuance::<T>::get();
		RcIssuanceAudit::<T>::put(IssuanceAudit {
			starting_issuance: issuance,
			counted: issuance - 2 * ed,
			finished: true,
		});
		MaxTiCorrection::<T>::put(ed);
		RcMigrationStage::<T>::put(MigrationStage::TiCorrection);
		settle_ledger::<T>();

		#[block]
		{
			run_block::<T>();
		}

		assert!(matches!(RcMigrationStage::<T>::get(), MigrationStage::CoolOff { .. }));
		assert_eq!(pallet_balances::TotalIssuance::<T>::get(), issuance - ed);
	}

	/// A manager with a balance, which is burned and sent to Asset Hub.
	#[benchmark]
	fn on_initialize_reap_manager() {
		open_downward_queues::<T>();
		let manager = manager::<T>();
		fund::<T>(&manager, 10 * existential_deposit::<T>());
		RcMigrationStage::<T>::put(MigrationStage::ReapManager { retries: 0 });
		settle_ledger::<T>();

		#[block]
		{
			run_block::<T>();
		}

		assert_eq!(RcMigrationStage::<T>::get(), MigrationStage::SendEndLockdown);
		assert_eq!(Manager::<T>::get(), None);
		assert!(!frame_system::Account::<T>::contains_key(&manager));
	}

	// The units of work of the data stages.

	/// An account with all there is to release: a named hold, a lock, and a reserve made of
	/// every kind of deposit and of more than the records explain. It has never signed and has a
	/// full proxy entry, which is read to tell that it is a pure proxy.
	#[benchmark]
	fn withdraw_account() -> Result<(), BenchmarkError> {
		let any = any_proxy_type::<T>()?;
		let ed = existential_deposit::<T>();
		let _ = frame_system::Account::<T>::clear(u32::MAX, None);

		let who: T::AccountId = account("account", 0, 0);
		fund::<T>(&who, PLENTY);
		pallet_preimage::Pallet::<T>::note_preimage(
			RawOrigin::Signed(who.clone()).into(),
			vec![0; 32],
		)
		.map_err(|e| e.error)?;
		<Balances<T> as LockableCurrency<T::AccountId>>::set_lock(
			*b"rc2bench",
			&who,
			ed,
			WithdrawReasons::all(),
		);
		<Balances<T> as ReservableCurrency<T::AccountId>>::reserve(&who, 5 * ed)?;
		ExpectedReserves::<T>::insert(
			&who,
			ExpectedReserve { registrar: ed, hrmp: ed, proxy: ed, refund: ed },
		);
		pallet_proxy::Proxies::<T>::insert(&who, (full_proxy_set::<T>(&any), ed));

		let mut budget = WorkBudget::unlimited();
		let out;
		#[block]
		{
			out = AccountsMigrator::<T>::migrate_many(None, None, &mut budget);
		}

		// the account left whole, with a hold for each kind of deposit that continues and for
		// the reserve no record explains
		assert!(out.finished);
		assert_eq!(out.to_ct.len(), 1);
		assert_eq!(out.to_ct[0].holds.len(), 4);
		assert!(!frame_system::Account::<T>::contains_key(&who));
		// one account was worked on, and what it sends starts a message
		assert_eq!(
			budget.spent(),
			WeightOf::<T>::withdraw_account().saturating_add(WeightOf::<T>::send_xcm())
		);
		Ok(())
	}

	/// A full proxy entry of which every definition travels.
	#[benchmark]
	fn migrate_proxy() -> Result<(), BenchmarkError> {
		let any = any_proxy_type::<T>()?;
		let _ = pallet_proxy::Proxies::<T>::clear(u32::MAX, None);
		let _ = pallet_proxy::Announcements::<T>::clear(u32::MAX, None);
		let who: T::AccountId = account("delegator", 0, 0);
		pallet_proxy::Proxies::<T>::insert(&who, (full_proxy_set::<T>(&any), 0));

		let mut budget = WorkBudget::unlimited();
		let out;
		#[block]
		{
			out = ProxyMigrator::<T>::migrate_many(&mut budget);
		}

		assert!(out.finished);
		assert_eq!((out.proxies.len(), out.proxies_removed), (1, 1));
		assert!(DrainedAnyDelegators::<T>::contains_key(&who));
		// one entry was worked on, and its set starts a message
		assert_eq!(
			budget.spent(),
			WeightOf::<T>::migrate_proxy().saturating_add(WeightOf::<T>::send_xcm())
		);
		Ok(())
	}

	/// An announcement entry. It is removed without being read, so what it holds does not matter.
	#[benchmark]
	fn remove_announcement() {
		let _ = pallet_proxy::Proxies::<T>::clear(u32::MAX, None);
		let _ = pallet_proxy::Announcements::<T>::clear(u32::MAX, None);
		let who: T::AccountId = account("announcer", 0, 0);
		pallet_proxy::Announcements::<T>::insert(&who, (BoundedVec::default(), 0));

		let mut budget = WorkBudget::unlimited();
		let out;
		#[block]
		{
			out = ProxyMigrator::<T>::migrate_many(&mut budget);
		}

		assert!(out.finished);
		assert_eq!(out.announcements_removed, 1);
		assert_eq!(budget.spent(), WeightOf::<T>::remove_announcement());
	}

	/// The runtime's own list, which a block of the asset trap stage builds before it moves
	/// anything.
	#[benchmark]
	fn legacy_asset_traps() {
		let traps;
		#[block]
		{
			traps = T::LegacyAssetTraps::get();
		}

		assert_eq!(traps.len(), T::LegacyAssetTraps::get().len());
	}

	/// A listed trap that `pallet-xcm` still holds, written in an XCM version before the current
	/// one.
	#[benchmark]
	fn move_legacy_trap() {
		open_downward_queues::<T>();
		let ed = existential_deposit::<T>();
		let trap = AssetTrap { claimer: claimer(), version: 3, amount: ed };
		let hash = trap.hash().expect("XCM v3 can be written");
		AssetTraps::insert(hash, 2);

		let mut budget = WorkBudget::unlimited();
		let next;
		#[block]
		{
			next = Pallet::<T>::move_legacy_traps(vec![trap], 0, &mut budget);
		}

		assert_eq!(next, Ok(1));
		assert_eq!(AssetTraps::get(hash), 0);
		assert_eq!(RcMigratedBalance::<T>::get().ah_asset_traps, 2 * ed);
		assert_eq!(budget.spent(), WeightOf::<T>::move_legacy_trap());
	}

	/// A held trap, burned out of the trap account.
	#[benchmark]
	fn move_held_trap() {
		open_downward_queues::<T>();
		let ed = existential_deposit::<T>();
		let _ = HeldAssetTraps::clear(u32::MAX, None);
		let trap_account = T::AssetTrapAccount::get();
		fund::<T>(&trap_account, 2 * ed);
		HeldAssetTraps::insert(
			VersionedLocation::from(claimer()),
			VersionedAssetId::from(AssetId(Location::here())),
			ed,
		);
		settle_ledger::<T>();

		let mut budget = WorkBudget::unlimited();
		let result;
		#[block]
		{
			result = Pallet::<T>::move_held_traps(&mut budget);
		}

		assert_eq!(result, Ok(()));
		assert_eq!(HeldAssetTraps::iter_keys().count(), 0);
		assert_eq!(<Balances<T> as Inspect<T::AccountId>>::balance(&trap_account), ed);
		assert_eq!(budget.spent(), WeightOf::<T>::move_held_trap());
	}

	/// An account below the existential deposit that another pallet's reference kept alive. It
	/// has never signed, so its proxy records are read to tell whether anybody owns it.
	#[benchmark]
	fn sweep_dust_account() {
		let dust = existential_deposit::<T>() - 1;
		let _ = frame_system::Account::<T>::clear(u32::MAX, None);
		let _ = DrainedAnyDelegators::<T>::clear(u32::MAX, None);
		let who: T::AccountId = account("dust", 0, 0);
		frame_system::Pallet::<T>::inc_providers(&who);
		frame_system::Account::<T>::mutate(&who, |account| account.data.free = dust);
		pallet_balances::TotalIssuance::<T>::mutate(|issuance| *issuance += dust);

		let mut budget = WorkBudget::unlimited();
		let out;
		#[block]
		{
			out = SweepMigrator::<T>::sweep_dust(None, None, &mut budget);
		}

		assert!(out.finished);
		assert_eq!(out.to_ah.len(), 1);
		assert!(!frame_system::Account::<T>::contains_key(&who));
		// one account was worked on, and its dust starts a message
		assert_eq!(
			budget.spent(),
			WeightOf::<T>::sweep_dust_account().saturating_add(WeightOf::<T>::send_xcm())
		);
	}

	/// A record the proxy stage left of a delegator with an `Any` proxy.
	#[benchmark]
	fn clear_drained_delegator() {
		let _ = frame_system::Account::<T>::clear(u32::MAX, None);
		let _ = DrainedAnyDelegators::<T>::clear(u32::MAX, None);
		let who: T::AccountId = account("delegator", 0, 0);
		DrainedAnyDelegators::<T>::insert(&who, ());

		let mut budget = WorkBudget::unlimited();
		let out;
		#[block]
		{
			out = SweepMigrator::<T>::sweep_dust(None, None, &mut budget);
		}

		assert!(out.finished);
		assert_eq!(DrainedAnyDelegators::<T>::iter_keys().count(), 0);
		assert_eq!(budget.spent(), WeightOf::<T>::clear_drained_delegator());
	}

	/// The largest message a stage sends: as many proxy sets as a message takes, each as large
	/// as the wire allows.
	#[benchmark]
	fn send_xcm() {
		open_downward_queues::<T>();
		let delegates: Vec<_> = (0..<MaxPortableProxies as Get<u32>>::get())
			.map(|i| PortableProxyDelegate {
				delegate: account("delegate", i, 0),
				proxy_type: PortableProxyType::Any,
				delay: u32::MAX,
			})
			.collect();
		let proxy = PortableProxy {
			delegator: account("delegator", 0, 0),
			delegates: BoundedVec::truncate_from(delegates),
		};
		let proxies = vec![proxy; Pallet::<T>::max_items_per_xcm() as usize];
		assert!(!proxies.is_empty());

		let result;
		#[block]
		{
			result = Pallet::<T>::send_proxies(proxies);
		}

		assert!(result.is_ok());
	}

	impl_benchmark_test_suite!(Pallet, crate::mock::new_test_ext(), crate::mock::Test);
}
