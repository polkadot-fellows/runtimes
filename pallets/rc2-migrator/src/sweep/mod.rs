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

//! The Sweep and Sweep Dust stages send the balances the accounts stage leaves to Asset Hub.
//!
//! The accounts stage leaves the pots in [`Config::SweptAccounts`] for Sweep. Sweep burns each
//! pot's balance on the Relay Chain and teleports the total to [`Config::SweepBeneficiary`] on
//! Asset Hub.
//!
//! Sweep attempts the whole list once. If a burn or the teleport send fails, the burns roll back,
//! the pallet emits [`Event::SweepFailed`], and the migration continues to Sweep Dust.
//!
//! Sweep Dust then goes through the accounts left, a block's worth at a time, and empties those
//! below the existential deposit, sending the balance to its owner on Asset Hub or to the sweep
//! beneficiary. See [`SweepMigrator::sweep_dust`].

#[cfg(test)]
mod tests;

use crate::{
	accounts::AccountsMigrator, Batching, Config, DrainedAnyDelegators, Event, Pallet, WeightInfo,
	WeightOf, WorkBudget, LOG_TARGET,
};
use alloc::vec::Vec;
use core::marker::PhantomData;
use frame_support::traits::{
	fungible::{Inspect, Mutate},
	tokens::{Fortitude, Precision, Preservation},
	Get,
};
use sp_runtime::{traits::Zero, AccountId32, DispatchError};

type NativeCurrency<T> = pallet_balances::Pallet<T>;

/// The dust one block swept.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct BlockDust {
	/// Balance to teleport to Asset Hub: one entry per owner, then the beneficiary's dust in one
	/// entry.
	pub to_ah: Vec<(AccountId32, u128)>,
	/// The last system account visited.
	pub last_key: Option<AccountId32>,
	/// All system accounts were visited and the temporary proxy records have been removed.
	pub finished: bool,
}

pub struct SweepMigrator<T>(PhantomData<T>);

impl<T: Config> SweepMigrator<T> {
	/// Burn every pot. Return the total burned for the caller to record and teleport, or the
	/// error of a pot that could not be burned.
	pub fn burn_pots() -> Result<u128, DispatchError> {
		T::SweptAccounts::get()
			.iter()
			.try_fold(0u128, |total, pot| Ok(total.saturating_add(Self::burn_pot(pot)?)))
	}

	/// Burn `pot`'s free balance and return the amount.
	///
	/// A pot must hold only free balance, see [`Config::SweptAccounts`]. If it holds anything
	/// else, the burn can fail and the caller rolls back the whole sweep.
	fn burn_pot(pot: &T::AccountId) -> Result<u128, DispatchError> {
		if !frame_system::Account::<T>::contains_key(pot) {
			return Ok(0);
		}
		let free = <NativeCurrency<T> as Inspect<T::AccountId>>::balance(pot);
		let burned = if free.is_zero() {
			0
		} else {
			<NativeCurrency<T> as Mutate<T::AccountId>>::burn_from(
				pot,
				free,
				Preservation::Expendable,
				Precision::Exact,
				Fortitude::Force,
			)
			.inspect_err(
				|e| log::error!(target: LOG_TARGET, "Pot {pot:?} could not be burned: {e:?}"),
			)?
		};

		Pallet::<T>::deposit_event(Event::PotSwept { who: pot.clone(), amount: burned });
		Ok(burned)
	}

	/// Burn everything `who` holds, drop the balances pallet's references to it, and return the
	/// amount.
	///
	/// Writes the account's storage directly: the balances pallet can refuse to release a hold,
	/// or destroy a balance below the existential deposit as dust, and this must not fail.
	fn burn_account(who: &T::AccountId) -> u128 {
		let before = frame_system::Account::<T>::get(who).data;
		let total = before.free.saturating_add(before.reserved);

		// so the reference counts below follow the balances pallet's current rules. Upgrading an
		// account in the old format can raise its free balance to the existential deposit, or
		// remove a record nothing references, which is why `total` is read before.
		NativeCurrency::<T>::ensure_upgraded(who);
		let account = frame_system::Account::<T>::get(who);
		let balance = account.data;
		// the balances pallet's references: a provider while free is at least the existential
		// deposit, a consumer while anything is reserved or frozen
		let balances_provides =
			balance.free >= <NativeCurrency<T> as Inspect<T::AccountId>>::minimum_balance();
		let balances_consumes = !balance.reserved.is_zero() || !balance.frozen.is_zero();

		// empty the account and its balance records, and burn what it held
		frame_system::Account::<T>::mutate_exists(who, |account| {
			if let Some(account) = account {
				account.data.free = Zero::zero();
				account.data.reserved = Zero::zero();
				account.data.frozen = Zero::zero();
			}
		});
		pallet_balances::Holds::<T>::remove(who);
		pallet_balances::Reserves::<T>::remove(who);
		pallet_balances::Locks::<T>::remove(who);
		pallet_balances::Freezes::<T>::remove(who);
		pallet_balances::TotalIssuance::<T>::mutate(|issuance| {
			*issuance = issuance.saturating_sub(total)
		});

		// drop the balances pallet's references; dropping the last provider removes the account
		if balances_consumes && account.consumers > 0 {
			frame_system::Pallet::<T>::dec_consumers(who);
		}
		if balances_provides {
			// fails only if another pallet still references the account, which then stays
			let _ = frame_system::Pallet::<T>::dec_providers(who);
		}

		total
	}

	/// Sweep the dust of the accounts after `last_key`, until `budget` is spent or the block has
	/// as many balances as [`items_per_block`] lets it send.
	///
	/// An account below the existential deposit, other than the `manager`, is emptied. Its balance
	/// goes to its owner on Asset Hub if it is at least Asset Hub's existential deposit, and to
	/// the [`SweepBeneficiary`] otherwise. A pot's always goes to the sweep beneficiary, like the
	/// rest of the pots, and so does a pure proxy's, since nobody controls a pure proxy on Asset
	/// Hub. The account is then removed, unless it is a pot or something else still needs it.
	///
	/// Pots are the accounts in [`Config::SweptAccounts`], not every `modl…` address: anyone can
	/// create an address with that prefix.
	///
	/// [`items_per_block`]: crate::BlockLimits::items_per_block
	/// [`SweepBeneficiary`]: Config::SweepBeneficiary
	pub fn sweep_dust(
		last_key: Option<AccountId32>,
		manager: Option<&AccountId32>,
		budget: &mut WorkBudget,
	) -> BlockDust {
		let rc_ed = <NativeCurrency<T> as Inspect<T::AccountId>>::minimum_balance();
		let ah_ed = T::AhExistentialDeposit::get();
		let pots = T::SweptAccounts::get();
		let beneficiary = T::SweepBeneficiary::get();

		let mut iter = last_key
			.as_ref()
			.map(frame_system::Account::<T>::iter_from_key)
			.unwrap_or_else(frame_system::Account::<T>::iter);

		let mut out = BlockDust { last_key, ..Default::default() };
		let mut to_beneficiary = 0u128;
		let batching = Batching::of::<T>();
		let unit = WeightOf::<T>::sweep_dust_account();
		loop {
			// The beneficiary's dust takes one entry more, added at the end of the block. An
			// account adds at most one entry, which may start a message.
			let entries = out.to_ah.len() + usize::from(!to_beneficiary.is_zero());
			let account = unit.saturating_add(batching.next_item(entries));
			if batching.is_full(entries) || !budget.fits(account) {
				break;
			}
			let Some((who, info)) = iter.next() else {
				// Use the rest of this block to clear proxy records, including those for
				// accounts already reaped. Keep the account cursor until cleanup finishes.
				let unit = WeightOf::<T>::clear_drained_delegator();
				let mut records = DrainedAnyDelegators::<T>::iter_keys().drain();
				while budget.fits(unit) {
					if records.next().is_none() {
						out.finished = true;
						break;
					}
					budget.spend(unit);
				}
				break;
			};
			budget.spend(unit);
			// Always skip the account if it's the manager; it's not handled in this step.
			if manager == Some(&who) {
				out.last_key = Some(who);
				continue;
			}
			// An account at or above the existential deposit can still be here, if the accounts
			// stage failed to withdraw it or fees refilled it. It is not dust.
			if info.data.total() < rc_ed {
				let amount = Self::burn_account(&who);
				let pot = pots.contains(&who);
				if !amount.is_zero() {
					let pure = info.nonce.is_zero() &&
						DrainedAnyDelegators::<T>::contains_key(&who) ||
						AccountsMigrator::<T>::is_pure_proxy(&who, &info);
					let owned = !pot && !pure;
					let to = if owned && amount >= ah_ed {
						AccountsMigrator::<T>::ah_destination(&who)
					} else {
						beneficiary.clone()
					};
					// the beneficiary's dust is sent in one deposit at the end of the block
					if to == beneficiary {
						if to_beneficiary.is_zero() {
							budget.spend(batching.next_item(entries));
						}
						to_beneficiary = to_beneficiary.saturating_add(amount);
					} else {
						budget.spend(batching.next_item(entries));
						out.to_ah.push((to.clone(), amount));
					}
					Pallet::<T>::deposit_event(Event::DustSwept { who: who.clone(), amount, to });
				}
				if !pot {
					Self::remove_if_unreferenced(&who);
				}
			}
			out.last_key = Some(who);
		}
		if !to_beneficiary.is_zero() {
			out.to_ah.push((beneficiary, to_beneficiary));
		}
		out
	}

	/// Remove `who` if at most one provider reference keeps it. An account with more, or with a
	/// consumer or sufficient reference, stays.
	fn remove_if_unreferenced(who: &T::AccountId) {
		let account = frame_system::Account::<T>::get(who);
		match (account.providers, account.consumers, account.sufficients) {
			(1, 0, 0) => {
				// cannot fail with these references
				let _ = frame_system::Pallet::<T>::dec_providers(who);
			},
			// `dec_providers` would remove it too, but log an underflow
			(0, 0, 0) => frame_system::Account::<T>::remove(who),
			_ => {},
		}
	}
}
