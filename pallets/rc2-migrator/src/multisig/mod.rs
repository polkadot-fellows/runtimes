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

//! The manager multisig: [`Config::MultisigMembers`] vote by unsigned extrinsic, and a call with
//! [`Config::MultisigThreshold`] votes is dispatched as the multisig's account.
//!
//! Members need no funded account on this chain, which is being drained.

#[cfg(test)]
mod tests;

use crate::{
	Config, Event, ManagerMultisigRound, ManagerMultisigs, ManagerVotesInCurrentRound, Pallet,
};
use alloc::{vec, vec::Vec};
use codec::{Decode, DecodeWithMemTracking, Encode};
use core::marker::PhantomData;
use frame_support::{
	traits::Get, CloneNoBound, DebugNoBound, EqNoBound, PalletId, PartialEqNoBound,
};
use scale_info::TypeInfo;
use sp_runtime::{
	traits::{AccountIdConversion, Bounded, Dispatchable, IdentifyAccount, Verify},
	transaction_validity::{InvalidTransaction, TransactionValidity, ValidTransaction},
	MultiSignature, MultiSigner,
};

/// Why a vote was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
	UnsignedValidationFailed,
	RoundStale,
	MaxVotesPerRound,
	DuplicateVote,
}

/// One member's vote for `call`, signed offline and submitted by anyone.
#[derive(
	Encode,
	Decode,
	DecodeWithMemTracking,
	DebugNoBound,
	CloneNoBound,
	PartialEqNoBound,
	EqNoBound,
	TypeInfo,
)]
#[scale_info(skip_type_params(T))]
pub struct ManagerMultisigVote<T: Config> {
	pub who: MultiSigner,
	pub call: <T as frame_system::Config>::RuntimeCall,
	pub round: u32,
}

impl<T: Config> ManagerMultisigVote<T> {
	pub fn new(
		who: MultiSigner,
		call: <T as frame_system::Config>::RuntimeCall,
		round: u32,
	) -> Self {
		Self { who, call, round }
	}

	/// The bytes a member signs, in the wrapper wallet `signRaw` adds.
	pub fn encode_with_bytes_wrapper(&self) -> Vec<u8> {
		(b"<Bytes>", self, b"</Bytes>").encode()
	}
}

pub struct ManagerMultisig<T>(PhantomData<T>);

impl<T: Config> ManagerMultisig<T> {
	/// The account the multisig dispatches as.
	pub fn manager_multisig_id() -> T::AccountId {
		PalletId(*b"rc2migmt").into_account_truncating()
	}

	/// Seed the round counter once, so one network's votes are not valid on another.
	pub fn init_round() {
		if !ManagerMultisigRound::<T>::exists() {
			ManagerMultisigRound::<T>::put(T::MultisigStartRound::get());
		}
	}

	/// Record a vote. At the threshold the call is dispatched as the multisig and the round ends,
	/// so its votes cannot be replayed.
	pub fn vote(payload: &ManagerMultisigVote<T>, sig: &MultiSignature) -> Result<(), Error> {
		Self::validate_unsigned(payload, sig).map_err(|_| Error::UnsignedValidationFailed)?;
		let who = payload.who.clone().into_account();

		if ManagerMultisigRound::<T>::get() != payload.round {
			return Err(Error::RoundStale);
		}
		let num_votes = ManagerVotesInCurrentRound::<T>::get(&who);
		if num_votes >= T::MultisigMaxVotesPerRound::get() {
			return Err(Error::MaxVotesPerRound);
		}
		ManagerVotesInCurrentRound::<T>::insert(&who, num_votes.saturating_add(1));

		let mut votes_for_call = ManagerMultisigs::<T>::get(&payload.call);
		if votes_for_call.contains(&who) {
			return Err(Error::DuplicateVote);
		}
		votes_for_call.push(who);

		if votes_for_call.len() >= T::MultisigThreshold::get() as usize {
			let origin: <T as frame_system::Config>::RuntimeOrigin =
				frame_system::RawOrigin::Signed(Self::manager_multisig_id()).into();
			let res = payload.call.clone().dispatch(origin);
			let _ = ManagerMultisigs::<T>::clear(u32::MAX, None);
			let _ = ManagerVotesInCurrentRound::<T>::clear(u32::MAX, None);
			ManagerMultisigRound::<T>::mutate(|round| *round = round.saturating_add(1));

			Pallet::<T>::deposit_event(Event::ManagerMultisigDispatched {
				res: res.map(|_| ()).map_err(|e| e.error),
			});
		} else {
			Pallet::<T>::deposit_event(Event::ManagerMultisigVoted {
				votes: votes_for_call.len() as u32,
			});
			ManagerMultisigs::<T>::insert(payload.call.clone(), votes_for_call);
		}
		Ok(())
	}

	/// Whether a vote may enter the pool: a member's own signature, for the current round, with
	/// votes left.
	pub fn validate_unsigned(
		payload: &ManagerMultisigVote<T>,
		sig: &MultiSignature,
	) -> TransactionValidity {
		let account = payload.who.clone().into_account();

		if !T::MultisigMembers::get().contains(&account) {
			return InvalidTransaction::BadSigner.into();
		}
		if !sig.verify(&payload.encode_with_bytes_wrapper()[..], &account) {
			return InvalidTransaction::BadProof.into();
		}
		if ManagerMultisigRound::<T>::get() != payload.round {
			return InvalidTransaction::Stale.into();
		}
		if ManagerVotesInCurrentRound::<T>::get(&account) >= T::MultisigMaxVotesPerRound::get() {
			return InvalidTransaction::Stale.into();
		}

		ValidTransaction::with_tag_prefix("Ahm2Multisig")
			.priority(Bounded::max_value())
			.and_provides(vec![("ahm2_multi", account).encode()])
			.propagate(true)
			.longevity(30)
			.build()
	}
}
