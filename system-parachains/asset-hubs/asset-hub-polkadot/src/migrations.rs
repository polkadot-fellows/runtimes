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
	set_max_collators_if_different, upgraded_before,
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
	// One-time purge of the session keys of accounts that are not collators, so validators
	// with old keys are not drawn as collators. Runs only when upgrading to 2.8.0.
	system_parachains_common::session_keys::PurgeSessionKeys<
		Runtime,
		crate::ValidatorCollationMigrationVersion,
		StaleSessionKeys,
	>,
	// Turns validator collation on with the initial values.
	EnableValidatorCollation,
);

frame_support::parameter_types! {
	/// Accounts with session keys that are not collators, read at block 24558880 (18 Dec 2026).
	pub const StaleSessionKeys: &'static [[u8; 32]] = &[
		hex_literal::hex!("0000966d74f8027e07b43717b6876d97544fe0d71facef06acc8382749ae944e"),
		hex_literal::hex!("00eaf866dd7d3a3565daa3d8281821057342beddcb9058c36bb9e42aa91eb2d4"),
		hex_literal::hex!("06350f7e75189bd5ad4d881fc9cad9a9d88a6bdfc3f89df2628e00c11f10b673"),
		hex_literal::hex!("0b2d0013fb974794bd7aa452465b567d48ef70373fe231a637c1fb7c547e85b3"),
		hex_literal::hex!("0e46f6634c80cde79f7203321e4096a94ada9e6b22f8b35ccbc067e3377245ff"),
		hex_literal::hex!("1464ab31c05fe525ada37e761ea404a521f1a4dde6789dbd0785409b59e56968"),
		hex_literal::hex!("1979894f664f79e658d8ef6328a580f0a1cab252913a4dd463ca35a4c792007b"),
		hex_literal::hex!("201c57f0d8a13b88d3a576b65e24f036e852eb46d7c0830dc22bb7d1311ea332"),
		hex_literal::hex!("20b456b7a8651f0b81f4517ffc79737cc392230cdd92a5b4bfa09ac728a0b10e"),
		hex_literal::hex!("252a69cb3b782cfc3696fed0fe67bd0c92ca21f2767482af41a902e5a8281145"),
		hex_literal::hex!("2c2ae8bdb427c81c7d4d8a0677fe31a293037840d9f527d6f7efd7732fe4f050"),
		hex_literal::hex!("360cab76d30269deab3c49be517d42bcc30ded3329807d5dcbed13c78ac40d29"),
		hex_literal::hex!("3864914c091e27e83517e39d531a768d8c8f1c92491aed9c55b515debd12beb5"),
		hex_literal::hex!("423d21c04c4af8ee73591112e080088c5df64880e35f08ff46b08fe59c50bb65"),
		hex_literal::hex!("4869955d19a5ee9ff19d510e4867342d10149d232e52085fcc9a552244a7d23b"),
		hex_literal::hex!("4ae1667b2b26d002bbe7bab966acd870cd8bf316f56cf731d7bfd998697bc475"),
		hex_literal::hex!("4f8498197a777b44b7f5fc46a43420701bd1ef09d99e2fb673baf8bfd5210bd6"),
		hex_literal::hex!("5009e192ec169788c9c1f0202fe7c2bc79405ff8b6e1d1ac78fd6152006e606d"),
		hex_literal::hex!("507edea24cb740e4e9505173d415ded61f4e326fab8254cae5f76b0b1b608d61"),
		hex_literal::hex!("580d98ca97582f6c507ca432880d0b68c3cc0e3c3cbe7b5edf3f6bb2d48e017d"),
		hex_literal::hex!("583c37216c432481671a631708c93a9d72d04bc95b0e3cb124fc8dc8e3f34d03"),
		hex_literal::hex!("60f1ddbbeb3b254ac6ad5c824a173ea6cd96738b022be2d1fb528ca964382801"),
		hex_literal::hex!("6235dee4a39ef38c0eb3282ece69c8a754b385470bcd0099b3e47e2d3e4b6e26"),
		hex_literal::hex!("6610a5024c2a5db3d02056d4344d120ec7be283100d71a6715f09275167e4f38"),
		hex_literal::hex!("6e4d0d17998678b5b7b0889fa600c3b825fe0436689de01d58899a233a314500"),
		hex_literal::hex!("73e607a191950f92e37098bff6ccad88ba1f3f294608726bbca2494b8578c17e"),
		hex_literal::hex!("74ff8820463f0a2ac820751a6774448e862efa6a12bafd60ab4d5491a3a24921"),
		hex_literal::hex!("78214f21e246ced056e528068c462f598a5c9d39741629c73004fd6fe0e0a302"),
		hex_literal::hex!("78b8af7b19df611b2ff0021acccb026ac97a2772606ea2e271617d6770ba9a47"),
		hex_literal::hex!("7c4e144380357ad3e690e74f5b7bbbe4b7d6ab1579d4c6d7c844ef003cad9a24"),
		hex_literal::hex!("7ceabaeadda312e66451f8d1ef360778199f670deb31e54ac87b940663137b29"),
		hex_literal::hex!("8af7b72f778ee56085106d2e99935fe6b55e72cffba39332e315e7a5481f3d10"),
		hex_literal::hex!("8eef6710734f5d1e7d2eb303fa8f04e9bef65fb680647b24624723f95b868964"),
		hex_literal::hex!("944f4540e9f97db466cf49eaa9c997e61a95477034d26dd333bb7886b46b4d3c"),
		hex_literal::hex!("9c790f446c03816a7ed6b17dc8657b02c103edee14fa8d8e5d4a06858071625e"),
		hex_literal::hex!("a225b0e7cf9cf454c3ecf0d3477cd774c612795c312dcba6d09beea92aaf2a6c"),
		hex_literal::hex!("a65fb352dd40a78cdeba38fd0f9160fe7db0ab1c9c90355b7656315039989734"),
		hex_literal::hex!("acc3aec634ec9d8dc45d78a1790710cf66d0371da1df3f47d116030b2df77729"),
		hex_literal::hex!("b499c35e669b0816592ecc3443189b7f556df8f5688d75a9cb22e9105ddb542c"),
		hex_literal::hex!("b67544d8fc3e876a998922fff487704f056e2e2a35bfafd08807df859b99740f"),
		hex_literal::hex!("b859f6c3940fa44450a61c0fd482bfe7fd52389a178073e147fe57155a232b52"),
		hex_literal::hex!("b89205ce31d683306fe33bdd0686ec19f873c4e5987555a11d81699a0c7c9636"),
		hex_literal::hex!("bc81d1b8a3c50fedf5323698e1fd52fecfcda7436b8ac0ac6f663e146f4d4f5c"),
		hex_literal::hex!("c09033af1dd99c3727bd222c35d9d34e8e4403441792399b08df0d60544fbd48"),
		hex_literal::hex!("c5c07ba203d7375675f5c1ebe70f0a5bb729ae57b48bcc877fcc2ab21309b762"),
		hex_literal::hex!("cc52156f09978540d3163b798f65a8788bd04d828f366674bf9ea1f88e96f519"),
		hex_literal::hex!("ccf25037c2f6847236f22ee081e854b12501f3802dd0bf9e220ba10b56481b62"),
		hex_literal::hex!("d0a2c7a2b830170c33ed114723d909c3f910c4f9191a2b6c12f76056cb8b030f"),
		hex_literal::hex!("d20c48187d0bfbd03538630db7c598fe1b52ef3543bc5d60ad51ca62bfab7a27"),
		hex_literal::hex!("d676df19025bea8f89e946f5e7f8dd0635dcdf33d56a38bb26eb4e0e0c9d3b6e"),
		hex_literal::hex!("da9f7fd3d9612a68d2ead69dde53297b172b7db514d0d261e7c5be987df7f32a"),
		hex_literal::hex!("e272df04c4d1eef779341d14da26699e3832ed5a73ceda96a206ef1c4569f477"),
		hex_literal::hex!("e37efb87df7c6be66767f78c8dd462ac8fb56e27144934260bddb0886715216f"),
		hex_literal::hex!("e6226918bc11724b95485fdc340d7e87d6b2b444b7a2f742fa41fde0294bfe36"),
		hex_literal::hex!("ecfafa8de097f01eff3d1671943234cbbde575acd4612e603cedbfb2cecb6025"),
		hex_literal::hex!("ee676ce622a2166b32f7c7f61cbcb0c99119785a0cf36b1ee03073859c18b22e"),
		hex_literal::hex!("f3d2cb77a86fd80b879b78ab47c4b4e0cd065780484fb5b149c586ae34f64c3b"),
		hex_literal::hex!("f40cd7a2181289e32776625b9f3a193f749e33ce1bdeb76cfaabece606c7324c"),
		hex_literal::hex!("fc398d5d0e8c801c3b8e03df88f405efa09ec4c2da0c9773461fedb18bf96c06"),
		hex_literal::hex!("fe113e58acfc69eb0ca4be692ef2663b6508a20ae3b452ad42a89eccab0ea854"),
		hex_literal::hex!("fe47af92bd11422288c4c8b0d94743946c73163564662ae63f48af114ed3dd15"),
	];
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

/// DAP split on chain when the release was made.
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

#[cfg(feature = "try-runtime")]
fn validator_collation_enabled_key() -> crate::RuntimeParametersKey {
	use crate::dynamic_params::validator_collation::{Enabled, ParametersKey};
	ParametersKey::from(Enabled).into()
}

/// Turns validator collation on: points per authored block, cap, DAP split and the
/// `ValidatorCollation` switch, last. Calls each dispatchable with Root.
///
/// Each value is set unless it already holds its target, so values governance stored before
/// enactment are replaced. `pre_upgrade` fails on a stored value other than the target, and on a
/// DAP split other than [`BUDGET_BEFORE_COLLATION`] or the target.
pub struct EnableValidatorCollation;

impl OnRuntimeUpgrade for EnableValidatorCollation {
	fn on_runtime_upgrade() -> Weight {
		use crate::dynamic_params::validator_collation;
		use frame_support::traits::Get;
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
			if PointsPerService::<Runtime>::get(
				cumulus_primitives_core::ParaId::from(para),
				Collation,
			) == points
			{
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

		weight.saturating_accrue(set_max_collators_if_different::<Runtime>(
			pallet_validator_collators::CollatorDraw::UpTo(
				system_parachains_common::validator_collators::INITIAL_MAX_COLLATORS,
			),
		));

		weight.saturating_accrue(db.reads(1));
		if pallet_dap::BudgetAllocation::<Runtime>::get() != initial_collation_budget_allocation() {
			crate::Dap::set_budget_allocation(
				RawOrigin::Root.into(),
				initial_collation_budget_allocation(),
			)
			.unwrap_or_else(|error| log_error("DAP split", error));
			weight.saturating_accrue(
				<<Runtime as pallet_dap::Config>::WeightInfo as pallet_dap::WeightInfo>::set_budget_allocation(),
			);
		}

		weight.saturating_accrue(db.reads(1));
		if validator_collation::Enabled::get() {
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
		use frame_support::{ensure, traits::Get};
		use pallet_staking_async_points_converter::PointsPerService;
		use pallet_validator_collators::{CollatorDraw, MaxCollators};
		use sp_staking::ServiceKind::Collation;

		let gated_in = upgraded_before::<Runtime>(crate::ValidatorCollationMigrationVersion::get());
		if !gated_in {
			return Ok(gated_in.encode());
		}
		for (para, points) in INITIAL_COLLATION_POINTS {
			let para = cumulus_primitives_core::ParaId::from(para);
			ensure!(
				!PointsPerService::<Runtime>::contains_key(para, Collation) ||
					PointsPerService::<Runtime>::get(para, Collation) == points,
				"stored points per block would be replaced"
			);
		}
		ensure!(
			!MaxCollators::<Runtime>::exists() ||
				MaxCollators::<Runtime>::get() ==
					CollatorDraw::UpTo(
						system_parachains_common::validator_collators::INITIAL_MAX_COLLATORS
					),
			"a stored cap would be replaced"
		);
		let split = pallet_dap::BudgetAllocation::<Runtime>::get();
		ensure!(
			split == budget_allocation_before_collation() ||
				split == initial_collation_budget_allocation(),
			"DAP split changed since the release, the upgrade would replace it"
		);
		ensure!(
			!pallet_parameters::Parameters::<Runtime>::contains_key(
				validator_collation_enabled_key()
			) || crate::dynamic_params::validator_collation::Enabled::get(),
			"a stored switch would be replaced"
		);
		Ok(gated_in.encode())
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
		use codec::Decode;
		use frame_support::{ensure, traits::Get};
		use pallet_validator_collators::{CollatorDraw, MaxCollators};

		let gated_in: bool =
			Decode::decode(&mut &state[..]).map_err(|_| "cannot decode the pre-state")?;
		if !gated_in {
			return Ok(());
		}
		for (para, points) in INITIAL_COLLATION_POINTS {
			ensure!(
				pallet_staking_async_points_converter::PointsPerService::<Runtime>::get(
					cumulus_primitives_core::ParaId::from(para),
					sp_staking::ServiceKind::Collation,
				) == points,
				"unexpected points per block"
			);
		}
		ensure!(
			MaxCollators::<Runtime>::get() ==
				CollatorDraw::UpTo(
					system_parachains_common::validator_collators::INITIAL_MAX_COLLATORS
				),
			"unexpected cap"
		);
		ensure!(crate::dynamic_params::validator_collation::Enabled::get(), "unexpected switch");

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
