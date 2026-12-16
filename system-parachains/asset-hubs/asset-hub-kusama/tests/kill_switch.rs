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

//! Runtime tests for the kill switch and the tx-pause instance behind it.
//!
//! Same as on Asset Hub Polkadot, except for where the origins come from: the tracks are the
//! Polkadot Fellowship's on Polkadot Collectives, over the bridge, and the Fellowship level takes
//! both the Kusama Fellowship and the Polkadot one.

use asset_hub_kusama_runtime::{
	dynamic_params::kill_switch::{
		BotPauseDuration, Cooldown, FastPauseDuration, FellowshipPauseDuration, WidePauseDuration,
	},
	kill_switch::{
		KillSwitchGroup, BOT_LEVEL, CONFIRM_LEVEL, FELLOWSHIP_LEVEL, RESPONDERS_LEVEL, ROOT_LEVEL,
		TRACK_LEVELS,
	},
	xcm_config::{KillSwitchTracks, WaivedLocations, XcmConfig},
	AllPalletsWithoutSystem, KillSwitch, Runtime, RuntimeCall, RuntimeOrigin, SessionKeys, TxPause,
};
use asset_test_utils::{ExtBuilder, RuntimeHelper};
use cumulus_pallet_parachain_system::RelaychainDataProvider;
use cumulus_primitives_core::relay_chain::AuthorityDiscoveryId;
use frame_support::{
	assert_noop, assert_ok,
	traits::{Contains, Get, Hooks},
	weights::{Weight, WeightMeter},
};
use pallet_kill_switch::{Error, Level, Pauses, Target, TargetOf};
use parachains_common::{AccountId, AuraId};
use sp_runtime::{
	traits::{BlockNumberProvider, Dispatchable},
	DispatchError,
};
use system_parachains_constants::kusama::currency::UNITS;
use xcm::latest::prelude::*;

const ALICE: [u8; 32] = [1u8; 32];
const BOB: [u8; 32] = [2u8; 32];

/// Polkadot Collectives. Spelled out rather than taken from the constants, so a wrong constant
/// fails here.
const POLKADOT_COLLECTIVES: u32 = 1001;
/// The kill switch body, `KILL_SWITCH_INDEX` in the Polkadot and the Kusama constants.
const KILL_SWITCH_BODY: u32 = 4;

type TestRuntimeHelper = RuntimeHelper<Runtime, AllPalletsWithoutSystem>;

fn test_ext() -> sp_io::TestExternalities {
	let mut ext = ExtBuilder::<Runtime>::default()
		.with_tracing()
		.with_collators(vec![AccountId::from(ALICE)])
		.with_session_keys(vec![(
			AccountId::from(ALICE),
			AccountId::from(ALICE),
			SessionKeys {
				aura: AuraId::from(sp_core::sr25519::Public::from_raw(ALICE)),
				authority_discovery: AuthorityDiscoveryId::from(
					sp_core::sr25519::Public::from_raw(ALICE),
				),
			},
		)])
		.build();
	ext.execute_with(|| set_relay_block(1));
	ext
}

fn set_relay_block(n: u32) {
	RelaychainDataProvider::<Runtime>::set_block_number(n);
}

fn relay_block() -> u32 {
	RelaychainDataProvider::<Runtime>::current_block_number()
}

/// Runs the kill switch's hook once, like a new block would.
fn run_hook() {
	KillSwitch::on_poll(1, &mut WeightMeter::new());
}

fn asset_transfer() -> RuntimeCall {
	RuntimeCall::Assets(pallet_assets::Call::transfer {
		id: 1u32.into(),
		target: AccountId::from(BOB).into(),
		amount: 1,
	})
}

fn balance_transfer() -> RuntimeCall {
	RuntimeCall::Balances(pallet_balances::Call::transfer_allow_death {
		dest: AccountId::from(BOB).into(),
		value: UNITS,
	})
}

/// Whether the call filter stops `call` from Alice.
fn is_filtered(call: RuntimeCall) -> bool {
	match call.dispatch(TestRuntimeHelper::origin_of(AccountId::from(ALICE))) {
		Ok(_) => false,
		Err(e) => e.error == frame_system::Error::<Runtime>::CallFiltered.into(),
	}
}

/// Where a kill switch track on Polkadot Collectives sends from, as seen from Asset Hub Kusama.
fn track_location(level: u128) -> Location {
	Location::new(
		2,
		[
			GlobalConsensus(NetworkId::Polkadot),
			Parachain(POLKADOT_COLLECTIVES),
			Plurality { id: BodyId::Index(KILL_SWITCH_BODY), part: BodyPart::Voice },
			GeneralIndex(level),
		],
	)
}

/// A kill switch track of the Polkadot Fellowship, over the bridge.
fn track(level: Level) -> RuntimeOrigin {
	pallet_xcm::Origin::Xcm(track_location(level.into())).into()
}

/// Where a kill switch track of the Kusama Fellowship on the relay chain sends from.
fn kusama_track_location(level: u128) -> Location {
	Location::new(
		1,
		[
			Plurality { id: BodyId::Index(KILL_SWITCH_BODY), part: BodyPart::Voice },
			GeneralIndex(level),
		],
	)
}

/// A kill switch track of the Kusama Fellowship.
fn kusama_track(level: Level) -> RuntimeOrigin {
	pallet_xcm::Origin::Xcm(kusama_track_location(level.into())).into()
}

/// The Kusama Fellowship's voice, from the relay chain.
fn fellowship() -> RuntimeOrigin {
	let voice = Location::new(1, [Plurality { id: BodyId::Technical, part: BodyPart::Voice }]);
	pallet_xcm::Origin::Xcm(voice).into()
}

/// The Polkadot Fellowship's voice, over the bridge.
fn polkadot_fellowship() -> RuntimeOrigin {
	let voice = Location::new(
		2,
		[
			GlobalConsensus(NetworkId::Polkadot),
			Parachain(POLKADOT_COLLECTIVES),
			Plurality { id: BodyId::Technical, part: BodyPart::Voice },
			GeneralIndex(3),
		],
	);
	pallet_xcm::Origin::Xcm(voice).into()
}

fn root() -> RuntimeOrigin {
	TestRuntimeHelper::root_origin()
}

fn group(group: KillSwitchGroup) -> TargetOf<Runtime> {
	Target::Group(group)
}

fn transfers() -> TargetOf<Runtime> {
	group(KillSwitchGroup::AssetTransfers)
}

fn single_call(pallet: &str, call: &str) -> TargetOf<Runtime> {
	Target::Call((
		pallet.as_bytes().to_vec().try_into().unwrap(),
		call.as_bytes().to_vec().try_into().unwrap(),
	))
}

/// The level and end of the pause of `target`.
fn pause_of(target: TargetOf<Runtime>) -> Option<(Level, Option<u32>)> {
	Pauses::<Runtime>::get(target).map(|pause| (pause.level, pause.until))
}

#[test]
fn bots_pause_for_an_hour() {
	test_ext().execute_with(|| {
		assert!(!is_filtered(asset_transfer()));

		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), transfers()));

		assert!(is_filtered(asset_transfer()));
		// Pool LP tokens too.
		let lp_transfer = RuntimeCall::PoolAssets(pallet_assets::Call::transfer {
			id: 0,
			target: AccountId::from(BOB).into(),
			amount: 1,
		});
		assert!(is_filtered(lp_transfer));
		// Wrapping it doesn't help.
		let batch =
			RuntimeCall::Utility(pallet_utility::Call::batch_all { calls: vec![asset_transfer()] });
		assert!(is_filtered(batch));
		// Other calls still go through.
		assert!(!is_filtered(balance_transfer()));

		let hour = kusama_runtime_constants::time::HOURS;
		assert_eq!(BotPauseDuration::get(), hour);
		assert_eq!(pause_of(transfers()), Some((BOT_LEVEL, Some(1 + hour))));
	});
}

#[test]
fn every_level_raises_the_pause_once() {
	test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), transfers()));

		set_relay_block(10);
		assert_ok!(KillSwitch::pause(track(RESPONDERS_LEVEL), transfers()));
		assert_eq!(
			pause_of(transfers()),
			Some((RESPONDERS_LEVEL, Some(10 + FastPauseDuration::get())))
		);
		assert_noop!(
			KillSwitch::pause(track(BOT_LEVEL), transfers()),
			Error::<Runtime>::AlreadyPaused
		);
		assert_noop!(
			KillSwitch::pause(track(RESPONDERS_LEVEL), transfers()),
			Error::<Runtime>::AlreadyPaused
		);

		set_relay_block(20);
		assert_ok!(KillSwitch::pause(track(CONFIRM_LEVEL), transfers()));
		assert_eq!(
			pause_of(transfers()),
			Some((CONFIRM_LEVEL, Some(20 + WidePauseDuration::get())))
		);
		assert_noop!(
			KillSwitch::pause(track(CONFIRM_LEVEL), transfers()),
			Error::<Runtime>::AlreadyPaused
		);

		set_relay_block(30);
		assert_ok!(KillSwitch::pause(fellowship(), transfers()));
		assert_eq!(
			pause_of(transfers()),
			Some((FELLOWSHIP_LEVEL, Some(30 + FellowshipPauseDuration::get())))
		);
		// The Fellowship can renew its own, for a fix that takes longer than a week.
		set_relay_block(40);
		assert_ok!(KillSwitch::pause(fellowship(), transfers()));
		assert_eq!(
			pause_of(transfers()),
			Some((FELLOWSHIP_LEVEL, Some(40 + FellowshipPauseDuration::get())))
		);

		assert_ok!(KillSwitch::pause(root(), transfers()));
		assert_eq!(pause_of(transfers()), Some((ROOT_LEVEL, None)));
	});
}

#[test]
fn both_fellowships_speak_for_the_fellowship_level() {
	test_ext().execute_with(|| {
		// The Polkadot Fellowship over the bridge.
		assert_ok!(KillSwitch::pause(polkadot_fellowship(), transfers()));
		assert_eq!(
			pause_of(transfers()),
			Some((FELLOWSHIP_LEVEL, Some(1 + FellowshipPauseDuration::get())))
		);
		// The Kusama Fellowship is the same level, so it can lift it and renew it.
		assert_ok!(KillSwitch::unpause(fellowship(), transfers()));
		assert!(!is_filtered(asset_transfer()));
		assert_ok!(KillSwitch::pause(fellowship(), transfers()));
		assert_ok!(KillSwitch::unpause(polkadot_fellowship(), transfers()));
	});
}

#[test]
fn the_kusama_fellowship_works_without_the_bridge() {
	test_ext().execute_with(|| {
		// The bridged tracks never got through: the Kusama Fellowship pauses on its own.
		assert_ok!(KillSwitch::pause(fellowship(), transfers()));
		assert!(is_filtered(asset_transfer()));
		assert_ok!(KillSwitch::unpause(fellowship(), transfers()));
		assert!(!is_filtered(asset_transfer()));
	});
}

#[test]
fn tracks_can_pause_single_calls() {
	test_ext().execute_with(|| {
		// As targeted as possible: just the one call, out of a group.
		assert_ok!(KillSwitch::pause(kusama_track(BOT_LEVEL), single_call("Assets", "transfer")));
		assert!(is_filtered(asset_transfer()));
		assert!(!is_filtered(balance_transfer()));

		// Also a call that's in no group, so an incident outside the groups can be paused too, by
		// either Fellowship's tracks.
		for (level, calls) in [
			(BOT_LEVEL, [("Staking", "cancel_deferred_slash"), ("Recovery", "create_recovery")]),
			(RESPONDERS_LEVEL, [("Treasury", "spend"), ("Society", "bid")]),
			(CONFIRM_LEVEL, [("Balances", "transfer_allow_death"), ("Bounties", "propose_bounty")]),
		] {
			for (origin, (pallet, call)) in
				[track(level), kusama_track(level)].into_iter().zip(calls)
			{
				assert_ok!(KillSwitch::pause(origin, single_call(pallet, call)));
				assert_eq!(
					pause_of(single_call(pallet, call)).map(|(level, _)| level),
					Some(level)
				);
			}
		}

		// But not a call whose group the Fellowship just lifted.
		assert_ok!(KillSwitch::pause(track(RESPONDERS_LEVEL), group(KillSwitchGroup::Swaps)));
		assert_ok!(KillSwitch::unpause(fellowship(), group(KillSwitchGroup::Swaps)));
		assert_noop!(
			KillSwitch::pause(
				track(BOT_LEVEL),
				single_call("AssetConversion", "swap_exact_tokens_for_tokens")
			),
			Error::<Runtime>::CoolingDown
		);
	});
}

#[test]
fn whichever_fellowship_is_first_pauses() {
	test_ext().execute_with(|| {
		// The Kusama bots are first, the Polkadot bots then find it paused.
		assert_ok!(KillSwitch::pause(kusama_track(BOT_LEVEL), transfers()));
		let until = relay_block() + BotPauseDuration::get();
		assert_eq!(pause_of(transfers()), Some((BOT_LEVEL, Some(until))));
		assert_noop!(
			KillSwitch::pause(track(BOT_LEVEL), transfers()),
			Error::<Runtime>::AlreadyPaused
		);

		// Either Fellowship's responders raise it, and the other's then find it paused.
		set_relay_block(10);
		assert_ok!(KillSwitch::pause(track(RESPONDERS_LEVEL), transfers()));
		assert_noop!(
			KillSwitch::pause(kusama_track(RESPONDERS_LEVEL), transfers()),
			Error::<Runtime>::AlreadyPaused
		);
		set_relay_block(20);
		assert_ok!(KillSwitch::pause(kusama_track(CONFIRM_LEVEL), transfers()));
		assert_eq!(
			pause_of(transfers()),
			Some((CONFIRM_LEVEL, Some(20 + WidePauseDuration::get())))
		);

		// A level cools down for both: it's the level, not who used it.
		assert_ok!(KillSwitch::unpause(fellowship(), transfers()));
		for level in TRACK_LEVELS {
			for origin in [track(level), kusama_track(level)] {
				assert_noop!(KillSwitch::pause(origin, transfers()), Error::<Runtime>::CoolingDown);
			}
		}
	});
}

#[test]
fn the_kusama_tracks_work_without_the_bridge() {
	test_ext().execute_with(|| {
		for (level, target) in TRACK_LEVELS.into_iter().zip([
			group(KillSwitchGroup::Swaps),
			group(KillSwitchGroup::XcmTransfers),
			group(KillSwitchGroup::Staking),
		]) {
			assert_ok!(KillSwitch::pause(kusama_track(level), target.clone()));
			assert_eq!(pause_of(target).map(|(l, _)| l), Some(level));
		}
	});
}

#[test]
fn only_the_fellowship_and_root_lift_pauses() {
	test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(track(CONFIRM_LEVEL), transfers()));
		for origin in [
			track(BOT_LEVEL),
			track(RESPONDERS_LEVEL),
			track(CONFIRM_LEVEL),
			TestRuntimeHelper::origin_of(AccountId::from(ALICE)),
		] {
			assert_noop!(KillSwitch::unpause(origin, transfers()), DispatchError::BadOrigin);
		}
		assert_ok!(KillSwitch::unpause(fellowship(), transfers()));
		assert!(!is_filtered(asset_transfer()));
		// The bots and the fast tracks can't pause it again against that.
		for level in [BOT_LEVEL, RESPONDERS_LEVEL, CONFIRM_LEVEL] {
			assert_noop!(
				KillSwitch::pause(track(level), transfers()),
				Error::<Runtime>::CoolingDown
			);
		}

		// Not one Root started.
		assert_ok!(KillSwitch::pause(root(), transfers()));
		assert_noop!(KillSwitch::unpause(fellowship(), transfers()), Error::<Runtime>::LevelTooLow);
		assert_ok!(KillSwitch::unpause(root(), transfers()));
	});
}

#[test]
fn a_pause_that_runs_out_cools_down() {
	test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), transfers()));
		assert_ok!(KillSwitch::pause(track(RESPONDERS_LEVEL), transfers()));
		let until = pause_of(transfers()).unwrap().1.unwrap();

		set_relay_block(until);
		run_hook();
		assert!(!is_filtered(asset_transfer()));

		// Neither the bots nor the first track can start over.
		for level in [BOT_LEVEL, RESPONDERS_LEVEL] {
			assert_noop!(
				KillSwitch::pause(track(level), transfers()),
				Error::<Runtime>::CoolingDown
			);
		}
		// The next track up can.
		assert_ok!(KillSwitch::pause(track(CONFIRM_LEVEL), transfers()));
		assert_ok!(KillSwitch::unpause(fellowship(), transfers()));

		// After the cooldown, the bots can again.
		set_relay_block(until + Cooldown::get());
		assert_eq!(relay_block(), until + 7 * kusama_runtime_constants::time::DAYS);
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), transfers()));
	});
}

#[test]
fn only_the_three_tracks_of_each_fellowship_are_tracks() {
	test_ext().execute_with(|| {
		for level in TRACK_LEVELS {
			assert_eq!(KillSwitchTracks::level(&track_location(level.into())), Some(level));
			assert_eq!(KillSwitchTracks::level(&kusama_track_location(level.into())), Some(level));
		}
		// Not a level the tracks have.
		for level in [0, 4, 255, 256] {
			for location in [track_location(level), kusama_track_location(level)] {
				assert_eq!(KillSwitchTracks::level(&location), None);
				assert_noop!(
					KillSwitch::pause(pallet_xcm::Origin::Xcm(location).into(), transfers()),
					DispatchError::BadOrigin
				);
			}
		}
		let body = Plurality { id: BodyId::Index(KILL_SWITCH_BODY), part: BodyPart::Voice };
		// The Polkadot location but local: on Kusama, para 1001 isn't Polkadot Collectives.
		let local = Location::new(1, [Parachain(POLKADOT_COLLECTIVES), body, GeneralIndex(1)]);
		// The Kusama tracks from anywhere but the relay chain, or another relay body.
		let kusama_para = Location::new(1, [Parachain(1001), body, GeneralIndex(1)]);
		let kusama_here = Location::new(0, [body, GeneralIndex(1)]);
		let kusama_other_body = Location::new(
			1,
			[Plurality { id: BodyId::Index(1), part: BodyPart::Voice }, GeneralIndex(1)],
		);
		let kusama_no_level = Location::new(1, [body]);
		// The same body on another Polkadot chain, on another network, or without a level.
		let elsewhere = Location::new(
			2,
			[GlobalConsensus(NetworkId::Polkadot), Parachain(2000), body, GeneralIndex(1)],
		);
		let other_network = Location::new(
			2,
			[
				GlobalConsensus(NetworkId::Kusama),
				Parachain(POLKADOT_COLLECTIVES),
				body,
				GeneralIndex(1),
			],
		);
		let no_level = Location::new(
			2,
			[GlobalConsensus(NetworkId::Polkadot), Parachain(POLKADOT_COLLECTIVES), body],
		);
		for location in [
			local,
			elsewhere,
			other_network,
			no_level,
			kusama_para,
			kusama_here,
			kusama_other_body,
			kusama_no_level,
		] {
			assert!(!KillSwitchTracks::contains(&location), "{location:?}");
			assert_noop!(
				KillSwitch::pause(pallet_xcm::Origin::Xcm(location).into(), transfers()),
				DispatchError::BadOrigin
			);
		}
		// A low Polkadot Fellowship rank isn't a track, nor the Fellowship.
		let rank_one = Location::new(
			2,
			[
				GlobalConsensus(NetworkId::Polkadot),
				Parachain(POLKADOT_COLLECTIVES),
				Plurality { id: BodyId::Technical, part: BodyPart::Voice },
				GeneralIndex(1),
			],
		);
		assert!(!KillSwitchTracks::contains(&rank_one));
		assert_noop!(
			KillSwitch::pause(pallet_xcm::Origin::Xcm(rank_one).into(), transfers()),
			DispatchError::BadOrigin
		);
	});
}

#[test]
fn tracks_dont_pay_for_xcm() {
	test_ext().execute_with(|| {
		for level in TRACK_LEVELS {
			assert!(WaivedLocations::contains(&track_location(level.into())));
			assert!(WaivedLocations::contains(&kusama_track_location(level.into())));
		}
		assert!(!WaivedLocations::contains(&track_location(4)));
		assert!(!WaivedLocations::contains(&kusama_track_location(4)));
	});
}

#[test]
fn xcm_transact_respects_pauses() {
	test_ext().execute_with(|| {
		type SafeCallFilter = <XcmConfig as xcm_executor::Config>::SafeCallFilter;
		assert!(SafeCallFilter::contains(&asset_transfer()));

		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), transfers()));

		assert!(!SafeCallFilter::contains(&asset_transfer()));
		assert!(SafeCallFilter::contains(&balance_transfer()));
	});
}

/// Executes `pause(transfers())` as an XCM from `origin`, which first descends into `descend`.
fn pause_by_xcm(origin: Location, descend: impl Into<Junctions>) -> Outcome {
	use codec::Encode;
	let pause =
		RuntimeCall::KillSwitch(pallet_kill_switch::Call::pause { target: transfers() }).encode();
	let message = Xcm::<RuntimeCall>(vec![
		DescendOrigin(descend.into()),
		UnpaidExecution { weight_limit: Unlimited, check_origin: None },
		Transact { origin_kind: OriginKind::Xcm, call: pause.into(), fallback_max_weight: None },
		ExpectTransactStatus(MaybeErrorCode::Success),
	]);
	let mut id = [0u8; 32];
	xcm_executor::XcmExecutor::<XcmConfig>::prepare_and_execute(
		origin,
		message,
		&mut id,
		Weight::MAX,
		Weight::zero(),
	)
}

#[test]
fn only_the_relay_chain_speaks_as_its_tracks() {
	test_ext().execute_with(|| {
		let track_junctions = |level: u128| {
			[
				Plurality { id: BodyId::Index(KILL_SWITCH_BODY), part: BodyPart::Voice },
				GeneralIndex(level),
			]
		};
		// Descending into a track from anywhere below the relay chain gives another location,
		// which the barrier doesn't let in unpaid.
		for origin in [
			Location::new(1, [Parachain(2000)]),
			Location::new(1, [Parachain(POLKADOT_COLLECTIVES)]),
			Location::new(1, [AccountId32 { network: None, id: ALICE }]),
			Location::new(2, [GlobalConsensus(NetworkId::Polkadot), Parachain(1000)]),
		] {
			let outcome = pause_by_xcm(origin.clone(), track_junctions(BOT_LEVEL.into()));
			assert_eq!(
				outcome.clone().ensure_complete().map_err(|e| e.error),
				Err(XcmError::Barrier),
				"{origin:?}: {outcome:?}"
			);
		}
		assert_eq!(pause_of(transfers()), None);

		// The relay chain itself does, which only its tracks' origins can make it do.
		assert_ok!(
			pause_by_xcm(Location::parent(), track_junctions(BOT_LEVEL.into())).ensure_complete()
		);
		assert_eq!(pause_of(transfers()).map(|(level, _)| level), Some(BOT_LEVEL));
	});
}

#[test]
fn only_the_kill_switch_drives_tx_pause() {
	test_ext().execute_with(|| {
		let name = (
			b"Balances".to_vec().try_into().unwrap(),
			b"transfer_allow_death".to_vec().try_into().unwrap(),
		);
		assert_noop!(TxPause::pause(root(), name), DispatchError::BadOrigin);
	});
}

#[test]
fn lists_every_group() {
	test_ext().execute_with(|| {
		let groups = KillSwitch::pause_groups();
		assert_eq!(groups.len(), 4);
		assert!(groups.iter().all(|info| !info.calls.is_empty()));
	});
}

#[test]
fn groups_encode_like_on_asset_hub_polkadot() {
	use codec::Encode;
	// So a bot builds the same group on both Asset Hubs.
	assert_eq!(KillSwitchGroup::Swaps.encode(), vec![1]);
	assert_eq!(KillSwitchGroup::AssetTransfers.encode(), vec![2]);
	assert_eq!(KillSwitchGroup::XcmTransfers.encode(), vec![3]);
	assert_eq!(KillSwitchGroup::Staking.encode(), vec![5]);
}

/// Whether tx-pause has `pallet::call` paused.
fn tx_paused(pallet: &str, call: &str) -> bool {
	let Target::Call(name) = single_call(pallet, call) else {
		unreachable!("single_call always builds a Target::Call")
	};
	pallet_tx_pause::PausedCalls::<Runtime>::contains_key(name)
}

#[test]
fn groups_cover_swaps_and_aliases() {
	test_ext().execute_with(|| {
		// `ExchangeAsset` swaps through the pools.
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), group(KillSwitchGroup::Swaps)));
		assert!(tx_paused("AssetConversion", "swap_exact_tokens_for_tokens"));
		assert!(tx_paused("PolkadotXcm", "execute"));
		assert!(!tx_paused("PolkadotXcm", "add_authorized_alias"));

		// A new alias could move assets in from another chain.
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), transfers()));
		assert!(tx_paused("PolkadotXcm", "add_authorized_alias"));
		assert_ok!(KillSwitch::unpause(fellowship(), transfers()));
		assert!(!tx_paused("PolkadotXcm", "add_authorized_alias"));
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), group(KillSwitchGroup::XcmTransfers)));
		assert!(tx_paused("PolkadotXcm", "add_authorized_alias"));
	});
}

#[test]
fn staking_group_covers_rewards_and_stake() {
	test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), group(KillSwitchGroup::Staking)));
		for (pallet, call) in [
			("Staking", "payout_stakers"),
			("Staking", "withdraw_unbonded"),
			// Pools pay out pending rewards before these, so they'd be a way around the pause.
			("NominationPools", "claim_payout"),
			("NominationPools", "bond_extra"),
			("NominationPools", "unbond"),
		] {
			assert!(tx_paused(pallet, call), "{pallet}::{call}");
		}
		// Slashes still go through.
		assert!(!tx_paused("Staking", "apply_slash"));
		assert!(!tx_paused("NominationPools", "apply_slash"));
	});
}

#[test]
fn apply_slash_is_never_paused() {
	test_ext().execute_with(|| {
		for pallet in ["Staking", "NominationPools"] {
			assert_noop!(
				KillSwitch::pause(root(), single_call(pallet, "apply_slash")),
				Error::<Runtime>::NotPausable
			);
		}
		// The rest of the pallets still can be.
		assert_ok!(KillSwitch::pause(root(), single_call("Staking", "payout_stakers")));
	});
}

#[test]
fn claims_are_never_paused() {
	use frame_support::traits::GetCallMetadata;
	test_ext().execute_with(|| {
		// They come in as unsigned transactions, a paused one would still get into blocks for free.
		let call = RuntimeCall::get_call_names("Claims")[0];
		assert_noop!(
			KillSwitch::pause(fellowship(), single_call("Claims", call)),
			Error::<Runtime>::NotPausable
		);
	});
}

#[test]
fn fellowship_clears_a_cooldown_after_a_false_positive() {
	test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(track(CONFIRM_LEVEL), transfers()));
		assert_ok!(KillSwitch::unpause(fellowship(), transfers()));
		assert_noop!(
			KillSwitch::pause(track(BOT_LEVEL), transfers()),
			Error::<Runtime>::CoolingDown
		);

		// The tracks can't clear it, the Fellowship can.
		assert_noop!(
			KillSwitch::clear_cooldown(track(CONFIRM_LEVEL), transfers()),
			DispatchError::BadOrigin
		);
		assert_ok!(KillSwitch::clear_cooldown(fellowship(), transfers()));
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), transfers()));
	});
}

#[test]
fn only_root_sets_the_durations() {
	use asset_hub_kusama_runtime::{dynamic_params::kill_switch, Parameters, RuntimeParameters};
	test_ext().execute_with(|| {
		// Turn the first fast track off.
		let param = RuntimeParameters::KillSwitch(kill_switch::Parameters::FastPauseDuration(
			kill_switch::FastPauseDuration,
			Some(0),
		));
		for origin in [fellowship(), polkadot_fellowship(), track(CONFIRM_LEVEL)] {
			assert_noop!(
				Parameters::set_parameter(origin, param.clone()),
				DispatchError::BadOrigin
			);
		}
		assert_ok!(Parameters::set_parameter(root(), param));

		// A level with no duration is turned off: its origin is refused.
		assert_noop!(
			KillSwitch::pause(track(RESPONDERS_LEVEL), transfers()),
			DispatchError::BadOrigin
		);
		assert_ok!(KillSwitch::pause(track(CONFIRM_LEVEL), transfers()));
	});
}
