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
// along with Polkadot. If not, see <http://www.gnu.org/licenses/>.

//! Migrations shared between system-parachains runtimes.

use core::marker::PhantomData;
use frame_support::{
	traits::{
		fungible::{Balanced, Credit},
		tokens::{Fortitude, Precision, Preservation},
		Get, OnRuntimeUpgrade, OnUnbalanced,
	},
	weights::Weight,
};
use sp_runtime::traits::Zero;

const LOG_TARGET: &str = "runtime::drain-account";

/// Moves the reducible balance of `Source` to `Destination`, keeping the ED so the account is not
/// reaped.
///
/// Used to sweep accounts that no longer receive funds, such as the legacy treasury accounts that
/// collected XCM delivery fees before they went to the DAP. Idempotent: a no-op once `Source` is
/// at the ED.
pub struct DrainAccount<Runtime, Currency, Source, Destination>(
	PhantomData<(Runtime, Currency, Source, Destination)>,
);

impl<Runtime, Currency, Source, Destination> DrainAccount<Runtime, Currency, Source, Destination>
where
	Runtime: frame_system::Config,
	Currency: Balanced<Runtime::AccountId>,
	Source: Get<Runtime::AccountId>,
{
	fn drainable() -> Currency::Balance {
		Currency::reducible_balance(&Source::get(), Preservation::Preserve, Fortitude::Polite)
	}
}

impl<Runtime, Currency, Source, Destination> OnRuntimeUpgrade
	for DrainAccount<Runtime, Currency, Source, Destination>
where
	Runtime: frame_system::Config,
	Currency: Balanced<Runtime::AccountId>,
	Source: Get<Runtime::AccountId>,
	Destination: OnUnbalanced<Credit<Runtime::AccountId, Currency>>,
{
	fn on_runtime_upgrade() -> Weight {
		let amount = Self::drainable();
		if amount.is_zero() {
			return Runtime::DbWeight::get().reads(1);
		}

		match Currency::withdraw(
			&Source::get(),
			amount,
			Precision::Exact,
			Preservation::Preserve,
			Fortitude::Polite,
		) {
			Ok(credit) => {
				Destination::on_unbalanced(credit);
				log::info!(target: LOG_TARGET, "drained {amount:?}");
			},
			Err(_) => {
				frame_support::defensive!("failed to withdraw from the drained account");
			},
		}

		// The source and destination accounts, in `System` and `Balances`.
		Runtime::DbWeight::get().reads_writes(4, 4)
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<alloc::vec::Vec<u8>, sp_runtime::TryRuntimeError> {
		use codec::Encode;
		Ok(Currency::total_issuance().encode())
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: alloc::vec::Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
		use codec::Decode;
		let issuance_before = Currency::Balance::decode(&mut &state[..])
			.map_err(|_| "failed to decode pre-upgrade state")?;
		frame_support::ensure!(Self::drainable().is_zero(), "the account was not drained");
		frame_support::ensure!(
			Currency::total_issuance() == issuance_before,
			"the drained balance was burned"
		);
		Ok(())
	}
}
