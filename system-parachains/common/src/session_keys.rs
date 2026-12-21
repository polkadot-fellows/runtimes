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
//! [`PurgeSessionKeys`] removes the keys of a fixed list of accounts, read from live state. It
//! skips accounts that are collators by then: invulnerables, candidates and accounts in the
//! current or next session.
//!
//! It never removes a consumer reference. Some listed keys hold none, and removing one there would
//! take another pallet's. So the consumer of keys that hold one stays: at most one per account.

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
use sp_runtime::traits::{OpaqueKeys, Zero};

const LOG_TARGET: &str = "runtime::purge-session-keys";

/// Removes the session keys of each account in `Accounts`: `NextKeys`, `KeyOwner` and
/// `ExternallySetKeys`, and returns the key deposit. Consumer references are left as they are.
///
/// It runs only when upgrading from a spec below `ShipsInSpec`, so it runs once.
pub struct PurgeSessionKeys<Runtime, ShipsInSpec, Accounts>(
	PhantomData<(Runtime, ShipsInSpec, Accounts)>,
);

impl<Runtime, ShipsInSpec, Accounts> PurgeSessionKeys<Runtime, ShipsInSpec, Accounts>
where
	Runtime: pallet_session::Config<ValidatorId = <Runtime as frame_system::Config>::AccountId>
		+ pallet_collator_selection::Config,
	Runtime::AccountId: From<[u8; 32]>,
	ShipsInSpec: Get<u32>,
	Accounts: Get<&'static [[u8; 32]]>,
{
	/// `true` if the chain already runs `ShipsInSpec` or later.
	pub fn already_ran() -> bool {
		frame_system::LastRuntimeUpgrade::<Runtime>::get()
			.is_some_and(|last| last.spec_version.0 >= ShipsInSpec::get())
	}

	/// Invulnerables, candidates and current and next session validators.
	pub fn collators() -> BTreeSet<Runtime::AccountId> {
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

	/// The listed accounts that have keys and are not collators.
	pub fn targets() -> Vec<Runtime::AccountId> {
		let collators = Self::collators();
		Accounts::get()
			.iter()
			.map(|raw| Runtime::AccountId::from(*raw))
			.filter(|who| {
				!collators.contains(who) && pallet_session::NextKeys::<Runtime>::contains_key(who)
			})
			.collect()
	}

	fn purge(who: &Runtime::AccountId) {
		let Some(keys) = pallet_session::NextKeys::<Runtime>::take(who) else { return };
		for id in <Runtime as pallet_session::Config>::Keys::key_ids() {
			let owner_key = (*id, keys.get_raw(*id).to_vec());
			if pallet_session::KeyOwner::<Runtime>::get(&owner_key).as_ref() == Some(who) {
				pallet_session::KeyOwner::<Runtime>::remove(&owner_key);
			}
		}
		pallet_session::ExternallySetKeys::<Runtime>::remove(who);

		let reason = pallet_session::HoldReason::Keys.into();
		if !<Runtime as pallet_session::Config>::Currency::balance_on_hold(&reason, who).is_zero() {
			let _ = <Runtime as pallet_session::Config>::Currency::release_all(
				&reason,
				who,
				Precision::BestEffort,
			);
		}
	}
}

impl<Runtime, ShipsInSpec, Accounts> OnRuntimeUpgrade
	for PurgeSessionKeys<Runtime, ShipsInSpec, Accounts>
where
	Runtime: pallet_session::Config<ValidatorId = <Runtime as frame_system::Config>::AccountId>
		+ pallet_collator_selection::Config,
	Runtime::AccountId: From<[u8; 32]>,
	ShipsInSpec: Get<u32>,
	Accounts: Get<&'static [[u8; 32]]>,
{
	fn on_runtime_upgrade() -> Weight {
		let db = <Runtime as frame_system::Config>::DbWeight::get();
		if Self::already_ran() {
			log::info!(target: LOG_TARGET, "already ran, skipping");
			return db.reads(1);
		}
		let targets = Self::targets();
		targets.iter().for_each(Self::purge);
		log::info!(target: LOG_TARGET, "purged the session keys of {} accounts", targets.len());

		let listed = Accounts::get().len() as u64;
		let purged = targets.len() as u64;
		// `LastRuntimeUpgrade` and collators: 5 reads. Per listed account: `NextKeys`. Per purged
		// account: `NextKeys`, 2 `KeyOwner`, `ExternallySetKeys`, the hold and `System::Account`.
		db.reads(5 + listed)
			.saturating_add(db.reads_writes(5, 6).saturating_mul(purged))
			.saturating_add(Weight::from_parts(0, 2048).saturating_mul(purged))
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<Vec<u8>, sp_runtime::TryRuntimeError> {
		use codec::Encode;
		use frame_support::traits::fungible::Inspect;
		if Self::already_ran() {
			return Ok(Vec::new());
		}
		let reason = pallet_session::HoldReason::Keys.into();
		let targets: Vec<_> = Self::targets()
			.into_iter()
			.map(|who| {
				let exists = frame_system::Account::<Runtime>::contains_key(&who);
				let consumers = frame_system::Pallet::<Runtime>::consumers(&who);
				let deposit =
					!<Runtime as pallet_session::Config>::Currency::balance_on_hold(&reason, &who)
						.is_zero();
				(who, exists, consumers, deposit)
			})
			.collect();
		let others = pallet_session::NextKeys::<Runtime>::iter_keys().count() - targets.len();
		let issuance = <Runtime as pallet_session::Config>::Currency::total_issuance();
		log::info!(target: LOG_TARGET, "pre_upgrade: {} to purge, {others} keep keys", targets.len());
		Ok((targets, others as u32, issuance).encode())
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
		if state.is_empty() {
			return Ok(());
		}
		use codec::Decode;
		use frame_support::{ensure, traits::fungible::Inspect};
		type Balance<R> = <<R as pallet_session::Config>::Currency as Inspect<
			<R as frame_system::Config>::AccountId,
		>>::Balance;
		type Target<R> = (<R as frame_system::Config>::AccountId, bool, u32, bool);
		type State<R> = (Vec<Target<R>>, u32, Balance<R>);
		let (targets, others, issuance): State<Runtime> =
			Decode::decode(&mut &state[..]).map_err(|_| "cannot decode the pre_upgrade state")?;

		ensure!(
			pallet_session::NextKeys::<Runtime>::iter_keys().count() == others as usize,
			"removed the keys of an account not targeted",
		);
		let reason = pallet_session::HoldReason::Keys.into();
		for (who, existed, consumers, deposit) in &targets {
			ensure!(
				frame_system::Account::<Runtime>::contains_key(who) == *existed,
				"created or removed an account",
			);
			// Only pallet-balances may drop its own consumer, when the deposit was all it held.
			let now = frame_system::Pallet::<Runtime>::consumers(who);
			ensure!(
				now == *consumers || (*deposit && now.saturating_add(1) == *consumers),
				"changed the consumers of a purged account",
			);
			ensure!(
				<Runtime as pallet_session::Config>::Currency::balance_on_hold(&reason, who)
					.is_zero(),
				"a purged account still has a key deposit on hold",
			);
		}
		let targets: BTreeSet<_> = targets.into_iter().map(|(who, ..)| who).collect();
		ensure!(
			pallet_session::KeyOwner::<Runtime>::iter_values().all(|o| !targets.contains(&o)),
			"a purged account still owns a key",
		);
		ensure!(
			<Runtime as pallet_session::Config>::Currency::total_issuance() == issuance,
			"total issuance changed",
		);
		Ok(())
	}
}
