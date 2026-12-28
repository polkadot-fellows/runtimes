// Copyright (C) Polkadot Fellows.
// This file is part of Polkadot.

// Polkadot is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// Polkadot is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with Polkadot. If not, see <http://www.gnu.org/licenses/>.

//! AHM v2 migration wiring: the relay-chain side of moving account, proxy, registrar and HRMP
//! state to the Coretime chain.

mod asset_traps;
pub mod lockdown;

use crate::{
	weights,
	xcm_config::{CoretimeLocation, XcmRouter},
	AccountId, AccumulateForwardPalletId, BlockWeights, BrokerId, BrokerPalletId, CrowdloanId,
	DelegatedStakingPalletId, OnDemandPalletId, PoolsPalletId, ProxyType, Runtime, RuntimeEvent,
	Timestamp, TransparentProxyType, TreasuryPalletId,
};
use alloc::vec::Vec;
use frame_support::{
	parameter_types,
	traits::{ConstU32, Equals, Get},
	weights::Weight,
	PalletId,
};
use frame_system::EnsureRoot;
use migrator_types::PortableProxyType;
use pallet_rc2_migrator::AssetTrap;
use pallet_xcm::EnsureXcm;
use polkadot_runtime_constants::{
	currency::{EXISTENTIAL_DEPOSIT, UNITS},
	system_parachain::ASSET_HUB_ID,
};
use sp_runtime::{traits::AccountIdConversion, Perbill};

parameter_types! {
	pub const AhParaId: u32 = ASSET_HUB_ID;
	/// Asset Hub's existential deposit, a hundredth of this chain's.
	pub const AhExistentialDeposit: u128 = EXISTENTIAL_DEPOSIT / 100;
	pub const CtFreeBuffer: u128 = UNITS;
	/// The pot of the retired `pallet-dap-satellite`. Its old id is `dap/satl`; the replacement
	/// uses `acf/dott` as of paritytech/polkadot-sdk#11881.
	pub const DapSatellitePalletId: PalletId = PalletId(*b"dap/satl");
	/// The DAP staging account on Asset Hub, derived like `DapStagingLocation` in the system
	/// parachain constants.
	///
	/// Moved to the staging account rather than the buffer since the pallet eventually correctly
	/// marks them as inactive when it moves them from staging into the buffer.
	pub SweepBeneficiary: AccountId =
		sp_dap::DAP_PALLET_ID.into_sub_account_truncating(sp_dap::DAP_STAGING_ACCOUNT_ID);
	/// The legacy XCM asset traps, which the migrator pays on Asset Hub without the manager.
	pub LegacyAssetTraps: Vec<AssetTrap> = asset_traps::legacy();
	/// The account `pallet-xcm` holds trapped assets in: `XcmPallet::trap_account()`.
	pub AssetTrapAccount: AccountId = pallet_xcm::TRAP_PALLET_ID.into_account_truncating();
	/// What the migrator may take of a block of a data stage.
	pub MaxWeightPerBlock: Weight = Perbill::from_percent(30) * BlockWeights::get().max_block;
	/// What a block may have used once the migrator has worked in it. The migrator runs after
	/// the message queue, which may take 20% of the block, and takes less than its own 30% in a
	/// block where more than 20% is used before it.
	///
	/// The parachains inherent runs after both and limits itself to a whole block whatever they
	/// used, so this is what keeps the other half of the block for it.
	pub MaxBlockWeightUsed: Weight = Perbill::from_percent(50) * BlockWeights::get().max_block;
}

/// The pots of this chain, left for Sweep.
///
/// The trap account of `pallet-xcm` is one of them: the migrator pays the asset traps out of it,
/// and Sweep takes the existential deposit it was set up with.
pub struct SweptAccounts;
impl Get<Vec<AccountId>> for SweptAccounts {
	fn get() -> Vec<AccountId> {
		[
			TreasuryPalletId::get(),
			DapSatellitePalletId::get(),
			BrokerPalletId::get(),
			OnDemandPalletId::get(),
			CrowdloanId::get(),
			PoolsPalletId::get(),
			DelegatedStakingPalletId::get(),
			AccumulateForwardPalletId::get(),
			pallet_xcm::TRAP_PALLET_ID,
		]
		.iter()
		.map(AccountIdConversion::<AccountId>::into_account_truncating)
		.collect()
	}
}

impl pallet_rc2_migrator::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type SendXcm = XcmRouter;
	type CtParaId = BrokerId;
	type AhParaId = AhParaId;
	type AhExistentialDeposit = AhExistentialDeposit;
	type CtFreeBuffer = CtFreeBuffer;
	type TimeProvider = Timestamp;
	type CtOrigin = EnsureXcm<Equals<CoretimeLocation>>;
	type AdminOrigin = EnsureRoot<AccountId>;
	type PreMigrationCalls = frame_support::traits::Everything;
	type IntraMigrationCalls = lockdown::CallsEnabledDuringMigration;
	type PostMigrationCalls = lockdown::CallsEnabledAfterMigration;
	type SweptAccounts = SweptAccounts;
	type MaxManagerReapRetries = ConstU32<50>;
	type SweepBeneficiary = SweepBeneficiary;
	type LegacyAssetTraps = LegacyAssetTraps;
	type AssetTrapAccount = AssetTrapAccount;
	type MaxWeightPerBlock = MaxWeightPerBlock;
	type MaxBlockWeightUsed = MaxBlockWeightUsed;
	type WeightInfo = weights::pallet_rc2_migrator::WeightInfo<Runtime>;
}

/// Which proxy permissions travel to the Coretime chain. The others have no meaning there, so
/// their definitions are removed without being sent.
impl TryFrom<TransparentProxyType<ProxyType>> for PortableProxyType {
	type Error = ();

	fn try_from(t: TransparentProxyType<ProxyType>) -> Result<Self, ()> {
		match t.0 {
			ProxyType::Any => Ok(PortableProxyType::Any),
			ProxyType::NonTransfer => Ok(PortableProxyType::NonTransfer),
			ProxyType::CancelProxy => Ok(PortableProxyType::CancelProxy),
			ProxyType::ParaRegistration => Ok(PortableProxyType::ParaRegistration),
			ProxyType::Governance |
			ProxyType::Staking |
			ProxyType::Auction |
			ProxyType::NominationPools => Err(()),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{AhParaId, AssetTrapAccount, EXISTENTIAL_DEPOSIT, UNITS};
	use crate::{
		xcm_config::{ThisNetwork, XcmConfig},
		AccountId, Balances, ProxyType, Runtime, RuntimeCall, RuntimeOrigin, TransparentProxyType,
		XcmPallet,
	};
	use codec::Encode;
	use frame_support::{assert_ok, traits::fungible::Mutate, BoundedVec};
	use migrator_types::PortableProxyType;
	use pallet_ct_migrator::{Rc2MigratorCall, Rc2RuntimeCall};
	use pallet_rc2_migrator::{
		test_utils::{downward_messages, open_downward_queue, run_asset_trap_stage},
		AssetTraps, HeldAssetTraps, MigratedBalances, RcMigratedBalance,
	};
	use sp_core::H256;
	use xcm::latest::prelude::*;
	use xcm_executor::XcmExecutor;

	/// Which proxy permissions travel to the Coretime chain, one assertion per variant so a new
	/// variant has to be classified here.
	#[test]
	fn proxy_permissions_that_travel() {
		for (proxy_type, portable) in [
			(ProxyType::Any, Some(PortableProxyType::Any)),
			(ProxyType::NonTransfer, Some(PortableProxyType::NonTransfer)),
			(ProxyType::CancelProxy, Some(PortableProxyType::CancelProxy)),
			(ProxyType::ParaRegistration, Some(PortableProxyType::ParaRegistration)),
			(ProxyType::Governance, None),
			(ProxyType::Staking, None),
			(ProxyType::Auction, None),
			(ProxyType::NominationPools, None),
		] {
			assert_eq!(
				PortableProxyType::try_from(TransparentProxyType(proxy_type)).ok(),
				portable,
				"{proxy_type:?}"
			);
		}
	}

	/// Ensure the pallet + call index aligns.
	#[test]
	fn the_coretime_chain_encodes_this_chains_calls_correctly() {
		assert_eq!(
			Rc2RuntimeCall::Rc2Migrator(Rc2MigratorCall::CtReady).encode(),
			RuntimeCall::Rc2Migrator(pallet_rc2_migrator::Call::<Runtime>::ct_ready {}).encode(),
		);
	}

	/// The migrator reads the legacy traps from where `pallet-xcm` keeps them.
	#[test]
	#[allow(deprecated)]
	fn the_migrator_reads_the_legacy_traps_of_pallet_xcm() {
		sp_io::TestExternalities::default().execute_with(|| {
			let key = H256::repeat_byte(7);
			pallet_xcm::LegacyAssetTraps::<Runtime>::insert(key, 3);
			assert_eq!(AssetTraps::get(key), 3);
		});
	}

	/// The migrator moves a trap `pallet-xcm` made since it holds trapped assets in an account
	/// out of `pallet-xcm`'s own storage and trap account, to Asset Hub's, with nobody handing
	/// anything over.
	#[test]
	fn the_migrator_moves_a_trap_pallet_xcm_made() {
		sp_io::TestExternalities::default().execute_with(|| {
			// GIVEN a relay chain that can send to Asset Hub, and the trap account set up the way
			// the `pallet-xcm` migration does.
			assert_ok!(XcmPallet::force_default_xcm_version(
				RuntimeOrigin::root(),
				Some(XCM_VERSION)
			));
			open_downward_queue::<Runtime>(AhParaId::get());
			let trap_account = XcmPallet::trap_account().expect("the trap location converts");
			assert_eq!(AssetTrapAccount::get(), trap_account);
			assert_ok!(<Balances as Mutate<AccountId>>::mint_into(
				&trap_account,
				EXISTENTIAL_DEPOSIT
			));

			// GIVEN Alice's assets trapped by a message of hers that fails after withdrawing them.
			// She is named the way `pallet-xcm` names an account that signs, here and on Asset
			// Hub.
			let alice = AccountId::new([1; 32]);
			let claimer: Location =
				AccountId32 { network: Some(ThisNetwork::get()), id: alice.clone().into() }.into();
			let native = AssetId(Here.into());
			assert_ok!(<Balances as Mutate<AccountId>>::mint_into(&alice, 100 * UNITS));
			let outcome = XcmExecutor::<XcmConfig>::prepare_and_execute(
				claimer.clone(),
				Xcm::<RuntimeCall>(vec![WithdrawAsset((Here, 10 * UNITS).into()), Trap(0)]),
				&mut [0u8; 32],
				Weight::MAX,
				Weight::MAX,
			);
			assert_eq!(outcome.ensure_complete().map_err(|e| e.error), Err(XcmError::Trap(0)));

			// THEN `pallet-xcm` has them on record where the migrator reads, and in its account.
			assert_eq!(XcmPallet::held_asset_trap(&claimer, &native), 10 * UNITS);
			assert_eq!(
				HeldAssetTraps::iter().collect::<Vec<_>>(),
				vec![(claimer.clone().into(), native.clone().into(), 10 * UNITS)]
			);
			assert_eq!(Balances::free_balance(&trap_account), EXISTENTIAL_DEPOSIT + 10 * UNITS);

			// WHEN the asset trap stage runs to its end, with the ledger the accounts stage seeds.
			RcMigratedBalance::<Runtime>::put(MigratedBalances {
				kept: Balances::total_issuance(),
				..Default::default()
			});
			run_asset_trap_stage::<Runtime>();

			// THEN `pallet-xcm` has nothing on record, the trap account is back to the deposit it
			// was set up with, and what left it is booked as burned here for Asset Hub.
			assert_eq!(XcmPallet::held_asset_trap(&claimer, &native), 0);
			assert_eq!(Balances::free_balance(&trap_account), EXISTENTIAL_DEPOSIT);
			let ledger = RcMigratedBalance::<Runtime>::get();
			assert_eq!(ledger.ah_free, 10 * UNITS);
			assert_eq!(ledger.kept, Balances::total_issuance());

			// THEN Asset Hub is sent one message, which teleports them in for Alice's account
			// there to claim and deposits them nowhere, so that Asset Hub traps them.
			let messages = downward_messages::<Runtime>(AhParaId::get());
			let [instructions] = messages.as_slice() else {
				panic!("one message is sent: {messages:?}");
			};
			let moved: Asset = (Parent, 10 * UNITS).into();
			assert!(instructions.contains(&SetHints {
				hints: BoundedVec::truncate_from(vec![AssetClaimer { location: claimer }]),
			}));
			assert!(instructions.contains(&ReceiveTeleportedAsset(moved.into())));
			assert!(!instructions
				.iter()
				.any(|instruction| matches!(instruction, DepositAsset { .. })));
		});
	}
}
