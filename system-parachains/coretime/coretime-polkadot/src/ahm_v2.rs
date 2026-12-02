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

//! AHM v2 migration wiring: the Coretime-chain side of receiving account, proxy, registrar and
//! HRMP state from the relay chain.
//!
//! Compiled only with the `ahm-v2` feature, which released runtimes do not enable. The
//! integration tests turn it on to drive the real runtime.

pub mod lockdown;

use crate::{xcm_config::XcmRouter, AccountId, Balances, Runtime, RuntimeEvent, RuntimeHoldReason};
use frame_system::EnsureRoot;

impl pallet_ct_migrator::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type SendXcm = XcmRouter;
	type AdminOrigin = EnsureRoot<AccountId>;
	type Currency = Balances;
	type RuntimeHoldReason = RuntimeHoldReason;
	type PreMigrationCalls = lockdown::CallsEnabledBeforeMigration;
	type IntraMigrationCalls = lockdown::CallsEnabledDuringMigration;
	type PostMigrationCalls = frame_support::traits::Everything;
	// TODO(ahm-v2): `RegistrarPara` once it is in the runtime. Until then every para is parked.
	type Registrar = ();
}

#[cfg(test)]
mod tests {
	use crate::{AccountId, Runtime, RuntimeCall};
	use codec::Encode;
	use pallet_ct_migrator::{accounts::PortableAccountOf, registrar::PortableParaOf};
	use pallet_rc2_migrator::{CtMigratorCall, CtRuntimeCall};

	/// Ensure the pallet + call index aligns.
	#[test]
	fn the_relay_chain_encodes_this_chains_calls_correctly() {
		assert_eq!(
			CtRuntimeCall::CtMigrator(CtMigratorCall::StartMigration).encode(),
			RuntimeCall::CtMigrator(pallet_ct_migrator::Call::<Runtime>::start_migration {})
				.encode(),
		);
		assert_eq!(
			CtRuntimeCall::CtMigrator(CtMigratorCall::EndLockdown).encode(),
			RuntimeCall::CtMigrator(pallet_ct_migrator::Call::<Runtime>::end_lockdown {}).encode(),
		);
		let accounts = vec![PortableAccountOf::<Runtime> {
			who: AccountId::new([1; 32]),
			free: 10,
			holds: Default::default(),
		}];
		// The relay chain's hand-written mirror of this call must encode to the same bytes as
		// the real call.
		assert_eq!(
			CtRuntimeCall::CtMigrator(CtMigratorCall::ReceiveAccounts {
				accounts: accounts.clone()
			})
			.encode(),
			RuntimeCall::CtMigrator(pallet_ct_migrator::Call::<Runtime>::receive_accounts {
				accounts
			})
			.encode(),
		);
		let paras = vec![PortableParaOf::<Runtime> {
			para_id: 2000,
			manager: AccountId::new([1; 32]),
			head_len: Some(32),
			locked: None,
			deposit: 10,
		}];
		assert_eq!(
			CtRuntimeCall::CtMigrator(CtMigratorCall::ReceiveParas { paras: paras.clone() })
				.encode(),
			RuntimeCall::CtMigrator(pallet_ct_migrator::Call::<Runtime>::receive_paras { paras })
				.encode(),
		);
		assert_eq!(
			CtRuntimeCall::CtMigrator(CtMigratorCall::ReceiveNextFreeParaId { para_id: 2001 })
				.encode(),
			RuntimeCall::CtMigrator(
				pallet_ct_migrator::Call::<Runtime>::receive_next_free_para_id { para_id: 2001 }
			)
			.encode(),
		);
	}
}
