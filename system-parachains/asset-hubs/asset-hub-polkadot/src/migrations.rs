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
use crate::{ad_migration, Runtime};
#[cfg(feature = "try-runtime")]
use alloc::vec::Vec;
use frame_support::{traits::OnRuntimeUpgrade, weights::Weight};
use frame_system::RawOrigin;
use sp_runtime::Perbill;
use system_parachains_common::validator_collators::{
	set_max_collators_unless_stored, upgraded_before,
};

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
	// Turns validator collation on with the initial values.
	EnableValidatorCollation,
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

const LOG_TARGET: &str = "runtime::validator-collators";

/// Collation points per authored block on each collating chain, sized as a share of all era
/// points. Asset Hub and People get 21% and 19% once all 320 validators collate, and keep these
/// values at every cap. Bulletin makes 6 s blocks, a third of Asset Hub's, and is set per cap for
/// 17%: at cap 20 each drawn validator authors about 14,400 / (20 + 8) = 514 blocks per era.
pub const INITIAL_COLLATION_POINTS: [(u32, u32); 3] = [
	(polkadot_runtime_constants::system_parachain::ASSET_HUB_ID, 490),
	(polkadot_runtime_constants::system_parachain::PEOPLE_ID, 440),
	(polkadot_runtime_constants::system_parachain::BULLETIN_ID, 1_600),
];

/// DAP split of `buffer`, `staker_rewards` and `validator_incentive`.
pub const INITIAL_COLLATION_BUDGET: [Perbill; 3] = [
	Perbill::from_parts(301_000_000),
	Perbill::from_parts(452_000_000),
	Perbill::from_parts(247_000_000),
];

/// DAP split on chain when the release was made. The upgrade replaces only this one.
pub const BUDGET_BEFORE_COLLATION: [Perbill; 3] = [
	Perbill::from_parts(427_000_000),
	Perbill::from_parts(452_000_000),
	Perbill::from_parts(121_000_000),
];

/// The DAP split of [`INITIAL_COLLATION_BUDGET`].
pub fn initial_collation_budget_allocation() -> pallet_dap::BudgetAllocationMap {
	budget_allocation(INITIAL_COLLATION_BUDGET)
}

/// The DAP split of [`BUDGET_BEFORE_COLLATION`].
pub fn budget_allocation_before_collation() -> pallet_dap::BudgetAllocationMap {
	budget_allocation(BUDGET_BEFORE_COLLATION)
}

fn budget_allocation(
	[buffer, staker_rewards, validator_incentive]: [Perbill; 3],
) -> pallet_dap::BudgetAllocationMap {
	use pallet_staking_async::{Seed, StakerRewardRecipient, ValidatorIncentiveRecipient};
	use sp_staking::budget::BudgetRecipient;
	type Pots = Seed<crate::staking::StakingPotsPalletId>;
	alloc::collections::BTreeMap::from([
		(<crate::Dap as BudgetRecipient<crate::AccountId>>::budget_key(), buffer),
		(
			<StakerRewardRecipient<Pots> as BudgetRecipient<crate::AccountId>>::budget_key(),
			staker_rewards,
		),
		(
			<ValidatorIncentiveRecipient<Pots> as BudgetRecipient<crate::AccountId>>::budget_key(),
			validator_incentive,
		),
	])
	.try_into()
	.expect("three recipients fit the budget map")
}

fn validator_collation_enabled_key() -> crate::RuntimeParametersKey {
	use crate::dynamic_params::validator_collation::{Enabled, ParametersKey};
	ParametersKey::from(Enabled).into()
}

/// Turns validator collation on: points per authored block, cap, DAP split and the
/// `ValidatorCollation` switch, last. Calls each dispatchable with Root.
///
/// A nonzero points value, cap or switch that governance already stored is kept. The DAP split is
/// set only if it still is [`BUDGET_BEFORE_COLLATION`]. A split governance changed since is kept
/// and logged as an error, and `pre_upgrade` fails on it.
pub struct EnableValidatorCollation;

impl OnRuntimeUpgrade for EnableValidatorCollation {
	fn on_runtime_upgrade() -> Weight {
		use crate::dynamic_params::validator_collation;
		use pallet_staking_async_points_converter::{PointsPerService, WeightInfo as _};
		use sp_staking::ServiceKind::Collation;

		let db = <Runtime as frame_system::Config>::DbWeight::get();
		let mut weight = db.reads(1);
		if !upgraded_before::<Runtime>(crate::ValidatorCollationMigrationVersion::get()) {
			return weight;
		}
		let log_error = |step: &str, error| log::error!(target: LOG_TARGET, "failed to set the {step}: {error:?}");

		for (para, points) in INITIAL_COLLATION_POINTS {
			weight.saturating_accrue(db.reads(1));
			if PointsPerService::<Runtime>::contains_key(
				cumulus_primitives_core::ParaId::from(para),
				Collation,
			) {
				log::info!(target: LOG_TARGET, "points of {para} already stored, kept");
				continue;
			}
			crate::StakingPointsConverter::set_points_per_service(
				RawOrigin::Root.into(),
				para.into(),
				Collation,
				points,
			)
			.unwrap_or_else(|error| log_error("points", error));
			weight.saturating_accrue(
				<Runtime as pallet_staking_async_points_converter::Config>::WeightInfo::set_points_per_service(),
			);
		}

		weight.saturating_accrue(set_max_collators_unless_stored::<Runtime>(
			pallet_validator_collators::CollatorDraw::UpTo(
				system_parachains_common::validator_collators::INITIAL_MAX_COLLATORS,
			),
		));

		weight.saturating_accrue(db.reads(1));
		let split = pallet_dap::BudgetAllocation::<Runtime>::get();
		if split == budget_allocation_before_collation() {
			crate::Dap::set_budget_allocation(
				RawOrigin::Root.into(),
				initial_collation_budget_allocation(),
			)
			.unwrap_or_else(|error| log_error("DAP split", error));
			weight.saturating_accrue(
				<<Runtime as pallet_dap::Config>::WeightInfo as pallet_dap::WeightInfo>::set_budget_allocation(),
			);
		} else if split != initial_collation_budget_allocation() {
			log::error!(target: LOG_TARGET, "DAP split changed since the release, kept: {split:?}");
		}

		weight.saturating_accrue(db.reads(1));
		if pallet_parameters::Parameters::<Runtime>::contains_key(validator_collation_enabled_key())
		{
			log::info!(target: LOG_TARGET, "switch already stored, kept");
			return weight;
		}
		crate::Parameters::set_parameter(
			RawOrigin::Root.into(),
			crate::RuntimeParameters::ValidatorCollation(validator_collation::Parameters::Enabled(
				validator_collation::Enabled,
				Some(true),
			)),
		)
		.unwrap_or_else(|error| log_error("switch", error));
		weight.saturating_add(
			<<Runtime as pallet_parameters::Config>::WeightInfo as pallet_parameters::WeightInfo>::set_parameter(),
		)
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<Vec<u8>, sp_runtime::TryRuntimeError> {
		use codec::Encode;
		use frame_support::traits::Get;
		use pallet_staking_async_points_converter::PointsPerService;
		use pallet_validator_collators::MaxCollators;

		let points: Vec<Option<u32>> = INITIAL_COLLATION_POINTS
			.iter()
			.map(|(para, _)| {
				let para = cumulus_primitives_core::ParaId::from(*para);
				PointsPerService::<Runtime>::contains_key(para, sp_staking::ServiceKind::Collation)
					.then(|| {
						PointsPerService::<Runtime>::get(para, sp_staking::ServiceKind::Collation)
					})
			})
			.collect();
		let cap = MaxCollators::<Runtime>::exists().then(MaxCollators::<Runtime>::get);
		let gated_in = upgraded_before::<Runtime>(crate::ValidatorCollationMigrationVersion::get());
		let split = pallet_dap::BudgetAllocation::<Runtime>::get();
		frame_support::ensure!(
			!gated_in ||
				split == budget_allocation_before_collation() ||
				split == initial_collation_budget_allocation(),
			"DAP split changed since the release, the upgrade would not set the initial split"
		);
		let switch = pallet_parameters::Parameters::<Runtime>::contains_key(
			validator_collation_enabled_key(),
		)
		.then(crate::dynamic_params::validator_collation::Enabled::get);
		Ok((gated_in, points, cap, switch).encode())
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
		use codec::Decode;
		use frame_support::{ensure, traits::Get};
		use pallet_validator_collators::{CollatorDraw, MaxCollators};

		let (gated_in, points, cap, switch): (
			bool,
			Vec<Option<u32>>,
			Option<CollatorDraw>,
			Option<bool>,
		) = Decode::decode(&mut &state[..]).map_err(|_| "cannot decode the pre-state")?;
		if !gated_in {
			return Ok(());
		}
		for ((para, initial), stored) in INITIAL_COLLATION_POINTS.into_iter().zip(points) {
			ensure!(
				pallet_staking_async_points_converter::PointsPerService::<Runtime>::get(
					cumulus_primitives_core::ParaId::from(para),
					sp_staking::ServiceKind::Collation,
				) == stored.unwrap_or(initial),
				"unexpected points per block"
			);
		}
		ensure!(
			MaxCollators::<Runtime>::get() ==
				cap.unwrap_or(CollatorDraw::UpTo(
					system_parachains_common::validator_collators::INITIAL_MAX_COLLATORS
				)),
			"unexpected cap"
		);
		ensure!(
			crate::dynamic_params::validator_collation::Enabled::get() == switch.unwrap_or(true),
			"unexpected switch"
		);

		let allocation = pallet_dap::BudgetAllocation::<Runtime>::get();
		ensure!(allocation == initial_collation_budget_allocation(), "unexpected DAP split");
		let registered: Vec<_> =
			<<Runtime as pallet_dap::Config>::BudgetRecipients as sp_staking::budget::BudgetRecipientList<
				crate::AccountId,
			>>::recipients()
			.into_iter()
			.map(|(key, _)| key)
			.collect();
		ensure!(
			allocation.keys().all(|key| registered.contains(key)),
			"a DAP key is not a registered recipient"
		);
		ensure!(
			allocation.values().map(|part| part.deconstruct() as u64).sum::<u64>() ==
				Perbill::one().deconstruct() as u64,
			"the DAP split does not sum to 100%"
		);
		Ok(())
	}
}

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
