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

//! The runtime migrations per release.

use crate::ad_migration;

/// Unreleased migrations. Add new ones here:
pub type Unreleased = (
	pallet_society::migrations::ReconcilePayoutsAccount<crate::Runtime>,
	// EPMB signed: store the base deposit per submission, fixed at registration
	// (polkadot-sdk#13722).
	pallet_election_provider_multi_block::signed::migrations::v1::MigrateV0ToV1<crate::Runtime>,
	// polkadot-sdk#12876: `LastProcessedHrmpMessage` gains the HRMP sender.
	cumulus_pallet_parachain_system::migration::MigrateV3ToV4<crate::Runtime>,
	// polkadot-sdk#13333: `ChildBountyCount` left the pallet; its raw value is still on chain.
	RemoveChildBountyCount,
	// polkadot-sdk#12489: Appends a placeholder authority-discovery key to every collator's
	// session keys.
	ad_migration::AppendAuthorityDiscoveryKeys<
		crate::Runtime,
		crate::AdMigrationVersion,
		ad_migration::KeysTranslator,
	>,
	// Free the deciding slots the Asset Hub Migration left taken and drop cancelled referenda
	// from track queues. Idempotent. See <https://github.com/polkadot-fellows/runtimes/issues/1323>.
	// TODO: Remove once it has enacted on both Asset Hubs, see
	// <https://github.com/polkadot-fellows/runtimes/issues/1379>.
	system_parachains_common::referenda_tracks::RepairReferendaTracks<crate::Runtime>,
);

frame_support::parameter_types! {
	pub const ChildBountiesPalletName: &'static str = "ChildBounties";
	pub const ChildBountyCountStorageName: &'static str = "ChildBountyCount";
}

/// Removes the raw `ChildBounties::ChildBountyCount` value, which the pallet no longer declares.
pub type RemoveChildBountyCount = frame_support::migrations::RemoveStorage<
	ChildBountiesPalletName,
	ChildBountyCountStorageName,
	<crate::Runtime as frame_system::Config>::DbWeight,
>;

/// All single block migrations that will run on the next runtime upgrade.
pub type SingleBlockMigrations = Unreleased;

/// MBM migrations to apply on runtime upgrade.
pub type MbmMigrations = (
	// polkadot-sdk#14063: Rewrites deletion queue entries of `pallet_revive` that have the old
	// layout, and sets the storage version to 4.
	pallet_revive::migrations::v4::Migration<crate::Runtime>,
	// polkadot-sdk#14063: Keys the account maps of `pallet_revive` with `Blake2_128Concat`.
	pallet_revive::migrations::v5::Migration<crate::Runtime>,
	// polkadot-sdk#14151: Contract accounts are kept alive by references that the pallet holds.
	pallet_revive::migrations::v6::Migration<crate::Runtime>,
);
