// Copyright (C) Parity Technologies (UK) Ltd.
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
// along with Polkadot.  If not, see <http://www.gnu.org/licenses/>.

//! Removes the `Session::KeyOwner` rows whose recorded owner no longer holds the key.
//!
//! `KeyOwner` maps a session key to the validator that registered it. `set_keys` and `purge_keys`
//! keep it in step with `NextKeys`, but 666 rows of the `asgn`, `babe`, `gran` and `para` key types
//! point at an owner that holds no such key in `NextKeys` or `QueuedKeys`. Their history is
//! consistent with the write-order bug fixed in paritytech/substrate#8538. Nothing removes them:
//! `purge_keys` only clears the keys an owner holds now, and `set_keys` refuses a key whose row
//! names someone else. See <https://github.com/polkadot-fellows/runtimes/issues/1425>.
//!
//! The rows are listed in [`list::ORPHANS`]. Each one is checked against live state again before it
//! is removed, so the list cannot remove a registration made after it was taken.

use crate::{AccountId, Runtime, SessionKeys};
use alloc::collections::BTreeMap;
use frame_support::{traits::OnRuntimeUpgrade, weights::Weight};
use pallet_session::{KeyOwner, NextKeys, QueuedKeys};
use sp_core::crypto::KeyTypeId;
use sp_runtime::traits::OpaqueKeys;
#[cfg(feature = "try-runtime")]
use {
	alloc::vec::Vec,
	codec::{Decode, Encode},
	frame_support::ensure,
	sp_runtime::TryRuntimeError,
};

mod list;

const LOG_TARGET: &str = "runtime::polkadot::migrations";

/// A `KeyOwner` row: key type and key.
type Row = (KeyTypeId, [u8; 32]);

/// The listed rows that are still orphaned, with the number of storage reads it took to find them.
///
/// A row is kept, and left out of the result, if it no longer records the listed owner, or if any
/// validator holds its key under the same key type in `NextKeys` or `QueuedKeys`.
fn orphaned_rows() -> (BTreeMap<Row, AccountId>, u64) {
	let mut reads = 0;
	let mut rows = BTreeMap::new();
	for (owner, keys) in list::ORPHANS {
		let owner = AccountId::from(*owner);
		for (id, key) in *keys {
			let id = KeyTypeId(*id);
			reads += 1;
			match KeyOwner::<Runtime>::get((id, &key[..])) {
				Some(current) if current == owner => {
					rows.insert((id, *key), owner.clone());
				},
				None => log::debug!(
					target: LOG_TARGET,
					"The {id:?} key owner row of {owner:?} is already gone"
				),
				Some(current) => log::warn!(
					target: LOG_TARGET,
					"Keeping the {id:?} key owner row of {owner:?}, it now records {current:?}"
				),
			}
		}
	}
	if rows.is_empty() {
		return (rows, reads);
	}

	let mut keep_held = |who: &AccountId, keys: &SessionKeys| {
		for id in SessionKeys::key_ids() {
			let Ok(key) = <[u8; 32]>::try_from(keys.get_raw(*id)) else { continue };
			if let Some(owner) = rows.remove(&(*id, key)) {
				log::warn!(
					target: LOG_TARGET,
					"Keeping the {id:?} key owner row of {owner:?}, {who:?} holds the key"
				);
			}
		}
	};
	for (who, keys) in NextKeys::<Runtime>::iter() {
		reads += 1;
		keep_held(&who, &keys);
	}
	reads += 1;
	for (who, keys) in QueuedKeys::<Runtime>::get() {
		keep_held(&who, &keys);
	}
	(rows, reads)
}

/// Removes the rows of [`list::ORPHANS`] that are still orphaned, see [`orphaned_rows`].
///
/// Bounded by the list: at most 666 rows are read and removed, plus one read per `NextKeys` entry
/// and one for `QueuedKeys`. Running it again removes nothing. The session keys are scanned again
/// only if some listed row still records its listed owner, because a validator holds the key.
pub struct RemoveOrphanedSessionKeyOwners;

impl OnRuntimeUpgrade for RemoveOrphanedSessionKeyOwners {
	fn on_runtime_upgrade() -> Weight {
		let (rows, reads) = orphaned_rows();
		for (id, key) in rows.keys() {
			KeyOwner::<Runtime>::remove((*id, &key[..]));
		}
		log::info!(
			target: LOG_TARGET,
			"Removed {} of {} listed orphaned session key owner rows",
			rows.len(),
			list::ORPHAN_COUNT
		);
		<Runtime as frame_system::Config>::DbWeight::get().reads_writes(reads, rows.len() as u64)
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<Vec<u8>, TryRuntimeError> {
		let removable: Vec<Row> = orphaned_rows().0.into_keys().collect();
		log::info!(target: LOG_TARGET, "{} orphaned session key owner rows to remove", removable.len());
		Ok((KeyOwner::<Runtime>::iter_keys().count() as u32, removable, session_keys_state())
			.encode())
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: Vec<u8>) -> Result<(), TryRuntimeError> {
		let (count, removable, keys) = <(u32, Vec<Row>, ([u8; 32], u32))>::decode(&mut &state[..])
			.map_err(|_| "Failed to decode pre-upgrade state")?;
		ensure!(
			removable
				.iter()
				.all(|(id, key)| !KeyOwner::<Runtime>::contains_key((*id, &key[..]))),
			"An orphaned session key owner row is still there"
		);
		ensure!(
			KeyOwner::<Runtime>::iter_keys().count() as u32 == count - removable.len() as u32,
			"Session key owner rows other than the orphaned ones were added or removed"
		);
		let (digest, resolved) = session_keys_state();
		ensure!(digest == keys.0, "Registered or queued session keys changed");
		ensure!(resolved == keys.1, "A registered or queued session key lost its owner row");
		Ok(())
	}
}

/// A digest of `NextKeys` and `QueuedKeys`, and how many keys in them have a `KeyOwner` row that
/// names the validator holding them.
#[cfg(feature = "try-runtime")]
fn session_keys_state() -> ([u8; 32], u32) {
	let next: Vec<_> = NextKeys::<Runtime>::iter().collect();
	let queued = QueuedKeys::<Runtime>::get();
	let resolved = next
		.iter()
		.chain(queued.iter())
		.flat_map(|(who, keys)| {
			SessionKeys::key_ids().iter().filter(move |id| {
				KeyOwner::<Runtime>::get((**id, keys.get_raw(**id))).as_ref() == Some(who)
			})
		})
		.count() as u32;
	(sp_io::hashing::blake2_256(&(next, queued).encode()), resolved)
}

#[cfg(test)]
mod tests {
	use super::*;
	use codec::Decode;

	/// Session keys that hold `key` under `id`, with every other key set to `filler`.
	fn keys_holding(id: KeyTypeId, key: [u8; 32], filler: u8) -> SessionKeys {
		let position = SessionKeys::key_ids().iter().position(|i| *i == id).unwrap();
		// Five 32-byte keys, then the 33-byte BEEFY key.
		let mut raw = [filler; 5 * 32 + 33];
		raw[position * 32..position * 32 + 32].copy_from_slice(&key);
		let keys = SessionKeys::decode(&mut &raw[..]).unwrap();
		assert_eq!(keys.get_raw(id), key);
		keys
	}

	fn listed(owner: usize) -> (AccountId, Row) {
		let (who, keys) = list::ORPHANS[owner];
		(AccountId::from(who), (KeyTypeId(keys[0].0), keys[0].1))
	}

	fn owner_of((id, key): Row) -> Option<AccountId> {
		KeyOwner::<Runtime>::get((id, &key[..]))
	}

	fn all_rows() -> impl Iterator<Item = (AccountId, Row)> {
		list::ORPHANS.iter().flat_map(|(owner, keys)| {
			keys.iter().map(|(id, key)| (AccountId::from(*owner), (KeyTypeId(*id), *key)))
		})
	}

	const OTHER: [u8; 32] = [0xaa; 32];
	const UNLISTED: Row = (KeyTypeId(*b"gran"), [7; 32]);

	/// Every listed row, and these that must be kept:
	/// 0. a listed row that now records someone else,
	/// 1. a listed row whose key another validator holds in `NextKeys`,
	/// 2. a listed row whose key another validator holds in `QueuedKeys`,
	/// 3. a listed row whose key its owner registered again,
	/// 4. a row that is not listed.
	fn orphaned_state() -> sp_io::TestExternalities {
		let mut ext = sp_io::TestExternalities::default();
		ext.execute_with(|| {
			for (owner, (id, key)) in all_rows() {
				KeyOwner::<Runtime>::insert((id, key.to_vec()), owner);
			}
			let other = AccountId::from(OTHER);

			let (_, (id, key)) = listed(0);
			KeyOwner::<Runtime>::insert((id, key.to_vec()), other.clone());

			let (_, (id, key)) = listed(1);
			NextKeys::<Runtime>::insert(other.clone(), keys_holding(id, key, 1));

			let (_, (id, key)) = listed(2);
			QueuedKeys::<Runtime>::put(vec![(other.clone(), keys_holding(id, key, 2))]);

			let (owner, (id, key)) = listed(3);
			NextKeys::<Runtime>::insert(owner, keys_holding(id, key, 3));

			KeyOwner::<Runtime>::insert((UNLISTED.0, UNLISTED.1.to_vec()), other);
		});
		ext
	}

	#[test]
	fn list_matches_the_report() {
		let rows: Vec<_> = all_rows().collect();
		assert_eq!(rows.len(), list::ORPHAN_COUNT);
		assert_eq!(rows.len(), 666);
		let unique: alloc::collections::BTreeSet<_> = rows.iter().map(|(_, row)| *row).collect();
		assert_eq!(unique.len(), rows.len());
		for (id, count) in [(*b"asgn", 154), (*b"babe", 166), (*b"gran", 191), (*b"para", 155)] {
			assert_eq!(rows.iter().filter(|(_, (i, _))| i.0 == id).count(), count);
		}
	}

	#[test]
	fn removes_only_rows_that_are_still_orphaned() {
		orphaned_state().execute_with(|| {
			let next: Vec<_> = NextKeys::<Runtime>::iter().collect();
			let queued = QueuedKeys::<Runtime>::get();

			RemoveOrphanedSessionKeyOwners::on_runtime_upgrade();

			let kept: Vec<_> = (0..4).map(|i| listed(i).1).collect();
			for (_, row) in all_rows() {
				if !kept.contains(&row) {
					assert_eq!(owner_of(row), None);
				}
			}
			assert_eq!(owner_of(kept[0]), Some(AccountId::from(OTHER)));
			for (i, row) in kept.iter().enumerate().skip(1) {
				assert_eq!(owner_of(*row), Some(listed(i).0));
			}
			assert_eq!(owner_of(UNLISTED), Some(AccountId::from(OTHER)));
			assert_eq!(KeyOwner::<Runtime>::iter_keys().count(), 5);

			assert_eq!(NextKeys::<Runtime>::iter().collect::<Vec<_>>(), next);
			assert_eq!(QueuedKeys::<Runtime>::get(), queued);
		});
	}

	#[test]
	fn second_run_removes_nothing() {
		orphaned_state().execute_with(|| {
			RemoveOrphanedSessionKeyOwners::on_runtime_upgrade();
			let rows = KeyOwner::<Runtime>::iter().collect::<Vec<_>>();

			let weight = RemoveOrphanedSessionKeyOwners::on_runtime_upgrade();

			assert_eq!(KeyOwner::<Runtime>::iter().collect::<Vec<_>>(), rows);
			assert_eq!(
				weight,
				// The kept rows that still record their listed owner are checked against the two
				// `NextKeys` entries and `QueuedKeys` again.
				<Runtime as frame_system::Config>::DbWeight::get()
					.reads(list::ORPHAN_COUNT as u64 + 2 + 1)
			);
		});
	}

	#[cfg(feature = "try-runtime")]
	#[test]
	fn try_runtime_checks() {
		orphaned_state().execute_with(|| {
			assert!(RemoveOrphanedSessionKeyOwners::try_on_runtime_upgrade(true).is_ok());
		});
		// A row that is not listed disappears during the upgrade.
		orphaned_state().execute_with(|| {
			let state = RemoveOrphanedSessionKeyOwners::pre_upgrade().unwrap();
			RemoveOrphanedSessionKeyOwners::on_runtime_upgrade();
			KeyOwner::<Runtime>::remove((UNLISTED.0, &UNLISTED.1[..]));
			assert!(RemoveOrphanedSessionKeyOwners::post_upgrade(state).is_err());
		});
	}
}
