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

#![doc = include_str!("proxy.md")]

#[cfg(test)]
mod tests;

use crate::{
	accounts::{AccountsMigrator, ProxyDefinitionOf},
	Batching, Config, DrainedAnyDelegators, WeightInfo, WeightOf, WorkBudget,
};
use alloc::vec::Vec;
use core::marker::PhantomData;
use frame_support::{traits::DefensiveTruncateFrom, BoundedVec};
use migrator_types::{
	translate_destination, PortableProxy, PortableProxyDelegate, PortableProxyType,
};
use sp_runtime::{
	traits::{Saturating, UniqueSaturatedInto},
	AccountId32,
};

/// What one block of the stage removed.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct BlockProxies {
	/// Sets to recreate on the Coretime chain.
	pub proxies: Vec<PortableProxy<AccountId32>>,
	/// Proxy entries removed.
	pub proxies_removed: u32,
	/// Announcement entries removed.
	pub announcements_removed: u32,
	/// Whether both maps were found empty.
	pub finished: bool,
}

pub struct ProxyMigrator<T>(PhantomData<T>);

impl<T: Config> ProxyMigrator<T> {
	/// Remove entries, the proxy map from the front and, once that is empty, the announcements,
	/// and return what travels. It goes on until `budget` is spent or the block has as many
	/// sets as its [`Limits`] let it send.
	///
	/// An entry goes whether or not anything of it travels: the relay chain's proxy calls are
	/// closed for good, and its deposit left with the accounts stage.
	pub fn migrate_many(budget: &mut WorkBudget) -> BlockProxies {
		let batching = Batching::of::<T>();
		let mut out = BlockProxies::default();

		let unit = WeightOf::<T>::migrate_proxy();
		let mut proxies = pallet_proxy::Proxies::<T>::drain();
		loop {
			// An entry adds at most one set, which may start a message.
			let sets = out.proxies.len();
			let entry = unit.saturating_add(batching.next_item(sets));
			if batching.is_full(sets) || !budget.fits(entry) {
				return out;
			}
			let Some((who, (defs, _deposit))) = proxies.next() else { break };
			budget.spend(unit);
			if let Some(proxy) = Self::migrate_single(&who, &defs) {
				// Remember the relay account before its proxy definitions disappear.
				if proxy.delegates.iter().any(|d| d.proxy_type == PortableProxyType::Any) {
					DrainedAnyDelegators::<T>::insert(&who, ());
				}
				budget.spend(batching.next_item(sets));
				out.proxies.push(proxy);
			}
			out.proxies_removed.saturating_inc();
		}

		let unit = WeightOf::<T>::remove_announcement();
		let mut announcements = pallet_proxy::Announcements::<T>::iter_keys().drain();
		while budget.fits(unit) {
			if announcements.next().is_none() {
				out.finished = true;
				break;
			}
			budget.spend(unit);
			out.announcements_removed.saturating_inc();
		}
		out
	}

	/// The definitions of `who` that have a meaning on the Coretime chain, as the wire carries
	/// them. `None` when there are none.
	pub fn migrate_single(
		who: &T::AccountId,
		defs: &[ProxyDefinitionOf<T>],
	) -> Option<PortableProxy<AccountId32>> {
		// TODO(ahm-v2): an account a para derives from its sovereign (`Utility::as_derivative`, or
		// a location under it) keeps its RC address, which the para does not control on the
		// Coretime chain. None at the time of commit. Check again before release.
		let delegates: Vec<_> = defs
			.iter()
			.filter_map(|def| {
				AccountsMigrator::<T>::portable(&def.proxy_type).map(|proxy_type| {
					PortableProxyDelegate {
						delegate: translate_destination(&def.delegate),
						proxy_type,
						delay: def.delay.unique_saturated_into(),
					}
				})
			})
			.collect();
		if delegates.is_empty() {
			return None;
		}
		Some(PortableProxy {
			delegator: translate_destination(who),
			// a relay set fits the wire, which the integrity test asserts
			delegates: BoundedVec::defensive_truncate_from(delegates),
		})
	}
}
