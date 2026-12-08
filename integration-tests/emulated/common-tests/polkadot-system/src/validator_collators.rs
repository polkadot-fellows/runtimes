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

//! Validator collation tests shared by the Polkadot system chains.
//!
//! Each chain in `ValidatorCollatorChains` runs all of them from its emulated test crate.

use asset_hub_polkadot_runtime::{
	governance::pallet_custom_origins::Origin as AssetHubOrigin,
	staking::{AnnounceValidatorSet, MaxValidatorSet, ValidatorSetToSystemChains},
	ValidatorCollatorChains,
};
use codec::{Decode, DecodeAll, Encode};
use emulated_integration_tests_common::xcm_emulator::{
	assert_expected_events, bx, Chain, Parachain, TestExt,
};
use frame_support::{
	assert_ok,
	sp_runtime::traits::{Dispatchable, TrailingZeroInput},
	traits::{Hooks, OnRuntimeUpgrade},
	weights::WeightMeter,
};
use frame_system::Pallet as System;
use pallet_session::Pallet as Session;
use pallet_staking_async::OnEraStart;
use pallet_validator_collators::{
	CollatorDraw, DrawnCollators, ExternalValidatorSet, MaxCollators, Pallet as ValidatorCollators,
};
use parachains_common::AccountId;
use polkadot_system_emulated_network::{AssetHubPolkadotPara as AssetHub, PolkadotMockNet};
use sp_keyring::Sr25519Keyring;
use sp_staking::ServiceKind;
use std::collections::BTreeSet;
use xcm::prelude::{
	Location, OriginKind, Transact, Unlimited, UnpaidExecution, VersionedLocation, VersionedXcm,
	Xcm,
};

type AssetHubRuntime = <AssetHub as Chain>::Runtime;
type RuntimeOf<Para> = <Para as Chain>::Runtime;
type CallOf<Para> = <RuntimeOf<Para> as frame_system::Config>::RuntimeCall;
type OriginOf<Para> = <RuntimeOf<Para> as frame_system::Config>::RuntimeOrigin;

fn assert_listed_by_asset_hub<CollatingChain: Parachain>() {
	let para_id = CollatingChain::para_id();
	assert!(
		ValidatorCollatorChains::get().contains(&para_id),
		"{para_id:?} is not in `ValidatorCollatorChains`"
	);
}

fn activate_era_one_on_asset_hub_with(who: &AccountId) {
	AssetHub::execute_with(|| {
		pallet_staking_async::ActiveEra::<AssetHubRuntime>::put(
			pallet_staking_async::ActiveEraInfo { index: 1, start: Some(0) },
		);
		pallet_staking_async::session_rotation::Eras::<AssetHubRuntime>::upsert_exposure(
			1,
			who,
			pallet_staking_async::Exposure { total: 1, own: 1, others: vec![] },
		);
	});
}

fn collation_points_on_asset_hub() -> Vec<(AccountId, u32)> {
	AssetHub::execute_with(|| {
		pallet_staking_async::ErasRewardPointsByService::<AssetHubRuntime>::get(
			1,
			ServiceKind::Collation,
		)
		.individual
		.into_iter()
		.collect()
	})
}

fn full_report() -> Vec<(AccountId, u32)> {
	(0..MaxValidatorSet::get())
		.map(|i| {
			let mut account = [0u8; 32];
			account[..4].copy_from_slice(&i.to_le_bytes());
			(AccountId::from(account), i + 1)
		})
		.collect()
}

fn send_transact_from_asset_hub(
	origin: <AssetHub as Chain>::RuntimeOrigin,
	destination: Location,
	call: Vec<u8>,
) {
	AssetHub::execute_with(|| {
		let send = <AssetHub as Chain>::RuntimeCall::PolkadotXcm(pallet_xcm::Call::send {
			dest: bx!(VersionedLocation::from(destination)),
			message: bx!(VersionedXcm::from(Xcm(vec![
				UnpaidExecution { weight_limit: Unlimited, check_origin: None },
				Transact {
					origin_kind: OriginKind::Xcm,
					fallback_max_weight: None,
					call: call.into()
				},
			]))),
		});
		assert_ok!(send.dispatch(origin));
	});
}

/// An era start on Asset Hub sets the validators of the chain, which draws none under no cap.
pub fn era_start_on_asset_hub_reaches_the_chain_without_drawing_collators_under_no_cap<
	CollatingChain,
>()
where
	CollatingChain: Parachain<Network = PolkadotMockNet>,
	RuntimeOf<CollatingChain>: pallet_validator_collators::Config + pallet_session::Config,
{
	assert_listed_by_asset_hub::<CollatingChain>();
	let para_id = CollatingChain::para_id();
	let validators: Vec<AccountId> =
		vec![Sr25519Keyring::Alice.to_account_id(), Sr25519Keyring::Bob.to_account_id()];

	// GIVEN the default cap and the collators of the chain
	let (session_index, collators) = CollatingChain::execute_with(|| {
		assert_eq!(MaxCollators::<RuntimeOf<CollatingChain>>::get(), CollatorDraw::None);
		(
			Session::<RuntimeOf<CollatingChain>>::current_index(),
			Session::<RuntimeOf<CollatingChain>>::validators(),
		)
	});

	// WHEN validator collation is on and Asset Hub starts era 1
	AssetHub::execute_with(|| {
		use asset_hub_polkadot_runtime::dynamic_params::validator_collation;
		type RuntimeEvent = <AssetHub as Chain>::RuntimeEvent;
		assert_ok!(asset_hub_polkadot_runtime::Parameters::set_parameter(
			<AssetHub as Chain>::RuntimeOrigin::root(),
			asset_hub_polkadot_runtime::RuntimeParameters::ValidatorCollation(
				validator_collation::Parameters::Enabled(validator_collation::Enabled, Some(true)),
			),
		));
		AnnounceValidatorSet::on_era_start(1, &validators);
		// THEN it sends the set to the chain
		assert_expected_events!(
			AssetHub,
			vec![
				RuntimeEvent::ValidatorSetAnnouncer(
					pallet_validator_set_announcer::Event::AnnouncementSent { destination, era: 1 }
				) => { destination: *destination == para_id, },
			]
		);
	});

	// AND the chain stores it, and the first forced rotation draws no validator
	CollatingChain::execute_with(|| {
		assert_eq!(
			ExternalValidatorSet::<RuntimeOf<CollatingChain>>::get()
				.map(|set| (set.era, set.validators.len())),
			Some((1, 2))
		);
		assert_eq!(Session::<RuntimeOf<CollatingChain>>::current_index(), session_index + 1);
		assert_eq!(
			DrawnCollators::<RuntimeOf<CollatingChain>>::get()
				.map(|drawn| (drawn.era, drawn.collators.len())),
			Some((1, 0))
		);
	});
	// AND the second enacts the empty draw, so the session keeps the existing collators
	CollatingChain::execute_with(|| {
		assert_eq!(Session::<RuntimeOf<CollatingChain>>::current_index(), session_index + 2);
		assert_eq!(Session::<RuntimeOf<CollatingChain>>::validators(), collators);
	});
}

/// The chain caches the relay chain epoch randomness from its next block.
pub fn relay_epoch_randomness_is_cached_from_the_next_block<CollatingChain>()
where
	CollatingChain: Parachain,
	RuntimeOf<CollatingChain>: pallet_validator_collators::Config,
{
	// GIVEN no cached randomness
	CollatingChain::execute_with(
		pallet_validator_collators::EpochRandomness::<RuntimeOf<CollatingChain>>::kill,
	);

	// WHEN the next block runs
	// THEN it caches the zero randomness of the emulator's relay state proof
	CollatingChain::execute_with(|| {
		assert_eq!(
			pallet_validator_collators::EpochRandomness::<RuntimeOf<CollatingChain>>::get(),
			Some([0; 32])
		)
	});
}

/// Blocks of the chain earn collation points on Asset Hub once governance sets them.
pub fn blocks_earn_points_on_asset_hub_only_after_governance_sets_them<CollatingChain>()
where
	CollatingChain: Parachain<Network = PolkadotMockNet>,
	RuntimeOf<CollatingChain>:
		pallet_validator_collators::Config + frame_system::Config<AccountId = AccountId>,
	OriginOf<CollatingChain>: From<pallet_xcm::Origin>,
{
	assert_listed_by_asset_hub::<CollatingChain>();
	let para_id = CollatingChain::para_id();
	let asset_hub = CollatingChain::sibling_location_of(AssetHub::para_id());
	let alice = Sr25519Keyring::Alice.to_account_id();
	let report_three_blocks_of_alice = || {
		CollatingChain::execute_with(|| {
			set_drawn::<RuntimeOf<CollatingChain>>(vec![alice.clone()]);
			for _ in 0..3 {
				<ValidatorCollators<RuntimeOf<CollatingChain>> as pallet_authorship::EventHandler<
					_,
					_,
				>>::note_author(alice.clone());
			}
			// The emulator does not run `on_poll`.
			<ValidatorCollators<RuntimeOf<CollatingChain>> as Hooks<_>>::on_poll(
				pallet_validator_collators::ReportPeriod::<RuntimeOf<CollatingChain>>::get(),
				&mut WeightMeter::new(),
			);
		});
	};

	// GIVEN Alice exposed in era 1 on Asset Hub, with no collation points
	activate_era_one_on_asset_hub_with(&alice);
	assert_eq!(collation_points_on_asset_hub(), vec![]);
	// AND the chain stores a set with Alice, who is drawn when her blocks are reported
	CollatingChain::execute_with(|| {
		assert_ok!(ValidatorCollators::<RuntimeOf<CollatingChain>>::set_validators(
			pallet_xcm::Origin::Xcm(asset_hub).into(),
			1,
			[alice.clone()].into_iter().collect::<BTreeSet<_>>().try_into().unwrap(),
		));
	});

	// WHEN the chain reports Alice's blocks under the default points
	report_three_blocks_of_alice();
	// THEN Asset Hub credits nothing
	AssetHub::execute_with(|| {
		type RuntimeEvent = <AssetHub as Chain>::RuntimeEvent;
		assert_expected_events!(
			AssetHub,
			vec![
				RuntimeEvent::StakingPointsConverter(
					pallet_staking_async_points_converter::Event::BlocksIgnored { source, blocks: 3 }
				) => { source: *source == para_id, },
			]
		);
	});
	assert_eq!(collation_points_on_asset_hub(), vec![]);

	// WHEN governance sets 5 points per block and the chain reports again
	AssetHub::execute_with(|| {
		assert_ok!(pallet_staking_async_points_converter::Pallet::<AssetHubRuntime>::set_points_per_service(
			<AssetHub as Chain>::RuntimeOrigin::root(),
			para_id,
			ServiceKind::Collation,
			5,
		));
	});
	report_three_blocks_of_alice();
	// THEN Asset Hub credits Alice
	assert_eq!(collation_points_on_asset_hub(), vec![(alice, 15)]);
}

/// The largest report the chain encodes with `encoded_report` decodes on Asset Hub.
pub fn report_decodes_on_asset_hub<CollatingChain: Parachain>(
	encoded_report: impl Fn(&[(AccountId, u32)]) -> Vec<u8>,
) {
	assert_listed_by_asset_hub::<CollatingChain>();
	// GIVEN the largest report of the chain
	let blocks = full_report();
	let encoded = encoded_report(&blocks);
	// WHEN Asset Hub decodes it
	// THEN it is the same `report_authored_blocks`
	let expected: asset_hub_polkadot_runtime::RuntimeCall =
		pallet_staking_async_points_converter::Call::report_authored_blocks { blocks }.into();
	assert_eq!(
		asset_hub_polkadot_runtime::RuntimeCall::decode_all(&mut &encoded[..]),
		Ok(expected)
	);
}

/// The largest validator set Asset Hub sends decodes on the chain as `set_validators`.
pub fn validator_set_of_asset_hub_decodes<CollatingChain>()
where
	CollatingChain: Parachain,
	RuntimeOf<CollatingChain>:
		pallet_validator_collators::Config + frame_system::Config<AccountId = AccountId>,
	CallOf<CollatingChain>: From<pallet_validator_collators::Call<RuntimeOf<CollatingChain>>>,
{
	assert_listed_by_asset_hub::<CollatingChain>();
	// GIVEN the largest validator set Asset Hub sends
	let validators: Vec<AccountId> = full_report().into_iter().map(|(who, _)| who).collect();
	let encoded = ValidatorSetToSystemChains::encoded_call(7, &validators);
	// WHEN the chain decodes it
	// THEN it is the same `set_validators`
	let expected: CallOf<CollatingChain> = pallet_validator_collators::Call::set_validators {
		era: 7,
		validators: validators.into_iter().collect::<BTreeSet<_>>().try_into().unwrap_or_else(
			|_| panic!("the largest set of Asset Hub fits `MaxValidators` of the chain"),
		),
	}
	.into();
	assert_eq!(CallOf::<CollatingChain>::decode_all(&mut &encoded[..]), Ok(expected));
}

/// Asset Hub's `StakingAdmin` sets the cap of the chain over XCM, and `GeneralAdmin` does not.
pub fn asset_hub_staking_admin_sets_the_cap<CollatingChain>()
where
	CollatingChain: Parachain<Network = PolkadotMockNet>,
	RuntimeOf<CollatingChain>: pallet_validator_collators::Config + pallet_message_queue::Config,
	CallOf<CollatingChain>: From<pallet_validator_collators::Call<RuntimeOf<CollatingChain>>>,
	<RuntimeOf<CollatingChain> as frame_system::Config>::RuntimeEvent:
		TryInto<pallet_message_queue::Event<RuntimeOf<CollatingChain>>>,
{
	assert_listed_by_asset_hub::<CollatingChain>();
	let set_cap = |max| {
		CallOf::<CollatingChain>::from(pallet_validator_collators::Call::set_max_collators { max })
			.encode()
	};
	let destination = AssetHub::sibling_location_of(CollatingChain::para_id());
	// GIVEN the default cap
	CollatingChain::execute_with(|| {
		assert_eq!(MaxCollators::<RuntimeOf<CollatingChain>>::get(), CollatorDraw::None)
	});

	// WHEN Asset Hub's GeneralAdmin sends a cap
	send_transact_from_asset_hub(
		AssetHubOrigin::GeneralAdmin.into(),
		destination.clone(),
		set_cap(CollatorDraw::UpTo(1)),
	);
	// THEN the message is processed and the cap stays
	CollatingChain::execute_with(|| {
		assert!(System::<RuntimeOf<CollatingChain>>::events().into_iter().any(|record| matches!(
			TryInto::<pallet_message_queue::Event<RuntimeOf<CollatingChain>>>::try_into(
				record.event
			),
			Ok(pallet_message_queue::Event::Processed { success: true, .. })
		)));
		assert_eq!(MaxCollators::<RuntimeOf<CollatingChain>>::get(), CollatorDraw::None);
	});

	// WHEN Asset Hub's StakingAdmin sends a cap
	send_transact_from_asset_hub(
		AssetHubOrigin::StakingAdmin.into(),
		destination,
		set_cap(CollatorDraw::UpTo(3)),
	);
	// THEN the chain stores it
	CollatingChain::execute_with(|| {
		assert_eq!(MaxCollators::<RuntimeOf<CollatingChain>>::get(), CollatorDraw::UpTo(3))
	});
}

/// Stores `drawn` as the validators drawn for era 1. Called in the block of the report, since the
/// emulator runs the forced rotations, which draw again, in the blocks after a set arrives.
fn set_drawn<Runtime: pallet_validator_collators::Config<AccountId = AccountId>>(
	drawn: Vec<AccountId>,
) {
	DrawnCollators::<Runtime>::put(pallet_validator_collators::EraCollators {
		era: 1,
		collators: drawn.try_into().unwrap(),
	});
}

/// Runs the migrations of the upgrade that turns validator collation on, as from the previous
/// release.
fn upgrade<Para: Chain, Migrations: OnRuntimeUpgrade>(version: u32) {
	Para::execute_with(|| {
		frame_system::LastRuntimeUpgrade::<RuntimeOf<Para>>::put(
			frame_system::LastRuntimeUpgradeInfo {
				spec_version: (version - 1).into(),
				spec_name: Default::default(),
			},
		);
		Migrations::on_runtime_upgrade();
	});
}

fn upgrade_asset_hub() {
	upgrade::<AssetHub, asset_hub_polkadot_runtime::migrations::SingleBlockMigrations>(
		asset_hub_polkadot_runtime::ValidatorCollationMigrationVersion::get(),
	);
}

/// Once the chain and Asset Hub ran the upgrade, the next era start draws a validator that
/// registered keys after the upgrade, under the launch cap.
pub fn after_the_upgrade_an_era_start_draws_a_validator_with_keys<CollatingChain, Migrations>(
	version: u32,
) where
	CollatingChain: Parachain<Network = PolkadotMockNet>,
	RuntimeOf<CollatingChain>: pallet_validator_collators::Config
		+ pallet_session::Config<ValidatorId = AccountId>
		+ frame_system::Config<AccountId = AccountId>,
	Migrations: OnRuntimeUpgrade,
{
	assert_listed_by_asset_hub::<CollatingChain>();
	let alice = Sr25519Keyring::Alice.to_account_id();
	let bob = Sr25519Keyring::Bob.to_account_id();

	// GIVEN the chain and Asset Hub ran the upgrade
	upgrade::<CollatingChain, Migrations>(version);
	upgrade_asset_hub();
	// AND Alice registered keys on the chain after it, Bob did not
	let session_index = CollatingChain::execute_with(|| {
		assert_eq!(MaxCollators::<RuntimeOf<CollatingChain>>::get(), CollatorDraw::UpTo(20));
		let keys = <RuntimeOf<CollatingChain> as pallet_session::Config>::Keys::decode(
			&mut TrailingZeroInput::new(Sr25519Keyring::Alice.public().as_ref()),
		)
		.unwrap();
		pallet_session::NextKeys::<RuntimeOf<CollatingChain>>::insert(&alice, keys);
		Session::<RuntimeOf<CollatingChain>>::current_index()
	});

	// WHEN Asset Hub starts era 1 with Alice and Bob
	AssetHub::execute_with(|| AnnounceValidatorSet::on_era_start(1, &[alice.clone(), bob]));

	// THEN the first forced rotation draws Alice only
	CollatingChain::execute_with(|| {
		assert_eq!(Session::<RuntimeOf<CollatingChain>>::current_index(), session_index + 1);
		assert_eq!(
			DrawnCollators::<RuntimeOf<CollatingChain>>::get()
				.map(|drawn| (drawn.era, drawn.collators.into_inner())),
			Some((1, vec![alice.clone()]))
		);
	});
	// AND the second makes her a collator
	CollatingChain::execute_with(|| {
		assert_eq!(Session::<RuntimeOf<CollatingChain>>::current_index(), session_index + 2);
		assert!(Session::<RuntimeOf<CollatingChain>>::validators().contains(&alice));
	});
}

/// After the upgrade a drawn validator earns `points_per_block` on Asset Hub for each block it
/// authors on the chain, while an undrawn validator that is a candidate there earns nothing, since
/// it collates in every era from its candidate slot.
pub fn after_the_upgrade_only_drawn_validators_earn_points<CollatingChain>(points_per_block: u32)
where
	CollatingChain: Parachain<Network = PolkadotMockNet>,
	RuntimeOf<CollatingChain>: pallet_validator_collators::Config
		+ pallet_collator_selection::Config
		+ frame_system::Config<AccountId = AccountId>,
	OriginOf<CollatingChain>: From<pallet_xcm::Origin>,
{
	assert_listed_by_asset_hub::<CollatingChain>();
	let asset_hub = CollatingChain::sibling_location_of(AssetHub::para_id());
	let alice = Sr25519Keyring::Alice.to_account_id();
	let candidate = Sr25519Keyring::Ferdie.to_account_id();

	// GIVEN Asset Hub ran the upgrade, with Alice and the candidate exposed in era 1
	upgrade_asset_hub();
	activate_era_one_on_asset_hub_with(&alice);
	activate_era_one_on_asset_hub_with(&candidate);
	// AND the chain stores a set with both, and the candidate is a candidate there
	CollatingChain::execute_with(|| {
		pallet_collator_selection::CandidateList::<RuntimeOf<CollatingChain>>::put(
			frame_support::BoundedVec::truncate_from(vec![
				pallet_collator_selection::CandidateInfo {
					who: candidate.clone(),
					deposit: Default::default(),
				},
			]),
		);
		assert_ok!(ValidatorCollators::<RuntimeOf<CollatingChain>>::set_validators(
			pallet_xcm::Origin::Xcm(asset_hub).into(),
			1,
			[alice.clone(), candidate.clone()]
				.into_iter()
				.collect::<BTreeSet<_>>()
				.try_into()
				.unwrap(),
		));
	});

	// WHEN both author 3 blocks and the chain reports, with Alice drawn
	CollatingChain::execute_with(|| {
		set_drawn::<RuntimeOf<CollatingChain>>(vec![alice.clone()]);
		for who in [&alice, &candidate] {
			for _ in 0..3 {
				<ValidatorCollators<RuntimeOf<CollatingChain>> as pallet_authorship::EventHandler<
					_,
					_,
				>>::note_author(who.clone());
			}
		}
		<ValidatorCollators<RuntimeOf<CollatingChain>> as Hooks<_>>::on_poll(
			pallet_validator_collators::ReportPeriod::<RuntimeOf<CollatingChain>>::get(),
			&mut WeightMeter::new(),
		);
	});

	// THEN Asset Hub credits Alice at the launch points and the candidate gets nothing
	assert_eq!(collation_points_on_asset_hub(), vec![(alice, 3 * points_per_block)]);
}
