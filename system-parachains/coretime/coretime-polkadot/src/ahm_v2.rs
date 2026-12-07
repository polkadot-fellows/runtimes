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

use crate::{
	xcm_config::XcmRouter, AccountId, Balances, ProxyType, Runtime, RuntimeEvent,
	RuntimeHoldReason, RELAY_CHAIN_SLOT_DURATION_MILLIS,
};
use frame_support::traits::ConstU32;
use frame_system::EnsureRoot;
use migrator_types::PortableProxyType;
use system_parachains_constants::MILLISECS_PER_BLOCK;

/// How many relay chain blocks this chain's block takes.
const RC_BLOCK_TIME_RATIO: u32 =
	(MILLISECS_PER_BLOCK / RELAY_CHAIN_SLOT_DURATION_MILLIS as u64) as u32;

/// What each migrated proxy permission is on this chain.
impl From<PortableProxyType> for ProxyType {
	fn from(t: PortableProxyType) -> Self {
		match t {
			PortableProxyType::Any => ProxyType::Any,
			PortableProxyType::NonTransfer => ProxyType::NonTransfer,
			PortableProxyType::CancelProxy => ProxyType::CancelProxy,
			PortableProxyType::ParaRegistration => ProxyType::ParaRegistration,
		}
	}
}

impl pallet_ct_migrator::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type SendXcm = XcmRouter;
	type AdminOrigin = EnsureRoot<AccountId>;
	type Currency = Balances;
	type RuntimeHoldReason = RuntimeHoldReason;
	type RcBlockTimeRatio = ConstU32<RC_BLOCK_TIME_RATIO>;
	type PreMigrationCalls = lockdown::CallsEnabledBeforeMigration;
	type IntraMigrationCalls = lockdown::CallsEnabledDuringMigration;
	type PostMigrationCalls = frame_support::traits::Everything;
	// TODO(ahm-v2): `HrmpPara` once it is in the runtime.
	type HrmpDeposits = ();
}

#[cfg(test)]
mod tests {
	use crate::{AccountId, ProxyType, Runtime, RuntimeCall};
	use codec::Encode;
	use frame_support::traits::InstanceFilter;
	use migrator_types::{ChannelId, PortableHrmpChannelRecord, PortableProxyType};
	use pallet_ct_migrator::{accounts::PortableAccountOf, proxy::PortableProxyOf};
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
		let proxies = vec![PortableProxyOf::<Runtime> {
			delegator: AccountId::new([1; 32]),
			delegates: Default::default(),
		}];
		assert_eq!(
			CtRuntimeCall::CtMigrator(CtMigratorCall::ReceiveProxies { proxies: proxies.clone() })
				.encode(),
			RuntimeCall::CtMigrator(pallet_ct_migrator::Call::<Runtime>::receive_proxies {
				proxies
			})
			.encode(),
		);
		// TODO(gui): merge of main (proxies) into the HRMP branch. Each side of the conflict
		// stopped partway through a function here: check both assertions sit in this test and
		// the two tests main added below are whole.
		let deposits = vec![PortableHrmpChannelRecord {
			channel: ChannelId { sender: 2000, recipient: 2001 },
			sender_deposit: 10,
			recipient_deposit: 0,
		}];
		assert_eq!(
			CtRuntimeCall::CtMigrator(CtMigratorCall::ReceiveHrmpDeposits {
				deposits: deposits.clone()
			})
			.encode(),
			RuntimeCall::CtMigrator(pallet_ct_migrator::Call::<Runtime>::receive_hrmp_deposits {
				deposits
			})
			.encode(),
		);
	}

	/// A migrated permission lands on its own kind: nothing but `Any` may become `Any`.
	#[test]
	fn migrated_permissions_land_on_their_own_kind() {
		let mapped = [
			(PortableProxyType::Any, ProxyType::Any),
			(PortableProxyType::NonTransfer, ProxyType::NonTransfer),
			(PortableProxyType::CancelProxy, ProxyType::CancelProxy),
			(PortableProxyType::ParaRegistration, ProxyType::ParaRegistration),
		];
		for (portable, expected) in mapped {
			assert_eq!(ProxyType::from(portable), expected);
		}
	}

	/// `NonTransfer` can add and remove a `ParaRegistration` definition, as on the Relay Chain.
	#[test]
	fn non_transfer_is_a_superset_of_para_registration() {
		assert!(ProxyType::NonTransfer.is_superset(&ProxyType::ParaRegistration));
		assert!(!ProxyType::ParaRegistration.is_superset(&ProxyType::NonTransfer));
	}
}
