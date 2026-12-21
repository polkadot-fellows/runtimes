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

//! The kill switch on Asset Hub, driven from Collectives over XCM. The messages go through Asset
//! Hub's barrier and origin converter, like a real Fellowship or track referendum would.

use crate::*;
use asset_hub_polkadot_runtime::kill_switch::{
	KillSwitchGroup, BOT_LEVEL, CONFIRM_LEVEL, FELLOWSHIP_LEVEL, RESPONDERS_LEVEL,
};
use codec::Encode;
use collectives_polkadot_runtime::fellowship::pallet_fellowship_origins::Origin as FellowshipOrigin;
use frame_support::sp_runtime::traits::Dispatchable;
use pallet_kill_switch::{Level, Pauses, Target, TargetOf};
use polkadot_runtime_constants::xcm::body::KILL_SWITCH_INDEX;

type AhRuntime = <AssetHubPolkadot as Chain>::Runtime;
type AhCall = <AssetHubPolkadot as Chain>::RuntimeCall;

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

fn asset_hub() -> Location {
	Location::new(1, [Parachain(AssetHubPolkadot::para_id().into())])
}

/// The level of the pause of `AssetTransfers` on Asset Hub, if there is one.
fn paused_level() -> Option<Level> {
	AssetHubPolkadot::execute_with(|| Pauses::<AhRuntime>::get(transfers()).map(|p| p.level))
}

/// Sends `call` to Asset Hub with the Fellowship's voice, like a Fellows referendum would.
fn send_as_fellowship(call: AhCall) {
	send_as(FellowshipOrigin::Fellows, call)
}

/// Sends `call` to Asset Hub as `origin`, like a referendum on its track would once it passes.
fn send_as(origin: FellowshipOrigin, call: AhCall) {
	CollectivesPolkadot::execute_with(|| {
		type RuntimeCall = <CollectivesPolkadot as Chain>::RuntimeCall;
		type RuntimeOrigin = <CollectivesPolkadot as Chain>::RuntimeOrigin;
		type Runtime = <CollectivesPolkadot as Chain>::Runtime;

		let send = RuntimeCall::PolkadotXcm(pallet_xcm::Call::<Runtime>::send {
			dest: bx!(VersionedLocation::from(asset_hub())),
			message: bx!(VersionedXcm::from(Xcm(vec![
				UnpaidExecution { weight_limit: Unlimited, check_origin: None },
				transact(call),
			]))),
		});
		let origin: RuntimeOrigin = origin.into();
		assert_ok!(send.dispatch(origin));
	});
}

/// Sends `call` to Asset Hub from the kill switch body at any `level`, straight through the
/// router, for levels no track on Collectives has.
fn send_from_level(level: u128, call: AhCall) {
	CollectivesPolkadot::execute_with(|| {
		let track = [
			Plurality { id: BodyId::Index(KILL_SWITCH_INDEX), part: BodyPart::Voice },
			GeneralIndex(level),
		];
		let message = Xcm(vec![
			DescendOrigin(track.into()),
			UnpaidExecution { weight_limit: Unlimited, check_origin: None },
			transact(call),
		]);
		assert_ok!(send_xcm::<collectives_polkadot_runtime::xcm_config::XcmRouter>(
			asset_hub(),
			message
		));
	});
}

#[test]
fn fellowship_pauses_and_lifts_over_xcm() {
	send_as_fellowship(pause());
	AssetHubPolkadot::execute_with(|| {
		type RuntimeEvent = <AssetHubPolkadot as Chain>::RuntimeEvent;
		assert_expected_events!(
			AssetHubPolkadot,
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
	AssetHubPolkadot::execute_with(|| {
		type RuntimeEvent = <AssetHubPolkadot as Chain>::RuntimeEvent;
		assert_expected_events!(
			AssetHubPolkadot,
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
	AssetHubPolkadot::execute_with(|| {
		type RuntimeEvent = <AssetHubPolkadot as Chain>::RuntimeEvent;
		assert_expected_events!(
			AssetHubPolkadot,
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
}
