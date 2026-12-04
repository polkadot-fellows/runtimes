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

//! Registrar stage: `paras_registrar` records are taken out and sent to the Coretime chain. Their
//! deposits already left with the accounts stage, as `RegistrarDeposit` holds of the managers.

#[cfg(test)]
mod tests;

use crate::{Config, Event, Limits, Pallet};
use alloc::vec::Vec;
use core::marker::PhantomData;
use frame_support::{defensive, storage_alias, Twox64Concat};
use migrator_types::{translate_destination, PortablePara};
use polkadot_parachain_primitives::primitives::Id as ParaId;
use polkadot_runtime_common::paras_registrar;
use runtime_parachains::paras::{self, ParaGenesisArgs};
use sp_runtime::AccountId32;

/// Takes note of a migrated para that is registered but has not produced a head yet, so the
/// Coretime chain locks it on its first head.
pub trait NoteAwaitingFirstHead {
	fn note(para_id: u32);
}

impl NoteAwaitingFirstHead for () {
	fn note(_: u32) {}
}

#[storage_alias(pallet_name)]
type PendingSwap<T: paras_registrar::Config> =
	StorageMap<paras_registrar::Pallet<T>, Twox64Concat, ParaId, ParaId>;

#[storage_alias(pallet_name)]
pub(crate) type UpcomingParasGenesis<T: paras::Config> =
	StorageMap<paras::Pallet<T>, Twox64Concat, ParaId, ParaGenesisArgs>;

pub type PortableParaOf = PortablePara<AccountId32, u128>;

pub struct RegistrarMigrator<T>(PhantomData<T>);

impl<T: Config> RegistrarMigrator<T> {
	/// Drop the pending swaps, which the new registrar has no notion of. Returns how many.
	pub fn drop_pending_swaps() -> u32 {
		let mut count = 0;
		for (para_id, other) in PendingSwap::<T>::drain() {
			Pallet::<T>::deposit_event(Event::PendingSwapDropped { para_id, other });
			count += 1;
		}
		count
	}

	/// Take paras out of `paras_registrar`, continuing after `last_key`, up to the block's
	/// [`Limits`]. Returns them with the key to continue from, `None` once all are taken.
	pub fn migrate_many(last_key: Option<ParaId>) -> (Vec<PortableParaOf>, Option<ParaId>) {
		let iter = match last_key {
			Some(last_key) => paras_registrar::Paras::<T>::iter_from_key(last_key),
			None => paras_registrar::Paras::<T>::iter(),
		};
		let limit = Limits::<T>::get().items_per_block() as usize;
		let taken: Vec<_> = iter.take(limit).collect();
		let last_key = if taken.len() < limit { None } else { taken.last().map(|(id, _)| *id) };

		let paras = taken
			.into_iter()
			.map(|(para_id, info)| {
				paras_registrar::Paras::<T>::remove(para_id);
				Self::portable(para_id, info)
			})
			.collect();
		(paras, last_key)
	}

	fn portable(
		para_id: ParaId,
		info: paras_registrar::ParaInfo<AccountId32, u128>,
	) -> PortableParaOf {
		let head_len = Self::head_len(para_id);
		if head_len.is_some() && info.locked.is_none() {
			T::NoteAwaitingFirstHead::note(para_id.into());
		}
		PortablePara {
			para_id: para_id.into(),
			manager: translate_destination(&info.manager),
			head_len,
			locked: info.locked,
			deposit: info.deposit,
		}
	}

	/// Length of the para's head, or `None` if nothing is registered under the id: only reserved,
	/// rejected while onboarding, or offboarding.
	fn head_len(para_id: ParaId) -> Option<u32> {
		let lifecycle = paras::Pallet::<T>::lifecycle(para_id)?;
		if lifecycle.is_offboarding() {
			return None;
		}
		let head = if lifecycle.is_onboarding() {
			UpcomingParasGenesis::<T>::get(para_id).map(|genesis| genesis.genesis_head)
		} else {
			paras::Heads::<T>::get(para_id)
		};
		let len = head.map(|head| head.0.len() as u32).unwrap_or_else(|| {
			defensive!("a registered para has a head", para_id);
			0
		});
		Some(len)
	}
}
