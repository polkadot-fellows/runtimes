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
use crate::{ad_migration, AccountId, Runtime};
use alloc::{collections::BTreeSet, vec::Vec};
use frame_support::{traits::ConstU32, weights::Weight};

/// Unreleased migrations. Add new ones here:
pub type Unreleased = (
	// EPMB signed: store the base deposit per submission, fixed at registration
	// (polkadot-sdk#13722).
	pallet_election_provider_multi_block::signed::migrations::v1::MigrateV0ToV1<Runtime>,
	// polkadot-sdk#12876: `LastProcessedHrmpMessage` gains the HRMP sender.
	cumulus_pallet_parachain_system::migration::MigrateV3ToV4<crate::Runtime>,
	// polkadot-sdk#13333: `ChildBountyCount` left the pallet; its raw value is still on chain.
	RemoveChildBountyCount,
	// polkadot-sdk#12489: Appends a placeholder authority-discovery key to every collator's
	// session keys.
	ad_migration::AppendAuthorityDiscoveryKeys<
		Runtime,
		crate::AdMigrationVersion,
		ad_migration::KeysTranslator,
	>,
	// Purges, once, the session keys of accounts that aren't collators, so no validator is drawn
	// as a collator for keys left from an old candidacy. Must run after
	// `AppendAuthorityDiscoveryKeys` and before any migration that removes collators from
	// `CollatorSelection` that keep collating.
	system_parachains_common::session_keys::PurgeStaleSessionKeys<
		Runtime,
		crate::PurgeStaleSessionKeysVersion,
		StakingValidators,
		ConstU32<{ system_parachains_common::session_keys::MAX_ENTRIES }>,
	>,
);

/// The validators whose stale session keys are purged however many accounts have keys: every
/// intention in `Staking::Validators` and every validator exposed in the active era, so an elected
/// validator that chilled is covered too.
///
/// Bounded by `MaxValidatorsCount` and `MaxValidatorSet`, and each intention needs
/// `MinValidatorBond`, so it can't be grown cheaply.
pub struct StakingValidators;

impl system_parachains_common::session_keys::ValidatorAccounts<AccountId> for StakingValidators {
	fn validator_accounts() -> (BTreeSet<AccountId>, Weight) {
		let mut accounts: BTreeSet<_> =
			pallet_staking_async::Validators::<Runtime>::iter_keys().collect();
		// `ActiveEra`, then one read per key.
		let mut reads = 1 + accounts.len() as u64;
		if let Some(era) = pallet_staking_async::ActiveEra::<Runtime>::get() {
			let exposed: Vec<_> =
				pallet_staking_async::ErasStakersOverview::<Runtime>::iter_key_prefix(era.index)
					.collect();
			reads += exposed.len() as u64;
			accounts.extend(exposed);
		}
		let db = <Runtime as frame_system::Config>::DbWeight::get();
		(accounts, db.reads(reads).saturating_add(Weight::from_parts(0, 256 * reads)))
	}
}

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
	pallet_revive::migrations::v4::Migration<Runtime>,
	// polkadot-sdk#14063: Keys the account maps of `pallet_revive` with `Blake2_128Concat`.
	pallet_revive::migrations::v5::Migration<Runtime>,
	// polkadot-sdk#14151: Contract accounts are kept alive by references that the pallet holds.
	pallet_revive::migrations::v6::Migration<Runtime>,
);
