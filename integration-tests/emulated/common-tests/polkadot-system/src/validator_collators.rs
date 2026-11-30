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

//! Test cases for the chains where validators collate through `pallet-validator-collators`.
//!
//! A chain in `ValidatorCollatorChains` of Asset Hub must call every function from a `#[test]` of
//! its emulated test crate. The functions that exchange XCM with Asset Hub require `C` on
//! `PolkadotMockNet`, the network of that Asset Hub.

use asset_hub_polkadot_runtime::{
	governance::pallet_custom_origins::Origin as AssetHubOrigin,
	staking::{AnnounceValidatorSet, MaxValidatorSet, ValidatorSetToSystemChains},
	ValidatorCollatorChains,
};
use codec::{DecodeAll, Encode};
use emulated_integration_tests_common::xcm_emulator::{
	assert_expected_events, bx, Chain, Parachain, TestExt,
};
use frame_support::{
	assert_ok, sp_runtime::traits::Dispatchable, traits::Hooks, weights::WeightMeter,
};
use pallet_staking_async::OnEraStart;
use pallet_validator_collators::{
	CollatorDraw, DrawnCollators, ExternalValidatorSet, MaxCollators,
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
type RuntimeOf<C> = <C as Chain>::Runtime;
type CallOf<C> = <RuntimeOf<C> as frame_system::Config>::RuntimeCall;
type OriginOf<C> = <RuntimeOf<C> as frame_system::Config>::RuntimeOrigin;
type EventOf<C> = <RuntimeOf<C> as frame_system::Config>::RuntimeEvent;

/// Asset Hub sends its validator set to `C` and accepts the blocks `C` reports.
fn assert_listed_by_asset_hub<C: Parachain>() {
	let para_id = C::para_id();
	assert!(
		ValidatorCollatorChains::get().contains(&para_id),
		"{para_id:?} is not in `ValidatorCollatorChains`"
	);
}

/// The events of pallet `E` since the last block of the chain ended.
fn events_of<R: frame_system::Config, E>() -> Vec<E>
where
	R::RuntimeEvent: TryInto<E>,
{
	frame_system::Pallet::<R>::events()
		.into_iter()
		.filter_map(|record| record.event.try_into().ok())
		.collect()
}

/// Era 1 is active on Asset Hub with `who` exposed, so credited points reach `who`.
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

/// The largest list of blocks a chain reports, one entry per validator of a full set.
fn full_report() -> Vec<(AccountId, u32)> {
	(0..MaxValidatorSet::get())
		.map(|i| {
			let mut account = [0u8; 32];
			account[..4].copy_from_slice(&i.to_le_bytes());
			(AccountId::from(account), i + 1)
		})
		.collect()
}

/// Sends `call` from Asset Hub to `destination` for `origin` to execute there, as a
/// referendum's `pallet_xcm::send` does.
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

/// An era start on Asset Hub stores the set on `C`, and `C` draws no validator under no cap.
pub fn era_start_on_asset_hub_reaches_the_chain_without_drawing_collators_under_no_cap<C>()
where
	C: Parachain<Network = PolkadotMockNet>,
	RuntimeOf<C>: pallet_validator_collators::Config + pallet_session::Config,
{
	assert_listed_by_asset_hub::<C>();
	let para_id = C::para_id();
	let validators: Vec<AccountId> = [Sr25519Keyring::Alice, Sr25519Keyring::Bob]
		.into_iter()
		.map(|keyring| keyring.to_account_id())
		.collect();

	// GIVEN the default cap and the collators of `C`
	let (session_index, collators) = C::execute_with(|| {
		assert_eq!(MaxCollators::<RuntimeOf<C>>::get(), CollatorDraw::None);
		(
			pallet_session::Pallet::<RuntimeOf<C>>::current_index(),
			pallet_session::Pallet::<RuntimeOf<C>>::validators(),
		)
	});

	// WHEN governance has turned validator collation on and Asset Hub starts era 1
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
		// THEN it sends the set to `C`
		assert_expected_events!(
			AssetHub,
			vec![
				RuntimeEvent::ValidatorSetAnnouncer(
					pallet_validator_set_announcer::Event::AnnouncementSent { destination, era: 1 }
				) => { destination: *destination == para_id, },
			]
		);
	});

	// AND `C` stores it
	C::execute_with(|| {
		assert_eq!(
			ExternalValidatorSet::<RuntimeOf<C>>::get().map(|set| (set.era, set.validators.len())),
			Some((1, 2))
		);
	});
	// AND after the two forced rotations no validator is drawn and the same collators collate.
	// Every `execute_with` runs one block.
	C::execute_with(|| {});
	C::execute_with(|| {
		assert_eq!(
			DrawnCollators::<RuntimeOf<C>>::get().map(|drawn| (drawn.era, drawn.collators.len())),
			Some((1, 0))
		);
		assert_eq!(pallet_session::Pallet::<RuntimeOf<C>>::current_index(), session_index + 2);
		assert_eq!(pallet_session::Pallet::<RuntimeOf<C>>::validators(), collators);
	});
}

/// `C` caches the relay chain epoch randomness in the block after one with none cached. Asset Hub
/// runs it too, so it does not require `C` in `ValidatorCollatorChains`.
pub fn relay_epoch_randomness_is_cached_from_the_next_block<C>()
where
	C: Parachain,
	RuntimeOf<C>: pallet_validator_collators::Config,
{
	// GIVEN `C` has no cached relay chain epoch randomness
	C::execute_with(pallet_validator_collators::EpochRandomness::<RuntimeOf<C>>::kill);

	// WHEN the next block processes its relay chain state proof
	// THEN the pallet, wired as `OnSystemEvent`, caches the randomness, which is a zero value in
	// the emulator's relay state proof
	C::execute_with(|| {
		assert_eq!(
			pallet_validator_collators::EpochRandomness::<RuntimeOf<C>>::get(),
			Some([0; 32])
		)
	});
}

/// Blocks that validators author on `C` earn collation points on Asset Hub only after
/// governance sets the points per service of `C`.
pub fn blocks_earn_points_on_asset_hub_only_after_governance_sets_them<C>()
where
	C: Parachain<Network = PolkadotMockNet>,
	RuntimeOf<C>: pallet_validator_collators::Config + frame_system::Config<AccountId = AccountId>,
	OriginOf<C>: From<pallet_xcm::Origin>,
{
	assert_listed_by_asset_hub::<C>();
	let para_id = C::para_id();
	let asset_hub = C::sibling_location_of(AssetHub::para_id());
	let alice = Sr25519Keyring::Alice.to_account_id();
	let report_three_blocks_of_alice = || {
		C::execute_with(|| {
			for _ in 0..3 {
				<pallet_validator_collators::Pallet<RuntimeOf<C>> as pallet_authorship::EventHandler<
					_,
					_,
				>>::note_author(alice.clone());
			}
			// The emulator does not run `on_poll`.
			<pallet_validator_collators::Pallet<RuntimeOf<C>> as Hooks<_>>::on_poll(
				pallet_validator_collators::ReportPeriod::<RuntimeOf<C>>::get(),
				&mut WeightMeter::new(),
			);
		});
	};

	// GIVEN era 1 is active on Asset Hub with Alice exposed and no collation points of era 1
	activate_era_one_on_asset_hub_with(&alice);
	assert_eq!(collation_points_on_asset_hub(), vec![]);
	// AND `C` stores a set with Alice
	C::execute_with(|| {
		assert_ok!(pallet_validator_collators::Pallet::<RuntimeOf<C>>::set_validators(
			pallet_xcm::Origin::Xcm(asset_hub).into(),
			1,
			[alice.clone()].into_iter().collect::<BTreeSet<_>>().try_into().unwrap(),
		));
	});

	// WHEN `C` reports Alice's blocks with the default points per service
	report_three_blocks_of_alice();
	// THEN Asset Hub executes the report and credits nothing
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

	// WHEN governance sets 5 points per block of `C` and `C` reports again
	AssetHub::execute_with(|| {
		assert_ok!(pallet_staking_async_points_converter::Pallet::<AssetHubRuntime>::set_points_per_service(
			<AssetHub as Chain>::RuntimeOrigin::root(),
			para_id,
			ServiceKind::Collation,
			5,
		));
	});
	report_three_blocks_of_alice();
	// THEN Asset Hub credits Alice's blocks as collation points
	assert_eq!(collation_points_on_asset_hub(), vec![(alice, 15)]);
}

/// The largest report `C` sends decodes on Asset Hub as `report_authored_blocks`.
///
/// `encoded_report` is the encoded Asset Hub call that `C` sends to report a list of blocks. It
/// must be the one of the runtime of `C`, nothing checks it.
pub fn report_decodes_on_asset_hub<C: Parachain>(
	encoded_report: impl Fn(&[(AccountId, u32)]) -> Vec<u8>,
) {
	assert_listed_by_asset_hub::<C>();
	// GIVEN the largest call `C` sends to report blocks
	let blocks = full_report();
	let encoded = encoded_report(&blocks);
	// WHEN Asset Hub decodes it
	// THEN it is `report_authored_blocks` of `pallet-staking-async-points-converter` with the same
	// entries
	let expected: asset_hub_polkadot_runtime::RuntimeCall =
		pallet_staking_async_points_converter::Call::report_authored_blocks { blocks }.into();
	assert_eq!(
		asset_hub_polkadot_runtime::RuntimeCall::decode_all(&mut &encoded[..]),
		Ok(expected)
	);
}

/// The largest validator set Asset Hub sends decodes on `C` as `set_validators`.
pub fn validator_set_of_asset_hub_decodes<C>()
where
	C: Parachain,
	RuntimeOf<C>: pallet_validator_collators::Config + frame_system::Config<AccountId = AccountId>,
	CallOf<C>: From<pallet_validator_collators::Call<RuntimeOf<C>>>,
{
	assert_listed_by_asset_hub::<C>();
	// GIVEN the largest validator set Asset Hub sends
	let validators: Vec<AccountId> = full_report().into_iter().map(|(who, _)| who).collect();
	let encoded = ValidatorSetToSystemChains::encoded_call(7, &validators);
	// WHEN `C` decodes it
	// THEN it is `set_validators` of `pallet-validator-collators` with the same set
	let expected: CallOf<C> = pallet_validator_collators::Call::set_validators {
		era: 7,
		validators: validators.into_iter().collect::<BTreeSet<_>>().try_into().unwrap_or_else(
			|_| panic!("the largest set of Asset Hub fits `MaxValidators` of the chain"),
		),
	}
	.into();
	assert_eq!(CallOf::<C>::decode_all(&mut &encoded[..]), Ok(expected));
}

/// Asset Hub's `StakingAdmin` sets the cap of `C` over XCM, and `GeneralAdmin` does not.
pub fn asset_hub_staking_admin_sets_the_cap<C>()
where
	C: Parachain<Network = PolkadotMockNet>,
	RuntimeOf<C>: pallet_validator_collators::Config + pallet_message_queue::Config,
	CallOf<C>: From<pallet_validator_collators::Call<RuntimeOf<C>>>,
	EventOf<C>: TryInto<pallet_message_queue::Event<RuntimeOf<C>>>,
{
	assert_listed_by_asset_hub::<C>();
	let set_cap = |max| {
		CallOf::<C>::from(pallet_validator_collators::Call::set_max_collators { max }).encode()
	};
	let destination = AssetHub::sibling_location_of(C::para_id());
	// GIVEN the default cap
	C::execute_with(|| assert_eq!(MaxCollators::<RuntimeOf<C>>::get(), CollatorDraw::None));

	// WHEN Asset Hub's GeneralAdmin sends a cap
	send_transact_from_asset_hub(
		AssetHubOrigin::GeneralAdmin.into(),
		destination.clone(),
		set_cap(CollatorDraw::UpTo(1)),
	);
	// THEN `C` executes the message, `Transact` fails without failing it, and the cap stays
	C::execute_with(|| {
		assert!(events_of::<RuntimeOf<C>, pallet_message_queue::Event<RuntimeOf<C>>>()
			.iter()
			.any(|event| matches!(
				event,
				pallet_message_queue::Event::Processed { success: true, .. }
			)));
		assert_eq!(MaxCollators::<RuntimeOf<C>>::get(), CollatorDraw::None);
	});

	// WHEN Asset Hub's StakingAdmin, the track of the enabling referenda, sends a cap
	send_transact_from_asset_hub(
		AssetHubOrigin::StakingAdmin.into(),
		destination,
		set_cap(CollatorDraw::UpTo(3)),
	);
	// THEN `C` stores it
	C::execute_with(|| assert_eq!(MaxCollators::<RuntimeOf<C>>::get(), CollatorDraw::UpTo(3)));
}
