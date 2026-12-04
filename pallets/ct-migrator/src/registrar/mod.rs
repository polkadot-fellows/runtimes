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

//! Registrar stage, receiving side: each para's Relay Chain deposit is released from the
//! `RegistrarDeposit` hold and the para handed to the registrar, which takes this chain's deposits.
//! A refused para is rolled back and parked in `FailedParas`; the rest of the batch continues.

#[cfg(test)]
mod tests;

use crate::{BalanceOf, Config, Event, FailedParas, HoldReason, Pallet, LOG_TARGET};
use alloc::vec::Vec;
use frame_support::traits::{
	fungible::{InspectHold, MutateHold},
	tokens::Precision,
};
use migrator_types::PortablePara;
use registrar_primitives::{MigratedPara, MigratedParaState, ReceiveMigratedParas};
use sp_runtime::{traits::Zero, DispatchResult};

pub type PortableParaOf<T> = PortablePara<<T as frame_system::Config>::AccountId, BalanceOf<T>>;

impl<T: Config> Pallet<T> {
	/// Hand a batch of paras to the registrar, each in a transaction of its own.
	pub fn do_receive_paras(paras: Vec<PortableParaOf<T>>) {
		let (count_good, count_bad) = Self::receive_batch(
			paras,
			Self::do_receive_para,
			|()| (),
			|para, e| {
				log::error!(target: LOG_TARGET, "Para {} not received: {e:?}", para.para_id);
				FailedParas::<T>::insert(para.para_id, para);
			},
		);
		Self::deposit_event(Event::ParasReceived { count_good, count_bad });
	}

	/// Free the para's Relay Chain deposit first, so the registrar can take its own from it.
	fn do_receive_para(para: &PortableParaOf<T>) -> DispatchResult {
		let reason: T::RuntimeHoldReason = HoldReason::RegistrarDeposit.into();
		let amount = para.deposit.min(T::Currency::balance_on_hold(&reason, &para.manager));
		if !amount.is_zero() {
			T::Currency::release(&reason, &para.manager, amount, Precision::Exact)?;
		}

		let state = match para.head_len {
			None => MigratedParaState::Reserved,
			Some(head_len) => MigratedParaState::Registered { head_len },
		};
		T::Registrar::receive_para(MigratedPara {
			para_id: para.para_id,
			manager: para.manager.clone(),
			state,
			locked: para.locked,
		})
	}
}
