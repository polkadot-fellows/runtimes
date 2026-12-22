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

//! Check that the asset traps `pallet-xcm` holds leave it for Asset Hub, with nobody handing
//! anything over.
//!
//! The legacy traps are paid on Asset Hub. They are the snapshot's own: the relay chain pays the
//! ones its runtime lists, to their claimers, and to the dust beneficiary for Asset Hub's own
//! traps and payouts below the existential deposit. The ones the runtime does not list stay in
//! `pallet-xcm`, and the check logs them, since they are the ones to add to the list.
//!
//! The held traps move to Asset Hub's `pallet-xcm`, for the same claimers to claim there. A
//! snapshot from before polkadot-sdk stable2612 has no held trap and no trap account, so the test
//! makes both with [`make_test_traps`].

use crate::{
	checks::{ParaMigrationCheck, RcMigrationCheck},
	mock::{network, AssetHubPara, CoretimePara, Para},
};
use frame_support::{assert_ok, traits::fungible::Mutate};
use pallet_rc2_migrator::{ah_beneficiary, ah_claimer, AssetTrap, AssetTraps, RcMigratedBalance};
use sp_core::H256;
use sp_runtime::AccountId32;
use std::collections::{BTreeMap, BTreeSet};
use xcm::{latest::prelude::*, VersionedAssetId, VersionedAssets, VersionedLocation};
use xcm_executor::traits::ConvertLocation;

type Rc = network::relay::Runtime;
type Ah = network::ah::Runtime;
/// An account of the relay chain with a held trap, which claims it on Asset Hub.
const RELAY_CLAIMER: [u8; 32] = [0xa7; 32];
/// An account of Asset Hub with a held trap on the relay chain, which claims it on Asset Hub.
const LOCAL_CLAIMER: [u8; 32] = [0xaa; 32];

pub struct AssetTrapsChecker;

/// The held traps the test makes: the claimer and what is trapped for it. Their claimers are of
/// every kind, also the kinds Asset Hub has no account for, and one holds less than Asset Hub's
/// existential deposit.
pub fn test_traps() -> Vec<(Location, u128)> {
	let units = network::constants::currency::UNITS;
	// the way `pallet-xcm` names an account that signs, on the relay chain and on Asset Hub
	let this_network = network::relay::xcm_config::ThisNetwork::get();
	let account = |id| Junction::AccountId32 { network: Some(this_network), id };
	vec![
		(Location::new(0, [account(RELAY_CLAIMER)]), 3 * units),
		(Location::new(0, [Parachain(3999)]), 4 * units),
		(Parachain(AssetHubPara::PARA_ID).into(), 2 * units + 2),
		(Location::new(0, [Parachain(AssetHubPara::PARA_ID), account(LOCAL_CLAIMER)]), units),
		(Location::new(0, [Parachain(3999), PalletInstance(50)]), units),
		(Location::new(0, [Parachain(3999), account([0xa8; 32])]), units),
		(
			Location::new(0, [Parachain(3999), AccountKey20 { network: None, key: [0xa9; 20] }]),
			units,
		),
		(
			Location::new(
				0,
				[Parachain(3999), Plurality { id: BodyId::Index(3), part: BodyPart::Voice }],
			),
			units,
		),
		// a body of the relay chain
		(Location::new(0, [Plurality { id: BodyId::Technical, part: BodyPart::Voice }]), units),
		// a location Asset Hub derives no account for
		(Location::new(0, [Parachain(3999), PalletInstance(50), GeneralIndex(7)]), units),
		// worth less than Asset Hub's existential deposit
		(Location::new(0, [Parachain(3998)]), ah_existential_deposit() - 1),
	]
}

/// The account `pallet-xcm` holds trapped assets in. The same on the relay chain and Asset Hub.
fn trap_account() -> AccountId32 {
	<Rc as pallet_rc2_migrator::Config>::AssetTrapAccount::get()
}

/// The native token of the relay chain, as the relay chain names it.
fn native_here() -> VersionedAssetId {
	AssetId(Location::here()).into()
}

/// Set the relay chain's trap account up the way the `pallet-xcm` migration does, and trap
/// `traps` the way `pallet-xcm` does since then: in the trap account, on record for the claimer.
pub fn make_held_traps(traps: &[(Location, u128)]) {
	let trap_account = trap_account();
	let ed = <Rc as pallet_balances::Config>::ExistentialDeposit::get();
	let missing = ed.saturating_sub(rc_balance(&trap_account));
	let trapped: u128 = traps.iter().map(|(_, amount)| amount).sum();
	pallet_balances::Pallet::<Rc>::mint_into(&trap_account, missing + trapped)
		.expect("the trap account can be funded");
	for (claimer, amount) in traps {
		pallet_xcm::HeldAssetTraps::<Rc>::mutate(
			VersionedLocation::from(claimer.clone()),
			native_here(),
			|held| *held += amount,
		);
	}
}

/// Make the [`test_traps`] on the relay chain.
pub fn make_test_traps() {
	make_held_traps(&test_traps());
}

fn ah_existential_deposit() -> u128 {
	<Rc as pallet_rc2_migrator::Config>::AhExistentialDeposit::get()
}

fn hash(trap: &AssetTrap) -> H256 {
	trap.hash().expect("every trap the runtime lists has a key")
}

/// The legacy traps the runtime lists that `pallet-xcm` holds, with how many times each was made.
fn listed_traps() -> Vec<(AssetTrap, u32)> {
	<Rc as pallet_rc2_migrator::Config>::LegacyAssetTraps::get()
		.into_iter()
		.map(|trap| {
			let count = AssetTraps::get(hash(&trap));
			(trap, count)
		})
		.filter(|(_, count)| *count > 0)
		.collect()
}

/// What the asset traps bring to Asset Hub.
#[derive(Clone, Debug, Default)]
pub struct Payouts {
	/// What each account on Asset Hub receives: the claimers of the legacy traps and the dust
	/// beneficiary, and Asset Hub's trap account for the held traps.
	pub accounts: BTreeMap<AccountId32, u128>,
	/// The part that pays legacy traps. Nothing is burned on the Relay Chain for it.
	pub legacy: u128,
	/// What Asset Hub's `pallet-xcm` traps for each claimer, as Asset Hub names it: the held
	/// traps, burned out of the Relay Chain's trap account.
	pub held: BTreeMap<Location, u128>,
}

/// What the migration brings to Asset Hub for the asset traps `pallet-xcm` holds: the legacy ones
/// the runtime lists, and every held one. Reads the relay chain as it is before the migration.
pub fn payouts() -> Payouts {
	let mut payouts = Payouts::default();
	for (trap, count) in listed_traps() {
		let amount = trap.amount * u128::from(count);
		let beneficiary = ah_beneficiary(&trap.claimer, AssetHubPara::PARA_ID)
			.unwrap_or_else(|| panic!("every listed claimer is payable: {trap:?}"));
		let who = if beneficiary.is_here() || amount < ah_existential_deposit() {
			<Rc as pallet_rc2_migrator::Config>::AssetTrapDustBeneficiary::get()
		} else {
			network::ah::xcm_config::LocationToAccountId::convert_location(&beneficiary)
				.expect("Asset Hub has an account for every claimer it is paid")
		};
		payouts.legacy += amount;
		*payouts.accounts.entry(who).or_default() += amount;
	}
	for (claimer, asset, amount) in pallet_xcm::HeldAssetTraps::<Rc>::iter() {
		assert_eq!(asset, native_here(), "the relay chain traps only its native token");
		let claimer = Location::try_from(claimer)
			.ok()
			.and_then(|claimer| ah_claimer(&claimer, AssetHubPara::PARA_ID))
			.expect("every claimer has a name on Asset Hub");
		*payouts.held.entry(claimer).or_default() += amount;
		*payouts.accounts.entry(trap_account()).or_default() += amount;
	}
	payouts
}

/// What the held traps hold in all, which the migration burns out of the trap account. Reads the
/// relay chain as it is before the migration.
pub fn held_total() -> u128 {
	pallet_xcm::HeldAssetTraps::<Rc>::iter_values().sum()
}

/// What the Relay Chain's asset traps are about to do.
#[derive(Clone, Debug)]
pub struct RcAssetTrapsPre {
	/// The keys of the legacy traps the migration leaves in `pallet-xcm`: the ones the runtime
	/// does not list.
	pub unlisted: BTreeSet<H256>,
	/// What the traps bring to Asset Hub.
	pub payouts: Payouts,
}

fn rc_balance(who: &AccountId32) -> u128 {
	frame_system::Account::<Rc>::get(who).data.total()
}

fn ah_balance(who: &AccountId32) -> u128 {
	frame_system::Account::<Ah>::get(who).data.total()
}

/// What Asset Hub's `pallet-xcm` has on record as trapped for `claimer`, of the relay chain's
/// native token.
fn ah_held_trap(claimer: &Location) -> u128 {
	pallet_xcm::Pallet::<Ah>::held_asset_trap(claimer, &AssetId(Location::parent()))
}

impl RcMigrationCheck for AssetTrapsChecker {
	type RcPrePayload = RcAssetTrapsPre;
	type RcPostPayload = ();

	fn pre_check() -> Self::RcPrePayload {
		let listed = listed_traps();
		let listed_keys: BTreeSet<H256> = listed.iter().map(|(trap, _)| hash(trap)).collect();
		let unlisted: BTreeSet<H256> =
			AssetTraps::iter_keys().filter(|key| !listed_keys.contains(key)).collect();
		log::info!(
			target: "runtime::rc2-migrator",
			"Legacy asset traps: {} listed by the runtime, {} of them held; {} held and not listed",
			<Rc as pallet_rc2_migrator::Config>::LegacyAssetTraps::get().len(),
			listed.len(),
			unlisted.len(),
		);
		if !unlisted.is_empty() {
			// These are the ones to add to the runtime's list.
			log::warn!(
				target: "runtime::rc2-migrator",
				"The runtime does not list {} legacy asset trap(s), which will not be paid: \
				 {unlisted:?}",
				unlisted.len(),
			);
		}
		assert!(!listed.is_empty(), "the runtime lists none of the snapshot's legacy traps");

		// The trap account holds what the held traps have on record, over the existential deposit
		// it was set up with.
		let held = held_total();
		if held > 0 {
			let ed = <Rc as pallet_balances::Config>::ExistentialDeposit::get();
			assert!(rc_balance(&trap_account()) >= ed + held, "the trap account holds the traps");
		}

		let payouts = payouts();
		assert_eq!(payouts.held.values().sum::<u128>(), held);
		assert_eq!(payouts.accounts.values().sum::<u128>(), payouts.legacy + held);
		RcAssetTrapsPre { unlisted, payouts }
	}

	fn post_check(rc_pre: &Self::RcPrePayload) -> Self::RcPostPayload {
		// Every legacy trap the runtime lists is out of `pallet-xcm`, and no other is.
		let left: BTreeSet<H256> = AssetTraps::iter_keys().collect();
		assert_eq!(left, rc_pre.unlisted, "`pallet-xcm` holds the traps the runtime does not list");
		// Every held trap is out of it too, and the trap account is empty: what was trapped was
		// burned on its way to Asset Hub, and Sweep took the rest.
		assert_eq!(pallet_xcm::HeldAssetTraps::<Rc>::iter().count(), 0, "a held trap did not move");
		assert_eq!(rc_balance(&trap_account()), 0, "the trap account should be empty");
		// The legacy payouts are booked on their own, since nothing was burned here for them.
		assert_eq!(RcMigratedBalance::<Rc>::get().ah_asset_traps, rc_pre.payouts.legacy);
	}
}

impl ParaMigrationCheck<CoretimePara> for AssetTrapsChecker {
	type RcPrePayload = RcAssetTrapsPre;
	type RcPostPayload = ();
	type PrePayload = ();

	fn pre_check(_: &Self::RcPrePayload) -> Self::PrePayload {}

	fn post_check(_: &Self::RcPrePayload, _: &Self::RcPostPayload, _: Self::PrePayload) {}
}

/// What Asset Hub held before the migration, where the asset traps arrive.
#[derive(Clone, Debug)]
pub struct AhAssetTrapsPre {
	/// The balance of each account that receives something.
	accounts: Vec<u128>,
	/// What `pallet-xcm` had on record for each claimer of a held trap.
	held: Vec<u128>,
}

impl ParaMigrationCheck<AssetHubPara> for AssetTrapsChecker {
	type RcPrePayload = RcAssetTrapsPre;
	type RcPostPayload = ();
	type PrePayload = AhAssetTrapsPre;

	fn pre_check(rc_pre: &Self::RcPrePayload) -> Self::PrePayload {
		AhAssetTrapsPre {
			accounts: rc_pre.payouts.accounts.keys().map(ah_balance).collect(),
			held: rc_pre.payouts.held.keys().map(ah_held_trap).collect(),
		}
	}

	fn post_check(rc_pre: &Self::RcPrePayload, _: &Self::RcPostPayload, before: Self::PrePayload) {
		let payouts = &rc_pre.payouts;
		// The accounts stage, Sweep and Sweep Dust can pay the same account as a legacy trap,
		// and their checks tell what each sent apart.
		for ((who, amount), before) in payouts.accounts.iter().zip(before.accounts) {
			assert!(
				ah_balance(who).saturating_sub(before) >= *amount,
				"{who:?} did not receive its traps on Asset Hub"
			);
		}

		// Each held trap is a held trap here now, on record for the same claimer as Asset Hub
		// names it, whether or not Asset Hub has an account for that claimer.
		for ((claimer, amount), before) in payouts.held.iter().zip(before.held) {
			assert_eq!(
				ah_held_trap(claimer) - before,
				*amount,
				"Asset Hub did not trap what the relay chain held for {claimer:?}"
			);
		}

		// An account of the relay chain and an account of Asset Hub claim theirs here, signing
		// as the same account.
		let this_network = network::relay::xcm_config::ThisNetwork::get();
		for id in [RELAY_CLAIMER, LOCAL_CLAIMER] {
			let who = AccountId32::from(id);
			let claimer: Location =
				Junction::AccountId32 { network: Some(this_network), id }.into();
			let amount = payouts.held[&claimer];
			let before = ah_balance(&who);
			assert_ok!(pallet_xcm::Pallet::<Ah>::claim_assets(
				network::ah::RuntimeOrigin::signed(who.clone()),
				Box::new(VersionedAssets::from(Assets::from((Location::parent(), amount)))),
				Box::new(claimer.clone().into()),
			));
			assert_eq!(ah_balance(&who) - before, amount, "{who:?} claims its trap on Asset Hub");
			assert_eq!(ah_held_trap(&claimer), 0);
		}
	}
}
