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

//! Checks of the HRMP stage over the Relay Chain and the Coretime chain.
//!
//! HRMP stays on the Relay Chain, so its records are left as they were. What moves is the
//! deposit of each side of each channel and open request: after the migration `pallet-hrmp-para`
//! holds it on the para's sibling account on the Coretime chain.
//!
//! The stage relies on every para reserving what its records say. Live Polkadot has a para that
//! reserves less, so a test first calls [`back_hrmp_records_with_reserves`].

use crate::{
	checks::{ParaMigrationCheck, RcMigrationCheck},
	mock::{network, AssetHubPara, CoretimePara},
};
use cumulus_primitives_core::{relay_chain::HrmpChannelId, ParaId};
use frame_support::{
	assert_ok, hypothetically,
	traits::{fungible::InspectHold, PalletInfoAccess, ReservableCurrency},
};
use migrator_types::{sibling_account, ChannelId, DepositKey, DepositSide};
use pallet_rc2_migrator::{accounts::AccountsMigrator, hrmp::HrmpMigrator, ExpectedReserves};
use runtime_parachains::{configuration, hrmp, paras};
use sp_runtime::{traits::AccountIdConversion, AccountId32};
use std::collections::BTreeMap;

type Rc = network::relay::Runtime;
type Ct = network::ct::Runtime;

/// What the sides of one para pay together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ParaDeposits {
	/// The sum of its sides' deposits, by the Relay Chain's records.
	recorded: u128,
	/// How much of it the accounts stage brings to the Coretime chain under the `HrmpDeposit`
	/// hold: all of it, unless the para reserves less than its records say, or its account is
	/// left for a later stage.
	covered: u128,
}

impl ParaDeposits {
	/// What the para's reserve is short of its records by.
	fn missing(&self) -> u128 {
		self.recorded - self.covered
	}
}

/// What the Relay Chain's `hrmp` pallet held before the migration.
#[derive(Clone, Debug)]
pub struct RcHrmpPre {
	/// What each side of each channel and open request pays, by the Relay Chain's records. A side
	/// that pays nothing has no entry, nor has a channel or open request that is about to end:
	/// the accounts stage refunds its deposits.
	pub deposits: BTreeMap<DepositKey, u128>,
	/// The same per para that pays, its sides together.
	pub paras: BTreeMap<u32, u128>,
	/// The open requests and the channels, which the stage reads one by one.
	pub records: u32,
	/// The `hrmp` pallet's storage, key by key.
	storage: BTreeMap<Vec<u8>, Vec<u8>>,
}

/// The whole storage of the Relay Chain's `hrmp` pallet.
fn hrmp_storage() -> BTreeMap<Vec<u8>, Vec<u8>> {
	let prefix =
		sp_io::hashing::twox_128(<network::relay::Hrmp as PalletInfoAccess>::name().as_bytes());
	let mut storage = BTreeMap::new();
	let mut key = prefix.to_vec();
	while let Some(next) = sp_io::storage::next_key(&key).filter(|k| k.starts_with(&prefix)) {
		let value = sp_io::storage::get(&next).expect("the key was just found");
		storage.insert(next.clone(), value.to_vec());
		key = next;
	}
	storage
}

fn deposit_key(id: &HrmpChannelId, side: DepositSide) -> DepositKey {
	let channel = ChannelId { sender: id.sender.into(), recipient: id.recipient.into() };
	DepositKey { channel, side }
}

/// Whether `hrmp` gives the deposits of the channel or open request `id` back at a coming
/// session: the channel has a pending close request, or one of the paras is being offboarded,
/// which closes its channels and removes its open requests. The accounts stage refunds them.
fn given_back(id: &HrmpChannelId) -> bool {
	hrmp::HrmpCloseChannelRequests::<Rc>::contains_key(id) ||
		paras::Pallet::<Rc>::is_offboarding(id.sender) ||
		paras::Pallet::<Rc>::is_offboarding(id.recipient)
}

/// What each side pays by the Relay Chain's records, read from the records themselves rather
/// than through the stage.
fn recorded_deposits() -> (BTreeMap<DepositKey, u128>, u32) {
	let mut sides = Vec::new();
	let mut records = 0;

	// An open request records the sender's deposit. The recipient's is reserved once it
	// confirms, at the configuration's value, unless a system para is involved.
	let recipient_deposit = configuration::ActiveConfig::<Rc>::get().hrmp_recipient_deposit;
	for (id, request) in hrmp::HrmpOpenChannelRequests::<Rc>::iter() {
		records += 1;
		if given_back(&id) {
			continue;
		}
		sides.push((deposit_key(&id, DepositSide::Sender), request.sender_deposit));
		if HrmpMigrator::<Rc>::recipient_reserved(&id, &request) {
			sides.push((deposit_key(&id, DepositSide::Recipient), recipient_deposit));
		}
	}

	// A channel records both.
	for (id, channel) in hrmp::HrmpChannels::<Rc>::iter() {
		records += 1;
		if given_back(&id) {
			continue;
		}
		sides.push((deposit_key(&id, DepositSide::Sender), channel.sender_deposit));
		sides.push((deposit_key(&id, DepositSide::Recipient), channel.recipient_deposit));
	}

	let mut deposits = BTreeMap::new();
	for (key, amount) in sides.into_iter().filter(|(_, amount)| *amount != 0) {
		// A channel and an open request for it cannot both exist.
		assert_eq!(deposits.insert(key, amount), None, "{key:?} is recorded twice");
	}
	(deposits, records)
}

/// What each para pays, from the sum `recorded` of its sides' deposits, and how much of it the
/// accounts stage brings to the Coretime chain as an `HrmpDeposit` hold: the para's reserve, less
/// what its registrar deposits take first, and never more than is recorded. Nothing, if the
/// accounts stage leaves the account for a later stage.
fn para_deposits(recorded: BTreeMap<u32, u128>) -> BTreeMap<u32, ParaDeposits> {
	let manager = pallet_rc2_migrator::Manager::<Rc>::get();
	// The index the accounts stage builds, on a state the migration has not touched yet.
	hypothetically!({
		AccountsMigrator::<Rc>::init();
		recorded
			.into_iter()
			.map(|(para, recorded)| {
				let sovereign: AccountId32 = ParaId::from(para).into_account_truncating();
				let expected = ExpectedReserves::<Rc>::get(&sovereign);
				// Both stages read the same records, so that the holds cover the deposits.
				assert_eq!(
					expected.hrmp, recorded,
					"the accounts stage and the HRMP stage disagree on what para {para} pays"
				);
				// Named holds are released first, and are no part of what is attributed.
				let named: u128 = pallet_balances::Holds::<Rc>::get(&sovereign)
					.iter()
					.map(|hold| hold.amount)
					.sum();
				let info = frame_system::Account::<Rc>::get(&sovereign);
				let reserved = info.data.reserved - named;
				let covered =
					if AccountsMigrator::<Rc>::deferred(&sovereign, &info, manager.as_ref()) {
						0
					} else {
						recorded.min(reserved.saturating_sub(expected.registrar))
					};
				(para, ParaDeposits { recorded, covered })
			})
			.collect()
	})
}

/// What each para pays for its sides together, from what each side pays.
fn recorded_by_para(deposits: &BTreeMap<DepositKey, u128>) -> BTreeMap<u32, u128> {
	let mut recorded = BTreeMap::<u32, u128>::new();
	for (key, amount) in deposits {
		*recorded.entry(key.para()).or_default() += amount;
	}
	recorded
}

/// Reserve, on the sovereign account of each para that reserves less than its HRMP records say,
/// what is missing. Returns those paras and what each was missing.
///
/// The HRMP stage hands `pallet-hrmp-para` the recorded deposits, to take out of the hold the
/// accounts stage made of the para's reserve. `pallet-hrmp-para` takes a hold short of them for
/// a defect (`defensive!`), which panics in a test build; on chain the side holds what there is
/// and an error is logged. So a test that runs the migration backs the records first, before any
/// checker reads the state.
// TODO(ahm-v2): remove this, and its calls, once paritytech/polkadot-sdk#14171 is in: it has
// `pallet-hrmp-para` warn about a short hold rather than take it for a defect, so that the
// migration is tested on the live state as it is. Live Polkadot has such a para: para 2034
// reserves 420 DOT for 43 deposits of 10 DOT (December 2026). Live Kusama has none. The checker
// then has to accept a side that holds less than its record.
pub fn back_hrmp_records_with_reserves() -> Vec<(u32, u128)> {
	let (deposits, _) = recorded_deposits();
	para_deposits(recorded_by_para(&deposits))
		.into_iter()
		.filter(|(_, para)| para.missing() != 0)
		.map(|(para, deposits)| {
			let missing = deposits.missing();
			log::warn!(
				target: "runtime::rc2-migrator",
				"Para {para} reserves {missing} less than the {} its HRMP records say; reserving \
				 it, so that the migration runs on a state without that defect",
				deposits.recorded
			);
			let sovereign: AccountId32 = ParaId::from(para).into_account_truncating();
			assert_ok!(pallet_balances::Pallet::<Rc>::reserve(&sovereign, missing));
			(para, missing)
		})
		.collect()
}

/// What `who` has on hold on the Coretime chain for `reason`.
fn on_hold(reason: impl Into<network::ct::RuntimeHoldReason>, who: &AccountId32) -> u128 {
	pallet_balances::Pallet::<Ct>::balance_on_hold(&reason.into(), who)
}

/// The Relay Chain's HRMP records are untouched, and each side's deposit is held on the Coretime
/// chain by `pallet-hrmp-para`, on the sibling account of the para that pays.
pub struct HrmpChecker;

impl RcMigrationCheck for HrmpChecker {
	type RcPrePayload = RcHrmpPre;
	type RcPostPayload = ();

	fn pre_check() -> Self::RcPrePayload {
		let (deposits, records) = recorded_deposits();
		let paras = recorded_by_para(&deposits);

		// Every para reserves what its records say, so that the holds the accounts stage makes
		// cover the deposits the HRMP stage names.
		let short: Vec<_> = para_deposits(paras.clone())
			.into_iter()
			.filter(|(_, para)| para.missing() != 0)
			.map(|(para, deposits)| (para, deposits.missing()))
			.collect();
		assert!(
			short.is_empty(),
			"paras reserve less than their HRMP records say, by (para, amount): {short:?}; \
			 `back_hrmp_records_with_reserves` first"
		);

		RcHrmpPre { deposits, paras, records, storage: hrmp_storage() }
	}

	fn post_check(rc_pre: &Self::RcPrePayload) -> Self::RcPostPayload {
		// HRMP stays: no channel, request or queued message was touched.
		let storage = hrmp_storage();
		let changed: Vec<_> = rc_pre
			.storage
			.iter()
			.filter(|(key, value)| storage.get(*key) != Some(*value))
			.map(|(key, _)| key)
			.chain(storage.keys().filter(|key| !rc_pre.storage.contains_key(*key)))
			.collect();
		assert!(changed.is_empty(), "the `hrmp` storage changed at {} key(s)", changed.len());

		log::info!(
			target: "runtime::rc2-migrator",
			"HRMP records left as they were: {} deposit(s) of {} para(s) in {} record(s)",
			rc_pre.deposits.len(),
			rc_pre.paras.len(),
			rc_pre.records
		);
	}
}

impl ParaMigrationCheck<CoretimePara> for HrmpChecker {
	type RcPrePayload = RcHrmpPre;
	type RcPostPayload = ();
	type PrePayload = ();

	fn pre_check(rc_pre: &Self::RcPrePayload) -> Self::PrePayload {
		// The Relay Chain asks nothing of this chain before the migration is done, so it holds
		// no deposit yet.
		assert_eq!(pallet_hrmp_para::Deposits::<Ct>::iter().count(), 0);
		for para in rc_pre.paras.keys() {
			let who = sibling_account(*para);
			assert_eq!(on_hold(pallet_hrmp_para::HoldReason::ChannelDeposit, &who), 0);
			assert_eq!(on_hold(pallet_ct_migrator::HoldReason::HrmpDeposit, &who), 0);
		}
	}

	fn post_check(rc_pre: &Self::RcPrePayload, _: &Self::RcPostPayload, _: Self::PrePayload) {
		// Each side holds what the Relay Chain records for it, on the sibling account of its
		// para.
		for (key, recorded) in &rc_pre.deposits {
			let deposit = pallet_hrmp_para::Deposits::<Ct>::get((key.channel, key.side))
				.unwrap_or_else(|| panic!("nothing is held for {key:?}"));
			assert_eq!(deposit.amount, *recorded, "the deposit of {key:?}");
			assert_eq!(deposit.depositor, sibling_account(key.para()), "who pays for {key:?}");
		}

		// Nothing else is held: not for a channel about to close, nor for a side that pays
		// nothing.
		let unknown: Vec<_> = pallet_hrmp_para::Deposits::<Ct>::iter_keys()
			.map(|(channel, side)| DepositKey { channel, side })
			.filter(|key| !rc_pre.deposits.contains_key(key))
			.collect();
		assert!(unknown.is_empty(), "deposits the Relay Chain does not record: {unknown:?}");

		// Each para has on hold exactly what its sides hold together.
		for (para, recorded) in &rc_pre.paras {
			assert_eq!(
				on_hold(pallet_hrmp_para::HoldReason::ChannelDeposit, &sibling_account(*para)),
				*recorded,
				"what para {para} has on hold for its channels"
			);
		}

		// Every migrated HRMP deposit was taken over by the stage.
		let reason =
			network::ct::RuntimeHoldReason::CtMigrator(pallet_ct_migrator::HoldReason::HrmpDeposit);
		let left: Vec<_> = pallet_balances::Holds::<Ct>::iter()
			.filter(|(_, holds)| holds.iter().any(|hold| hold.id == reason))
			.map(|(who, _)| who)
			.collect();
		assert!(left.is_empty(), "HRMP deposits still on the migration's hold: {left:?}");

		log::info!(
			target: "runtime::coretime",
			"HRMP deposits held on Coretime: {} deposit(s) of {} para(s), {} units",
			rc_pre.deposits.len(),
			rc_pre.paras.len(),
			rc_pre.paras.values().sum::<u128>()
		);
	}
}

impl ParaMigrationCheck<AssetHubPara> for HrmpChecker {
	type RcPrePayload = RcHrmpPre;
	type RcPostPayload = ();
	type PrePayload = ();

	fn pre_check(_: &Self::RcPrePayload) -> Self::PrePayload {}

	fn post_check(_: &Self::RcPrePayload, _: &Self::RcPostPayload, _: Self::PrePayload) {}
}
