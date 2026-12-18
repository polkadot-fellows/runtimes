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

//! Removes the `Session::KeyOwner` rows of the `imon` key type.
//!
//! `imon` was the key type of `im-online`, which left `SessionKeys` in #178. The upgrade of the
//! session keys then only cleared the `KeyOwner` rows of keys held in `NextKeys` at the time, so
//! older `imon` rows stayed. No key type in `SessionKeys` is `imon`, so no registration can refer
//! to them, and `purge_keys` never clears them. See
//! <https://github.com/polkadot-fellows/runtimes/issues/1434>.
//!
//! The rows are listed in [`list::IM_ONLINE_KEYS`]. They are removed only while `imon` is not a key
//! type in `SessionKeys`.

use crate::{Runtime, SessionKeys};
use frame_support::{traits::OnRuntimeUpgrade, weights::Weight};
use pallet_session::KeyOwner;
use sp_core::crypto::key_types::IM_ONLINE;
use sp_runtime::traits::OpaqueKeys;
#[cfg(feature = "try-runtime")]
use {
	alloc::vec::Vec,
	codec::{Decode, Encode},
	frame_support::ensure,
	pallet_session::{NextKeys, QueuedKeys},
	sp_core::crypto::KeyTypeId,
	sp_runtime::TryRuntimeError,
};

mod list;

const LOG_TARGET: &str = "runtime::polkadot::migrations";

/// Whether `imon` is a key type in `SessionKeys`, so its rows may belong to a registration.
fn im_online_in_session_keys() -> bool {
	SessionKeys::key_ids().contains(&IM_ONLINE)
}

/// Removes the `imon` rows of [`list::IM_ONLINE_KEYS`] from `KeyOwner`, unless `imon` is a key type
/// in `SessionKeys`.
///
/// Bounded by the list: at most 157 rows are read and removed. Running it again removes nothing.
pub struct RemoveImOnlineKeyOwners;

impl OnRuntimeUpgrade for RemoveImOnlineKeyOwners {
	fn on_runtime_upgrade() -> Weight {
		if im_online_in_session_keys() {
			log::error!(
				target: LOG_TARGET,
				"Keeping the `imon` key owner rows, `imon` is a key type in `SessionKeys`"
			);
			return Weight::zero();
		}
		let mut removed = 0;
		for key in &list::IM_ONLINE_KEYS {
			if KeyOwner::<Runtime>::contains_key((IM_ONLINE, &key[..])) {
				KeyOwner::<Runtime>::remove((IM_ONLINE, &key[..]));
				removed += 1;
			}
		}
		log::info!(
			target: LOG_TARGET,
			"Removed {removed} of {} listed `imon` key owner rows",
			list::IM_ONLINE_KEY_COUNT
		);
		<Runtime as frame_system::Config>::DbWeight::get()
			.reads_writes(list::IM_ONLINE_KEY_COUNT as u64, removed)
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<Vec<u8>, TryRuntimeError> {
		ensure!(!im_online_in_session_keys(), "`imon` is a key type in `SessionKeys`");
		let im_online = im_online_rows();
		ensure!(
			im_online
				.iter()
				.all(|key| list::IM_ONLINE_KEYS.iter().any(|k| k[..] == key[..])),
			"An `imon` key owner row is not listed"
		);
		log::info!(target: LOG_TARGET, "{} `imon` key owner rows to remove", im_online.len());
		Ok((
			KeyOwner::<Runtime>::iter_keys().count() as u32,
			im_online.len() as u32,
			session_keys(),
		)
			.encode())
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: Vec<u8>) -> Result<(), TryRuntimeError> {
		let (count, im_online, keys) = <(u32, u32, [u8; 32])>::decode(&mut &state[..])
			.map_err(|_| "Failed to decode pre-upgrade state")?;
		ensure!(im_online_rows().is_empty(), "An `imon` key owner row is still there");
		ensure!(
			KeyOwner::<Runtime>::iter_keys().count() as u32 == count - im_online,
			"Key owner rows of other key types were added or removed"
		);
		ensure!(session_keys() == keys, "Registered or queued session keys changed");
		Ok(())
	}
}

/// The keys of all `imon` rows in `KeyOwner`.
#[cfg(feature = "try-runtime")]
fn im_online_rows() -> Vec<Vec<u8>> {
	KeyOwner::<Runtime>::iter_keys()
		.filter_map(|(id, key): (KeyTypeId, Vec<u8>)| (id == IM_ONLINE).then_some(key))
		.collect()
}

/// A digest of `NextKeys`, `QueuedKeys` and the `KeyOwner` rows of the key types in `SessionKeys`.
#[cfg(feature = "try-runtime")]
fn session_keys() -> [u8; 32] {
	let next: Vec<_> = NextKeys::<Runtime>::iter().collect();
	let queued = QueuedKeys::<Runtime>::get();
	let owners: Vec<_> =
		KeyOwner::<Runtime>::iter().filter(|((id, _), _)| *id != IM_ONLINE).collect();
	sp_io::hashing::blake2_256(&(next, queued, owners).encode())
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::AccountId;
	use sp_core::crypto::KeyTypeId;

	const GRANDPA: KeyTypeId = KeyTypeId(*b"gran");

	fn owner_of(id: KeyTypeId, key: &[u8]) -> Option<AccountId> {
		KeyOwner::<Runtime>::get((id, key))
	}

	/// Every listed `imon` row, and a `gran` row with the key of the first listed row, which must
	/// be kept.
	fn im_online_state() -> sp_io::TestExternalities {
		let mut ext = sp_io::TestExternalities::default();
		ext.execute_with(|| {
			for (i, key) in list::IM_ONLINE_KEYS.iter().enumerate() {
				KeyOwner::<Runtime>::insert(
					(IM_ONLINE, key.to_vec()),
					AccountId::from([i as u8; 32]),
				);
			}
			KeyOwner::<Runtime>::insert(
				(GRANDPA, list::IM_ONLINE_KEYS[0].to_vec()),
				AccountId::from([0xaa; 32]),
			);
		});
		ext
	}

	#[test]
	fn imon_is_not_a_session_key_type() {
		assert!(!im_online_in_session_keys());
	}

	#[test]
	fn list_matches_the_report() {
		assert_eq!(list::IM_ONLINE_KEY_COUNT, 157);
		assert!(list::IM_ONLINE_KEYS.windows(2).all(|pair| pair[0] < pair[1]));
	}

	#[test]
	fn removes_listed_imon_rows_only() {
		im_online_state().execute_with(|| {
			let unlisted = [0xff; 32];
			assert!(!list::IM_ONLINE_KEYS.contains(&unlisted));
			KeyOwner::<Runtime>::insert((IM_ONLINE, unlisted.to_vec()), AccountId::from([1; 32]));

			let weight = RemoveImOnlineKeyOwners::on_runtime_upgrade();

			for key in &list::IM_ONLINE_KEYS {
				assert_eq!(owner_of(IM_ONLINE, key), None);
			}
			assert_eq!(owner_of(IM_ONLINE, &unlisted), Some(AccountId::from([1; 32])));
			assert_eq!(
				owner_of(GRANDPA, &list::IM_ONLINE_KEYS[0]),
				Some(AccountId::from([0xaa; 32]))
			);
			assert_eq!(KeyOwner::<Runtime>::iter_keys().count(), 2);
			assert_eq!(
				weight,
				<Runtime as frame_system::Config>::DbWeight::get().reads_writes(157, 157)
			);
		});
	}

	#[test]
	fn second_run_removes_nothing() {
		im_online_state().execute_with(|| {
			RemoveImOnlineKeyOwners::on_runtime_upgrade();
			let rows = KeyOwner::<Runtime>::iter().collect::<Vec<_>>();

			let weight = RemoveImOnlineKeyOwners::on_runtime_upgrade();

			assert_eq!(KeyOwner::<Runtime>::iter().collect::<Vec<_>>(), rows);
			assert_eq!(weight, <Runtime as frame_system::Config>::DbWeight::get().reads(157));
		});
	}

	#[cfg(feature = "try-runtime")]
	#[test]
	fn try_runtime_checks() {
		im_online_state().execute_with(|| {
			assert!(RemoveImOnlineKeyOwners::try_on_runtime_upgrade(true).is_ok());
		});
		// An `imon` row that is not listed fails the pre-upgrade check.
		im_online_state().execute_with(|| {
			KeyOwner::<Runtime>::insert((IM_ONLINE, [0xff; 32].to_vec()), AccountId::from([1; 32]));
			assert!(RemoveImOnlineKeyOwners::pre_upgrade().is_err());
		});
		// A row of another key type disappears during the upgrade.
		im_online_state().execute_with(|| {
			let state = RemoveImOnlineKeyOwners::pre_upgrade().unwrap();
			RemoveImOnlineKeyOwners::on_runtime_upgrade();
			KeyOwner::<Runtime>::remove((GRANDPA, &list::IM_ONLINE_KEYS[0][..]));
			assert!(RemoveImOnlineKeyOwners::post_upgrade(state).is_err());
		});
	}
}
