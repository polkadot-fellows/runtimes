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

//! Checks of the accounts stage over all three chains.

use crate::{
	checks::{asset_traps, issuance::ah_checking_account, ParaMigrationCheck, RcMigrationCheck},
	mock::{network, AssetHubPara, CoretimePara},
};
use migrator_types::translate_destination;
use pallet_rc2_migrator::accounts::AccountsMigrator;
use sp_runtime::AccountId32;
use std::collections::BTreeMap;

type Rc = network::relay::Runtime;
type Ct = network::ct::Runtime;
type Ah = network::ah::Runtime;

/// One Relay Chain account as the accounts stage found it.
#[derive(Clone, Debug)]
pub struct RcAccount {
	/// Free plus reserved balance.
	pub total: u128,
	/// Reserved balance, holds included.
	pub reserved: u128,
	/// Whether a later stage handles the account.
	pub deferred: bool,
	/// Whether the account is a pure proxy, so all of it goes to the Coretime chain.
	pub pure_like: bool,
}

impl RcAccount {
	/// An account whose whole balance is teleported to Asset Hub.
	fn is_plain(&self) -> bool {
		self.reserved == 0 && !self.pure_like
	}
}

/// What the migrating accounts that land on one destination account add up to. A child sovereign
/// and a sibling-format account for the same para share a destination.
#[derive(Clone, Debug)]
pub struct Expected {
	/// Sum of the sources' totals.
	total: u128,
	/// Sum of the sources' reserved balances.
	reserved: u128,
	/// Every source is plain.
	all_plain: bool,
	/// Every source is pure-like.
	all_pure_like: bool,
}

impl Expected {
	/// Count `account` towards what lands on `dest`.
	fn add(map: &mut BTreeMap<AccountId32, Expected>, dest: AccountId32, account: &RcAccount) {
		let expected = map.entry(dest).or_insert(Expected {
			total: 0,
			reserved: 0,
			all_plain: true,
			all_pure_like: true,
		});
		expected.total += account.total;
		expected.reserved += account.reserved;
		expected.all_plain &= account.is_plain();
		expected.all_pure_like &= account.pure_like;
	}
}

/// What the Relay Chain held before the migration.
#[derive(Clone, Debug)]
pub struct RcAccountsPre {
	pub accounts: Vec<(AccountId32, RcAccount)>,
	/// Non-deferred Relay Chain accounts, grouped by their translated destination on Coretime.
	pub ct_destinations: BTreeMap<AccountId32, Expected>,
	/// The same accounts grouped by destination on Asset Hub. This differs for Asset Hub's own
	/// sovereign account, whose free balance goes to the sweep beneficiary.
	pub ah_destinations: BTreeMap<AccountId32, Expected>,
	/// The dust Sweep Dust sends to owners on Asset Hub. Two Relay Chain accounts can share a
	/// destination there, so some of it can land on one of the accounts above.
	pub dust: BTreeMap<AccountId32, u128>,
	/// What the asset traps pay each account on Asset Hub, which can be one of the accounts above
	/// too.
	pub asset_trap_payouts: BTreeMap<AccountId32, u128>,
	/// The account handled by the Reap Manager stage.
	pub manager: Option<AccountId32>,
}

/// How much `who`'s balance grew from `before` to `after`. Panics if it shrank, which no step of
/// the migration may cause.
fn grown(who: &AccountId32, before: u128, after: u128) -> u128 {
	after
		.checked_sub(before)
		.unwrap_or_else(|| panic!("{who:?} shrank: {before} -> {after}"))
}

fn account_data<T>(who: &AccountId32) -> pallet_balances::AccountData<u128>
where
	T: frame_system::Config<
		AccountId = AccountId32,
		AccountData = pallet_balances::AccountData<u128>,
	>,
{
	frame_system::Account::<T>::get(who).data
}

/// Every account leaves the Relay Chain whole or is left for a later stage, and each lands where
/// the split rule sends it: plain accounts on Asset Hub, pure-like accounts on the Coretime chain,
/// deposit holders on both.
///
/// `IssuanceChecker` compares the totals recorded on the Relay Chain with issuance across all
/// stages.
pub struct AccountsChecker;

impl RcMigrationCheck for AccountsChecker {
	type RcPrePayload = RcAccountsPre;
	type RcPostPayload = ();

	fn pre_check() -> Self::RcPrePayload {
		let manager = pallet_rc2_migrator::Manager::<Rc>::get();
		let mut ct_destinations = BTreeMap::new();
		let mut ah_destinations = BTreeMap::new();
		let accounts = frame_system::Account::<Rc>::iter()
			.map(|(who, info)| {
				let account = RcAccount {
					total: info.data.total(),
					reserved: info.data.reserved,
					deferred: AccountsMigrator::<Rc>::deferred(&who, &info, manager.as_ref()),
					pure_like: AccountsMigrator::<Rc>::is_pure_proxy(&who, &info),
				};
				if !account.deferred {
					Expected::add(&mut ct_destinations, translate_destination(&who), &account);
					Expected::add(
						&mut ah_destinations,
						AccountsMigrator::<Rc>::ah_destination(&who),
						&account,
					);
				}
				(who, account)
			})
			.collect();

		let dust = crate::checks::dust::expected_dust().to_owners;
		RcAccountsPre {
			accounts,
			ct_destinations,
			ah_destinations,
			dust,
			asset_trap_payouts: asset_traps::payouts().accounts,
			manager,
		}
	}

	fn post_check(rc_pre: &Self::RcPrePayload) -> Self::RcPostPayload {
		let ed = <Rc as pallet_balances::Config>::ExistentialDeposit::get();
		for (who, account) in &rc_pre.accounts {
			let data = account_data::<Rc>(who);
			if account.deferred {
				// The pot and manager checkers cover these accounts.
				if AccountsMigrator::<Rc>::is_swept(who) || rc_pre.manager.as_ref() == Some(who) {
					continue;
				}
				// Sweep Dust empties every other account below the existential deposit; its checker
				// checks them.
				if account.total < ed {
					continue;
				}
				assert_eq!(
					data.total(),
					account.total,
					"account {who:?} is for a later stage and must be untouched"
				);
			} else {
				// Gone, or a zero-balance shell some pallet still references.
				assert_eq!(
					(data.free, data.reserved),
					(0, 0),
					"account {who:?} should have left the Relay Chain whole"
				);
			}
		}

		// No preimage deposit survives the stage's init.
		let preimage_deposits = AccountsMigrator::<Rc>::preimage_deposits();
		assert!(preimage_deposits.is_empty(), "preimage deposits left: {preimage_deposits:?}");
	}
}

/// Coretime balances of every destination before the migration.
#[derive(Clone, Debug)]
pub struct CtAccountsPre {
	pub balances: BTreeMap<AccountId32, pallet_balances::AccountData<u128>>,
}

impl ParaMigrationCheck<CoretimePara> for AccountsChecker {
	type RcPrePayload = RcAccountsPre;
	type RcPostPayload = ();
	type PrePayload = CtAccountsPre;

	fn pre_check(rc_pre: &Self::RcPrePayload) -> Self::PrePayload {
		let balances = rc_pre
			.ct_destinations
			.keys()
			.map(|dest| (dest.clone(), account_data::<Ct>(dest)))
			.collect();
		CtAccountsPre { balances }
	}

	fn post_check(rc_pre: &Self::RcPrePayload, _: &Self::RcPostPayload, ct_pre: Self::PrePayload) {
		let failed: Vec<_> = pallet_ct_migrator::FailedAccounts::<Ct>::iter_keys().collect();
		assert!(failed.is_empty(), "accounts failed to integrate: {failed:?}");

		let minted = pallet_ct_migrator::CtMintedTotal::<Ct>::get();
		let mut arrived = 0u128;
		let (mut unattributed_count, mut unattributed_sum) = (0u32, 0u128);
		for (dest, expected) in &rc_pre.ct_destinations {
			let before = &ct_pre.balances[dest];
			let data = account_data::<Ct>(dest);
			let delta = grown(dest, before.total(), data.total());
			arrived += delta;

			if expected.all_plain {
				assert_eq!(delta, 0, "plain account {dest:?} must not land on Coretime");
			}
			if expected.all_pure_like {
				assert_eq!(delta, expected.total, "pure-like {dest:?} must land on Coretime whole");
			}
			if expected.reserved > 0 {
				assert!(
					grown(dest, before.reserved, data.reserved) <= expected.reserved,
					"{dest:?} holds more on Coretime than it reserved on the Relay Chain"
				);
				if let Some(amount) = unattributed_hold(dest) {
					unattributed_count += 1;
					unattributed_sum += amount;
				}
			}
		}
		assert_eq!(arrived, minted, "Coretime minted for accounts that did not migrate");

		// Reserve no record explained is parked here; say how much, so its size is known.
		log::info!(
			target: "runtime::coretime",
			"Unattributed reserve parked on Coretime: {unattributed_count} account(s), {unattributed_sum} units"
		);
	}
}

/// What `who` holds on the Coretime chain under `UnattributedReserve`.
pub(crate) fn unattributed_hold(who: &AccountId32) -> Option<u128> {
	let reason = network::ct::RuntimeHoldReason::CtMigrator(
		pallet_ct_migrator::HoldReason::UnattributedReserve,
	);
	pallet_balances::Holds::<Ct>::get(who)
		.iter()
		.find(|hold| hold.id == reason)
		.map(|hold| hold.amount)
}

/// Asset Hub balances of every destination, every owner Sweep Dust pays, the sweep beneficiary
/// and the manager's payee, and of the checking account, before the migration.
#[derive(Clone, Debug)]
pub struct AhAccountsPre {
	pub balances: BTreeMap<AccountId32, u128>,
	pub checking: u128,
}

impl ParaMigrationCheck<AssetHubPara> for AccountsChecker {
	type RcPrePayload = RcAccountsPre;
	type RcPostPayload = ();
	type PrePayload = AhAccountsPre;

	fn pre_check(rc_pre: &Self::RcPrePayload) -> Self::PrePayload {
		let beneficiary = <Rc as pallet_rc2_migrator::Config>::SweepBeneficiary::get();
		let manager_payee = rc_pre.manager.as_ref().map(AccountsMigrator::<Rc>::ah_destination);
		let balances = rc_pre
			.ah_destinations
			.keys()
			.chain(rc_pre.dust.keys())
			.chain(rc_pre.asset_trap_payouts.keys())
			.chain([&beneficiary])
			.chain(manager_payee.as_ref())
			.map(|dest| (dest.clone(), account_data::<Ah>(dest).total()))
			.collect();
		AhAccountsPre { balances, checking: ah_checking_account() }
	}

	fn post_check(rc_pre: &Self::RcPrePayload, _: &Self::RcPostPayload, ah_pre: Self::PrePayload) {
		// The sweep beneficiary also receives the pots, so `SweepChecker` checks what it gets, and
		// `ManagerChecker` checks what the manager's payee gets. A destination can also receive
		// dust from another account, which Sweep Dust sends.
		let beneficiary = <Rc as pallet_rc2_migrator::Config>::SweepBeneficiary::get();
		let traps = &rc_pre.asset_trap_payouts;
		let mut arrived = 0u128;
		for (dest, before) in &ah_pre.balances {
			let delta = grown(dest, *before, account_data::<Ah>(dest).total());
			arrived += delta;
			let dust = rc_pre.dust.get(dest).copied().unwrap_or_default();
			let trapped = traps.get(dest).copied().unwrap_or_default();

			let Some(expected) = rc_pre.ah_destinations.get(dest) else { continue };
			if expected.all_plain && *dest != beneficiary {
				assert_eq!(
					delta,
					expected.total + dust + trapped,
					"plain account {dest:?} must land on AH whole"
				);
			}
			if expected.all_pure_like {
				assert_eq!(delta, dust + trapped, "pure-like {dest:?} must not land on AH");
			}
		}

		// Everything the checking account paid out landed on one of these accounts.
		let paid = ah_pre.checking - ah_checking_account();
		assert_eq!(
			paid, arrived,
			"the checking account paid for something other than the migration"
		);
	}
}
