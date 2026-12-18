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
	// One-time purge of non-collator session keys. Run after `AppendAuthorityDiscoveryKeys` and
	// before any migration that removes collators that should keep their keys.
	system_parachains_common::session_keys::PurgeStaleSessionKeys<
		Runtime,
		PurgeStaleSessionKeysVersion,
		system_parachains_common::session_keys::ReceivedValidatorSet<Runtime>,
		frame_support::traits::ConstU32<{ system_parachains_common::session_keys::MAX_ENTRIES }>,
	>,
);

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
