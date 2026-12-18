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

//! One-time purge of stale session keys before validators start collating.
//!
//! `pallet-validator-collators` can draw any validator with session keys as a collator, however
//! old the keys. A drawn validator that runs no collator leaves its Aura slots empty.
//!
//! [`PurgeStaleSessionKeys`] removes the keys of every account that is not an invulnerable, a
//! candidate, or in the current or next session. Validators set keys again after the upgrade.
//!
//! It runs in the upgrade block and anyone can add `NextKeys` entries, so its reads are bounded:
//! - validators from `Validators` are always checked. On People and Bulletin that set is still
//!   empty at the upgrade;
//! - other accounts are checked only if `NextKeys` has at most `MaxEntries` entries. Otherwise an
//!   error is logged.
//!
//! It cleans up like `Session::purge_keys`: `NextKeys`, `KeyOwner`, the deposit hold and the
//! consumer reference. It skips the consumer of accounts that are gone or have none.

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

/// Most `NextKeys` entries read to check accounts that are not validators.
pub const MAX_ENTRIES: u32 = 1_000;

/// Validators always checked by [`PurgeStaleSessionKeys`]. Must come from a bounded source that
/// can't be grown cheaply.
pub trait ValidatorAccounts<AccountId> {
	/// The validators and the weight of reading them.
	fn validator_accounts() -> (BTreeSet<AccountId>, Weight);
}

/// The last validator set `pallet-validator-collators` received. Empty until the first one.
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

/// Accounts to purge.
pub struct Targets<AccountId> {
	/// The accounts.
	pub accounts: BTreeSet<AccountId>,
	/// `false` if `NextKeys` had over `MaxEntries` entries, so only validators were checked.
	pub all_accounts_covered: bool,
	/// Weight of finding them.
	pub weight: Weight,
}

/// One-time purge of non-collator session keys. See the [module docs](self).
///
/// - `ShipsInSpec`: spec version of the release that ships it. Runs only when upgrading from a
///   lower version.
/// - `Validators`: validators always checked, see [`ValidatorAccounts`].
/// - `MaxEntries`: most `NextKeys` entries read for other accounts.
///
/// Run it after any migration that changes the `SessionKeys` format, and before any migration that
/// removes collators that should keep their keys.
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
	/// `true` if the chain already runs `ShipsInSpec` or later.
	pub fn already_ran() -> bool {
		frame_system::LastRuntimeUpgrade::<Runtime>::get()
			.is_some_and(|last| last.spec_version.0 >= ShipsInSpec::get())
	}

	/// Accounts that keep their keys: invulnerables, candidates and current and next session
	/// validators.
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

	/// Accounts to purge, using bounded reads.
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
				"over {max_entries} accounts have session keys: purging validators only",
			);
		}

		Targets { accounts, all_accounts_covered, weight }
	}

	/// Removes the keys of `who`, like `Session::purge_keys`.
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

		// Only keys set by extrinsic hold a consumer. Skip accounts that lost it or are gone.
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

		// Per account: `NextKeys`, 2 `KeyOwner`, the hold, `ExternallySetKeys` and
		// `System::Account`. The proof size is a rough upper bound.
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
				// Consumers after `purge`: one less for the keys, unless skipped. Releasing the
				// hold can drop one more, taken by `pallet_balances`.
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
		// Off chain: reading all entries is fine.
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

		// Only the targets lost their keys.
		ensure!(
			pallet_session::NextKeys::<Runtime>::iter().count() == kept.len(),
			"removed keys of an account not targeted",
		);
		for (who, keys) in &kept {
			ensure!(
				pallet_session::NextKeys::<Runtime>::get(who).as_ref() == Some(keys),
				"the keys of a kept account changed",
			);
		}
		// Collators keep their keys.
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
			"removed the keys of a collator",
		);

		// Nothing of the purged keys is left.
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
				"created or removed an account",
			);
			let consumers = frame_system::Pallet::<Runtime>::consumers(who);
			ensure!(
				consumers == *expected_consumers ||
					(*had_deposit && consumers.saturating_add(1) == *expected_consumers),
				"wrong consumers on a purged account",
			);
		}

		ensure!(
			<Runtime as pallet_session::Config>::Currency::total_issuance() == issuance,
			"total issuance changed",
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
