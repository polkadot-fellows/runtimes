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

//! One-shot purge of stale session keys before validators start collating.
//!
//! `pallet-validator-collators` draws collators among the validators that have session keys on
//! the chain (`ValidatorRegistration = Session`), whenever those keys were set. Keys left from an
//! old collator candidacy or set by accident make a validator eligible just like fresh ones, and a
//! drawn validator without a running collator leaves its Aura slots empty for the whole era.
//!
//! [`PurgeStaleSessionKeys`] removes, once, the session keys of accounts that are not collators
//! today: not in `CollatorSelection::Invulnerables`, not in `CollatorSelection::CandidateList`,
//! not in the current session and not queued for the next. Validators that want to collate
//! register their keys again after the upgrade.
//!
//! It runs in the upgrade block, so everything it reads is bounded. Anyone can add `NextKeys`
//! entries with `set_keys`, and the purge returns their deposit, so it never reads more than
//! `MaxEntries + 1` of them:
//! - the validators given by `Validators`, a bounded source, are always covered;
//! - every other account with keys is covered while `NextKeys` has at most `MaxEntries` entries.
//!   Above that, only the validators are purged and an error is logged.
//!
//! It cleans up what `Session::purge_keys` cleans up: the `NextKeys` entry, the `KeyOwner` entries,
//! the key deposit hold and the consumer reference. Unlike `purge_keys` it never touches an
//! account that does not exist or has no consumer left, so it doesn't create empty accounts or
//! underflow a consumer count for keys whose bookkeeping was already lost.

use alloc::{collections::BTreeSet, vec::Vec};
use core::marker::PhantomData;
use frame_support::{
	traits::{
		fungible::{InspectHold, MutateHold},
		tokens::Precision,
		Get, OnRuntimeUpgrade,
	},
	weights::Weight,
};
use sp_runtime::traits::Zero;

#[cfg(feature = "try-runtime")]
use codec::{Decode, Encode};
#[cfg(feature = "try-runtime")]
use frame_support::traits::fungible::Inspect;

const LOG_TARGET: &str = "runtime::purge-stale-session-keys";

/// The most `NextKeys` entries the Polkadot system chains read to cover accounts that are not
/// validators. 75 accounts have keys on Asset Hub today.
pub const MAX_ENTRIES: u32 = 1_000;

/// The validators whose keys [`PurgeStaleSessionKeys`] removes however many accounts have keys.
///
/// It runs in the upgrade block: the number of entries it reads must be bounded, and not by
/// something anyone can grow cheaply.
pub trait ValidatorAccounts<AccountId> {
	/// The validator accounts, and the weight of reading them.
	fn validator_accounts() -> (BTreeSet<AccountId>, Weight);
}

/// The last validator set that `pallet-validator-collators` received, at most `MaxValidators`.
///
/// Empty before the first set arrives.
pub struct ReceivedValidatorSet<Runtime>(PhantomData<Runtime>);

impl<Runtime: pallet_validator_collators::Config> ValidatorAccounts<Runtime::AccountId>
	for ReceivedValidatorSet<Runtime>
{
	fn validator_accounts() -> (BTreeSet<Runtime::AccountId>, Weight) {
		let validators: BTreeSet<_> =
			pallet_validator_collators::ExternalValidatorSet::<Runtime>::get()
				.map(|set| set.validators.into_inner())
				.unwrap_or_default();
		let db = <Runtime as frame_system::Config>::DbWeight::get();
		// One value of up to `MaxValidators` account ids.
		let proof = Weight::from_parts(0, 1024 + 32 * validators.len() as u64);
		(validators, db.reads(1).saturating_add(proof))
	}
}

/// The accounts whose keys the purge removes.
pub struct Targets<AccountId> {
	/// The accounts to purge.
	pub accounts: BTreeSet<AccountId>,
	/// `false` if `NextKeys` had more than `MaxEntries` entries, so only validators are covered.
	pub all_accounts_covered: bool,
	/// The weight of finding them.
	pub weight: Weight,
}

/// Purges, once, the session keys of accounts that are not collators. See the [module
/// docs](self).
///
/// - `ShipsInSpec`: runs only on the upgrade from a spec version below it, so it can stay in the
///   migration list of a later release without wiping keys registered after it ran. Set it to the
///   `spec_version` of the release that ships it, and check in a test that the runtime's
///   `spec_version` is not above it, or the purge never runs.
/// - `Validators`: the validators whose keys are always covered, see [`ValidatorAccounts`].
/// - `MaxEntries`: the most `NextKeys` entries read to cover every other account.
///
/// Order it after any migration that changes the `SessionKeys` format (the stored keys are decoded
/// with the current format), and before any migration that removes accounts from
/// `CollatorSelection` that should keep their keys.
pub struct PurgeStaleSessionKeys<Runtime, ShipsInSpec, Validators, MaxEntries>(
	PhantomData<(Runtime, ShipsInSpec, Validators, MaxEntries)>,
);

impl<Runtime, ShipsInSpec, Validators, MaxEntries>
	PurgeStaleSessionKeys<Runtime, ShipsInSpec, Validators, MaxEntries>
where
	Runtime: pallet_session::Config<ValidatorId = <Runtime as frame_system::Config>::AccountId>
		+ pallet_collator_selection::Config,
	ShipsInSpec: Get<u32>,
	Validators: ValidatorAccounts<Runtime::AccountId>,
	MaxEntries: Get<u32>,
{
	/// `true` if the chain already runs a spec that ships this migration.
	pub fn already_ran() -> bool {
		frame_system::LastRuntimeUpgrade::<Runtime>::get()
			.is_some_and(|last| last.spec_version.0 >= ShipsInSpec::get())
	}

	/// The accounts whose keys are kept: invulnerables, candidates and the validators of the
	/// current and the next session. All bounded by their pallets' configuration.
	pub fn keep() -> BTreeSet<Runtime::AccountId> {
		let mut keep: BTreeSet<_> =
			pallet_collator_selection::Invulnerables::<Runtime>::get().into_iter().collect();
		keep.extend(
			pallet_collator_selection::CandidateList::<Runtime>::get()
				.into_iter()
				.map(|c| c.who),
		);
		keep.extend(pallet_session::Validators::<Runtime>::get());
		keep.extend(pallet_session::QueuedKeys::<Runtime>::get().into_iter().map(|(who, _)| who));
		keep
	}

	/// The accounts with session keys to purge, reading a bounded number of entries.
	pub fn targets() -> Targets<Runtime::AccountId> {
		let db = <Runtime as frame_system::Config>::DbWeight::get();
		let keep = Self::keep();
		// `Invulnerables`, `CandidateList`, `Validators`, `QueuedKeys`.
		let mut weight = db.reads(4);

		let (validators, validators_weight) = Validators::validator_accounts();
		weight.saturating_accrue(validators_weight);
		// One `NextKeys` read per validator.
		weight.saturating_accrue(
			db.reads(validators.len() as u64)
				.saturating_add(Weight::from_parts(0, 512 * validators.len() as u64)),
		);
		let mut accounts: BTreeSet<_> = validators
			.into_iter()
			.filter(|who| {
				!keep.contains(who) && pallet_session::NextKeys::<Runtime>::contains_key(who)
			})
			.collect();

		let max_entries = MaxEntries::get() as usize;
		let entries: Vec<_> =
			pallet_session::NextKeys::<Runtime>::iter_keys().take(max_entries + 1).collect();
		weight.saturating_accrue(
			db.reads(entries.len() as u64)
				.saturating_add(Weight::from_parts(0, 512 * entries.len() as u64)),
		);
		let all_accounts_covered = entries.len() <= max_entries;
		if all_accounts_covered {
			accounts.extend(entries.into_iter().filter(|who| !keep.contains(who)));
		} else {
			log::error!(
				target: LOG_TARGET,
				"more than {max_entries} accounts have session keys: purging only the keys of \
				 validators that are not collators",
			);
		}

		Targets { accounts, all_accounts_covered, weight }
	}

	/// Removes the keys of `who` with everything `Session::purge_keys` cleans up.
	fn purge(who: &Runtime::AccountId) {
		use sp_runtime::traits::OpaqueKeys;

		let Some(keys) = pallet_session::NextKeys::<Runtime>::take(who) else { return };
		for id in <Runtime as pallet_session::Config>::Keys::key_ids() {
			let owner_key = (*id, keys.get_raw(*id).to_vec());
			if pallet_session::KeyOwner::<Runtime>::get(&owner_key).as_ref() == Some(who) {
				pallet_session::KeyOwner::<Runtime>::remove(&owner_key);
			}
		}

		let reason = pallet_session::HoldReason::Keys.into();
		let held = <Runtime as pallet_session::Config>::Currency::balance_on_hold(&reason, who);
		if !held.is_zero() {
			let _ = <Runtime as pallet_session::Config>::Currency::release_all(
				&reason,
				who,
				Precision::BestEffort,
			);
		}

		// Keys set by an extrinsic took a consumer reference; keys set externally did not. Some old
		// keys lost theirs (or their account) already: leave those accounts as they are.
		let externally_set = pallet_session::ExternallySetKeys::<Runtime>::take(who).is_some();
		if !externally_set &&
			frame_system::Account::<Runtime>::contains_key(who) &&
			frame_system::Pallet::<Runtime>::consumers(who) > 0
		{
			frame_system::Pallet::<Runtime>::dec_consumers(who);
		}

		log::info!(target: LOG_TARGET, "purged the session keys of {who:?}");
	}
}

impl<Runtime, ShipsInSpec, Validators, MaxEntries> OnRuntimeUpgrade
	for PurgeStaleSessionKeys<Runtime, ShipsInSpec, Validators, MaxEntries>
where
	Runtime: pallet_session::Config<ValidatorId = <Runtime as frame_system::Config>::AccountId>
		+ pallet_collator_selection::Config,
	ShipsInSpec: Get<u32>,
	Validators: ValidatorAccounts<Runtime::AccountId>,
	MaxEntries: Get<u32>,
{
	fn on_runtime_upgrade() -> Weight {
		let db = <Runtime as frame_system::Config>::DbWeight::get();
		// `LastRuntimeUpgrade`.
		let mut weight = db.reads(1);
		if Self::already_ran() {
			log::info!(target: LOG_TARGET, "already ran, skipping");
			return weight;
		}

		let Targets { accounts, all_accounts_covered, weight: targets_weight } = Self::targets();
		weight.saturating_accrue(targets_weight);
		accounts.iter().for_each(Self::purge);
		let purged = accounts.len() as u64;
		log::info!(
			target: LOG_TARGET,
			"purged the session keys of {purged} accounts{}",
			if all_accounts_covered { "" } else { ", validators only" },
		);

		// Per purged account: `NextKeys` take, 2 `KeyOwner` reads and removals (Aura and authority
		// discovery), the hold, `ExternallySetKeys`, and `System::Account`. `DbWeight` only covers
		// `ref_time`; the proof size is a rough upper bound of the leaves and branch nodes touched.
		weight.saturating_accrue(
			db.reads_writes(6, 6)
				.saturating_add(Weight::from_parts(0, 2048))
				.saturating_mul(purged),
		);
		weight.saturating_add(Weight::from_parts(0, 4096))
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<Vec<u8>, sp_runtime::TryRuntimeError> {
		if Self::already_ran() {
			return Ok(Vec::new());
		}
		let Targets { accounts, all_accounts_covered, .. } = Self::targets();
		let targets: Vec<_> = accounts
			.into_iter()
			.map(|who| {
				// The consumers `purge` leaves: one less for the keys, unless it must not touch the
				// account. Releasing the deposit can drop one more, the one `pallet_balances`
				// takes while an account has any hold.
				let consumers = frame_system::Pallet::<Runtime>::consumers(&who);
				let exists = frame_system::Account::<Runtime>::contains_key(&who);
				let external = pallet_session::ExternallySetKeys::<Runtime>::contains_key(&who);
				let expected =
					if exists && !external { consumers.saturating_sub(1) } else { consumers };
				let deposit = <Runtime as pallet_session::Config>::Currency::balance_on_hold(
					&pallet_session::HoldReason::Keys.into(),
					&who,
				);
				(who, exists, expected, !deposit.is_zero())
			})
			.collect();
		let purged: BTreeSet<_> = targets.iter().map(|(who, ..)| who.clone()).collect();
		// Off chain, so reading every entry is fine here.
		let kept: Vec<_> = pallet_session::NextKeys::<Runtime>::iter()
			.filter(|(who, _)| !purged.contains(who))
			.collect();
		let issuance = <Runtime as pallet_session::Config>::Currency::total_issuance();
		log::info!(
			target: LOG_TARGET,
			"pre_upgrade: {} accounts with keys, {} to purge{}",
			kept.len() + targets.len(),
			targets.len(),
			if all_accounts_covered { "" } else { ", validators only" },
		);
		Ok((targets, kept, issuance).encode())
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
		use frame_support::ensure;

		if state.is_empty() {
			return Ok(());
		}
		type Balance<R> = <<R as pallet_session::Config>::Currency as Inspect<
			<R as frame_system::Config>::AccountId,
		>>::Balance;
		#[allow(clippy::type_complexity)]
		let (targets, kept, issuance): (
			Vec<(Runtime::AccountId, bool, u32, bool)>,
			Vec<(Runtime::AccountId, <Runtime as pallet_session::Config>::Keys)>,
			Balance<Runtime>,
		) = Decode::decode(&mut &state[..]).map_err(|_| "cannot decode the pre_upgrade state")?;

		// Exactly the targets lost their keys; every other account's keys are unchanged.
		ensure!(
			pallet_session::NextKeys::<Runtime>::iter().count() == kept.len(),
			"the purge removed keys of an account it did not target",
		);
		for (who, keys) in &kept {
			ensure!(
				pallet_session::NextKeys::<Runtime>::get(who).as_ref() == Some(keys),
				"the keys of a kept account changed",
			);
		}
		// Every invulnerable and candidate keeps its keys.
		let purged: BTreeSet<_> = targets.iter().map(|(who, ..)| who.clone()).collect();
		ensure!(
			pallet_collator_selection::Invulnerables::<Runtime>::get()
				.iter()
				.chain(
					pallet_collator_selection::CandidateList::<Runtime>::get()
						.iter()
						.map(|c| &c.who)
				)
				.all(|who| !purged.contains(who)),
			"the purge removed the keys of a collator",
		);

		// Nothing is left of the purged keys.
		ensure!(
			pallet_session::KeyOwner::<Runtime>::iter_values()
				.all(|owner| !purged.contains(&owner)),
			"a purged account still owns a key",
		);
		let reason = pallet_session::HoldReason::Keys.into();
		for (who, existed, expected_consumers, had_deposit) in &targets {
			ensure!(
				<Runtime as pallet_session::Config>::Currency::balance_on_hold(&reason, who)
					.is_zero(),
				"a purged account still has a key deposit on hold",
			);
			ensure!(
				frame_system::Account::<Runtime>::contains_key(who) == *existed,
				"the purge created or removed an account",
			);
			let consumers = frame_system::Pallet::<Runtime>::consumers(who);
			ensure!(
				consumers == *expected_consumers ||
					(*had_deposit && consumers.saturating_add(1) == *expected_consumers),
				"a purged account's consumers don't match the references the purge released",
			);
		}

		ensure!(
			<Runtime as pallet_session::Config>::Currency::total_issuance() == issuance,
			"the purge changed the total issuance",
		);
		log::info!(
			target: LOG_TARGET,
			"post_upgrade: purged {} accounts, kept {}",
			targets.len(),
			kept.len(),
		);
		Ok(())
	}
}
