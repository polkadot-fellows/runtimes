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

//! The Kusama Fellowship's kill switch tracks on the relay chain pausing on Asset Hub Kusama over
//! XCM, through Asset Hub's barrier and origin converter, like a real Fellowship or track
//! referendum would.

use crate::*;
use asset_hub_kusama_runtime::kill_switch::{
	KillSwitchGroup, BOT_LEVEL, CONFIRM_LEVEL, FELLOWSHIP_LEVEL, RESPONDERS_LEVEL,
};
use kusama_runtime::governance::Origin as FellowshipOrigin;
use kusama_runtime_constants::xcm::body::KILL_SWITCH_INDEX;
use pallet_kill_switch::{Level, Pauses, Target, TargetOf};

type AhRuntime = <AssetHubKusama as Chain>::Runtime;
type AhCall = <AssetHubKusama as Chain>::RuntimeCall;
type KusamaOrigin = <Kusama as Chain>::RuntimeOrigin;

fn transfers() -> TargetOf<AhRuntime> {
	Target::Group(KillSwitchGroup::AssetTransfers)
}

fn pause() -> AhCall {
	AhCall::KillSwitch(pallet_kill_switch::Call::pause { target: transfers() })
}

fn unpause() -> AhCall {
	AhCall::KillSwitch(pallet_kill_switch::Call::unpause { target: transfers() })
}

fn transact(call: AhCall) -> Instruction<()> {
	Transact { origin_kind: OriginKind::Xcm, fallback_max_weight: None, call: call.encode().into() }
}

/// The level of the pause of `AssetTransfers` on Asset Hub, if there is one.
fn paused_level() -> Option<Level> {
	AssetHubKusama::execute_with(|| Pauses::<AhRuntime>::get(transfers()).map(|p| p.level))
}

/// Sends `call` to Asset Hub with the Fellowship's voice, like a Fellows referendum would.
fn send_as_fellowship(call: AhCall) {
	send_as(FellowshipOrigin::Fellows, call)
}

/// Sends `call` to Asset Hub as `origin`, like a referendum on its track would once it passes.
fn send_as(origin: FellowshipOrigin, call: AhCall) {
	let message =
		Xcm(vec![UnpaidExecution { weight_limit: Unlimited, check_origin: None }, transact(call)]);
	send(kusama_runtime::OriginCaller::Origins(origin).into(), message);
}

/// Sends `call` to Asset Hub from the kill switch body at any `level`, as Root with the origin
/// descended to it, for levels no track on the relay chain has.
fn send_from_level(level: u128, call: AhCall) {
	let track = [
		Plurality { id: BodyId::Index(KILL_SWITCH_INDEX), part: BodyPart::Voice },
		GeneralIndex(level),
	];
	let message = Xcm(vec![
		DescendOrigin(track.into()),
		UnpaidExecution { weight_limit: Unlimited, check_origin: None },
		transact(call),
	]);
	send(KusamaOrigin::root(), message);
}

/// `XcmPallet::send` to Asset Hub. As a `RuntimeCall`, so it goes through the relay chain's call
/// filter like an enacted referendum's call does.
fn send(origin: KusamaOrigin, message: Xcm<()>) {
	Kusama::execute_with(|| {
		type RuntimeCall = <Kusama as Chain>::RuntimeCall;

		Dmp::make_parachain_reachable(AssetHubKusama::para_id());
		let send = RuntimeCall::XcmPallet(pallet_xcm::Call::send {
			dest: bx!(VersionedLocation::from(
				Kusama::child_location_of(AssetHubKusama::para_id())
			)),
			message: bx!(VersionedXcm::from(message)),
		});
		assert_ok!(send.dispatch(origin));
	});
}

#[test]
fn fellowship_pauses_and_lifts_over_xcm() {
	send_as_fellowship(pause());
	AssetHubKusama::execute_with(|| {
		type RuntimeEvent = <AssetHubKusama as Chain>::RuntimeEvent;
		assert_expected_events!(
			AssetHubKusama,
			vec![
				RuntimeEvent::KillSwitch(pallet_kill_switch::Event::Paused { level, .. }) => {
					level: *level == FELLOWSHIP_LEVEL,
				},
				RuntimeEvent::MessageQueue(pallet_message_queue::Event::Processed { success: true, .. }) => {},
			]
		);
	});
	assert_eq!(paused_level(), Some(FELLOWSHIP_LEVEL));

	send_as_fellowship(unpause());
	AssetHubKusama::execute_with(|| {
		type RuntimeEvent = <AssetHubKusama as Chain>::RuntimeEvent;
		assert_expected_events!(
			AssetHubKusama,
			vec![
				RuntimeEvent::KillSwitch(pallet_kill_switch::Event::Unpaused { level, .. }) => {
					level: *level == FELLOWSHIP_LEVEL,
				},
			]
		);
	});
	assert_eq!(paused_level(), None);
}

#[test]
fn bot_track_pauses_but_cannot_lift_over_xcm() {
	send_as(FellowshipOrigin::KillSwitchBots, pause());
	AssetHubKusama::execute_with(|| {
		type RuntimeEvent = <AssetHubKusama as Chain>::RuntimeEvent;
		assert_expected_events!(
			AssetHubKusama,
			vec![
				RuntimeEvent::KillSwitch(pallet_kill_switch::Event::Paused { level, .. }) => {
					level: *level == BOT_LEVEL,
				},
				RuntimeEvent::MessageQueue(pallet_message_queue::Event::Processed { success: true, .. }) => {},
			]
		);
	});
	assert_eq!(paused_level(), Some(BOT_LEVEL));

	// The tracks can only pause, the call fails and the pause stays.
	send_as(FellowshipOrigin::KillSwitchBots, unpause());
	assert_eq!(paused_level(), Some(BOT_LEVEL));
}

#[test]
fn each_track_raises_the_pause_over_xcm() {
	send_as(FellowshipOrigin::KillSwitchBots, pause());
	assert_eq!(paused_level(), Some(BOT_LEVEL));
	send_as(FellowshipOrigin::KillSwitchResponders, pause());
	assert_eq!(paused_level(), Some(RESPONDERS_LEVEL));
	send_as(FellowshipOrigin::KillSwitchConfirm, pause());
	assert_eq!(paused_level(), Some(CONFIRM_LEVEL));
	send_as_fellowship(pause());
	assert_eq!(paused_level(), Some(FELLOWSHIP_LEVEL));
}

#[test]
fn only_real_track_levels_get_through() {
	// The same body with a level that isn't a track gets no free execution and no origin.
	send_from_level(4, pause());
	assert_eq!(paused_level(), None);
	// The same way in with a track's level does pause, so it's the level that's turned away.
	send_from_level(BOT_LEVEL.into(), pause());
	assert_eq!(paused_level(), Some(BOT_LEVEL));
}
