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
//! [`PurgeStaleSessionKeys`] removes, once, the session keys of every account that is not a
//! collator today: not in `CollatorSelection::Invulnerables`, not in
//! `CollatorSelection::CandidateList`, not in the current session and not queued for the next.
//! Validators that want to collate register their keys again after the upgrade. Every key set
//! before the authority-discovery upgrade carries a placeholder authority-discovery key and has
//! to be set again anyway.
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

/// Purges, once, the session keys of every account that is not a collator.
///
/// Runs only on the upgrade from a spec version below `ShipsInSpec`, so it can stay in the
/// migration list of a later release without wiping keys registered after it ran.
///
/// Order it after any migration that changes the `SessionKeys` format (the stored keys are decoded
/// with the current format), and before any migration that removes accounts from
/// `CollatorSelection` that should keep their keys.
pub struct PurgeStaleSessionKeys<Runtime, ShipsInSpec>(PhantomData<(Runtime, ShipsInSpec)>);

impl<Runtime, ShipsInSpec> PurgeStaleSessionKeys<Runtime, ShipsInSpec>
where
	Runtime: pallet_session::Config<ValidatorId = <Runtime as frame_system::Config>::AccountId>
		+ pallet_collator_selection::Config,
	ShipsInSpec: Get<u32>,
{
	/// `true` if the chain already runs a spec that ships this migration.
	pub fn already_ran() -> bool {
		frame_system::LastRuntimeUpgrade::<Runtime>::get()
			.is_some_and(|last| last.spec_version.0 >= ShipsInSpec::get())
	}

	/// The accounts whose keys are kept: invulnerables, candidates and the validators of the
	/// current and the next session.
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

	/// The accounts with session keys that are not in [`Self::keep`].
	pub fn stale() -> Vec<Runtime::AccountId> {
		let keep = Self::keep();
		pallet_session::NextKeys::<Runtime>::iter_keys()
			.filter(|who| !keep.contains(who))
			.collect()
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

impl<Runtime, ShipsInSpec> OnRuntimeUpgrade for PurgeStaleSessionKeys<Runtime, ShipsInSpec>
where
	Runtime: pallet_session::Config<ValidatorId = <Runtime as frame_system::Config>::AccountId>
		+ pallet_collator_selection::Config,
	ShipsInSpec: Get<u32>,
{
	fn on_runtime_upgrade() -> Weight {
		let db = <Runtime as frame_system::Config>::DbWeight::get();
		if Self::already_ran() {
			log::info!(target: LOG_TARGET, "already ran, skipping");
			return db.reads(1);
		}

		let entries = pallet_session::NextKeys::<Runtime>::iter_keys().count() as u64;
		let stale = Self::stale();
		stale.iter().for_each(Self::purge);
		let purged = stale.len() as u64;
		log::info!(
			target: LOG_TARGET,
			"purged the session keys of {purged} of {entries} accounts",
		);

		// Fixed: `LastRuntimeUpgrade`, `Invulnerables`, `CandidateList`, `Validators`,
		// `QueuedKeys`. Then two reads per `NextKeys` entry, counting them and finding the stale
		// ones. Per purged account: `NextKeys` take, 2 `KeyOwner` reads and removals (Aura and
		// authority discovery), the hold, `ExternallySetKeys`, and `System::Account`.
		let ref_time = db
			.reads(5 + 2 * entries)
			.saturating_add(db.reads_writes(6, 6).saturating_mul(purged));
		// `DbWeight` only covers `ref_time`. Rough proof size: the trie paths to the touched
		// prefixes, plus per key read or written its leaf and its share of branch nodes.
		let proof = Weight::from_parts(0, 4096 + 512 * entries + 2048 * purged);
		ref_time.saturating_add(proof)
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<Vec<u8>, sp_runtime::TryRuntimeError> {
		if Self::already_ran() {
			return Ok(Vec::new());
		}
		let keep = Self::keep();
		let stale: Vec<_> = Self::stale()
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
		let kept: Vec<_> = pallet_session::NextKeys::<Runtime>::iter()
			.filter(|(who, _)| keep.contains(who))
			.collect();
		let issuance = <Runtime as pallet_session::Config>::Currency::total_issuance();
		log::info!(
			target: LOG_TARGET,
			"pre_upgrade: {} accounts with keys, {} to purge",
			kept.len() + stale.len(),
			stale.len(),
		);
		Ok((stale, kept, issuance).encode())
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
		let (stale, kept, issuance): (
			Vec<(Runtime::AccountId, bool, u32, bool)>,
			Vec<(Runtime::AccountId, <Runtime as pallet_session::Config>::Keys)>,
			Balance<Runtime>,
		) = Decode::decode(&mut &state[..]).map_err(|_| "cannot decode the pre_upgrade state")?;

		// Only the kept accounts have keys left, and theirs are unchanged.
		ensure!(
			pallet_session::NextKeys::<Runtime>::iter().count() == kept.len(),
			"accounts outside the keep set still have keys",
		);
		for (who, keys) in &kept {
			ensure!(
				pallet_session::NextKeys::<Runtime>::get(who).as_ref() == Some(keys),
				"the keys of a kept account changed",
			);
		}

		// Nothing is left of the purged keys.
		let purged: BTreeSet<_> = stale.iter().map(|(who, ..)| who.clone()).collect();
		ensure!(
			pallet_session::KeyOwner::<Runtime>::iter_values()
				.all(|owner| !purged.contains(&owner)),
			"a purged account still owns a key",
		);
		let reason = pallet_session::HoldReason::Keys.into();
		for (who, existed, expected_consumers, had_deposit) in &stale {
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
		log::info!(target: LOG_TARGET, "post_upgrade: purged {} accounts, kept {}", stale.len(), kept.len());
		Ok(())
	}
}
