// Copyright (C) Parity Technologies (UK) Ltd.
// SPDX-License-Identifier: Apache-2.0

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// 	http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

#![allow(deprecated, missing_docs)]

use super::*;

/// Unreleased migrations. Add new ones here:
pub type Unreleased = (
	// polkadot-sdk#12876: `LastProcessedHrmpMessage` gains the HRMP sender.
	cumulus_pallet_parachain_system::migration::MigrateV3ToV4<crate::Runtime>,
	// polkadot-sdk#12489: Appends a placeholder authority-discovery key to every collator's
	// session keys.
	ad_migration::AppendAuthorityDiscoveryKeys<
		Runtime,
		AdMigrationVersion,
		ad_migration::KeysTranslator,
	>,
	// One-time purge of the session keys of accounts that are not collators, so validators
	// with old keys are not drawn as collators. Runs only when upgrading to 2.8.0.
	system_parachains_common::session_keys::PurgeSessionKeys<
		Runtime,
		ValidatorCollationMigrationVersion,
		StaleSessionKeys,
	>,
	// Sets the initial cap of validator collators.
	system_parachains_common::validator_collators::SetMaxCollators<
		Runtime,
		ConstU32<{ system_parachains_common::validator_collators::INITIAL_MAX_COLLATORS }>,
		ValidatorCollationMigrationVersion,
	>,
);

frame_support::parameter_types! {
	/// Accounts with session keys that are not collators, read at block 3158510 (18 Dec 2026).
	pub const StaleSessionKeys: &'static [[u8; 32]] = &[
		hex_literal::hex!("201c57f0d8a13b88d3a576b65e24f036e852eb46d7c0830dc22bb7d1311ea332"),
	];
}

/// Migrations/checks that do not need to be versioned and can run on every update.
pub type Permanent = (
	// Idempotent: initializes `RetentionPeriod` when zero, a no-op once set.
	pallet_bulletin_transaction_storage::migrations::SetRetentionPeriodIfZero<
		Runtime,
		pallet_bulletin_transaction_storage::DefaultRetentionPeriod,
	>,
);

/// All single block migrations that will run on the next runtime upgrade.
pub type SingleBlockMigrations = (Unreleased, Permanent);

/// MBM migrations to apply on runtime upgrade.
pub type MbmMigrations = ();
