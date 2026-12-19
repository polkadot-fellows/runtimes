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

//! The Polkadot Fellowship's kill switch tracks pausing on Kusama Asset Hub over the bridge.

use crate::tests::*;
use asset_hub_kusama_runtime::{
	kill_switch::{KillSwitchGroup, BOT_LEVEL},
	Runtime as AhkRuntime,
};
use collectives_polkadot_runtime::{fellowship::pallet_fellowship_origins::Origin, OriginCaller};
use frame_support::BoundedVec;
use pallet_kill_switch::{Pauses, Target, TargetOf};
use sp_runtime::traits::Dispatchable;

/// Sends `pause(target)` from the kill switch track `origin` on Polkadot Collectives to AHK, the
/// way its referendum enacts it: to AHP, which forwards it over the bridge with its origin kept.
fn send_pause_from_track(origin: Origin, target: TargetOf<AhkRuntime>) {
	let pause = <AssetHubKusama as Chain>::RuntimeCall::KillSwitch(pallet_kill_switch::Call::<
		<AssetHubKusama as Chain>::Runtime,
	>::pause {
		target,
	})
	.encode();

	let xcm_on_ahk = Xcm::<()>(vec![
		Transact { origin_kind: OriginKind::Xcm, call: pause.into(), fallback_max_weight: None },
		ExpectTransactStatus(MaybeErrorCode::Success),
	]);
	let xcm_for_ahp = VersionedXcm::from(Xcm::<()>(vec![
		UnpaidExecution { weight_limit: Unlimited, check_origin: None },
		InitiateTransfer {
			destination: asset_hub_kusama_location(),
			remote_fees: None,
			preserve_origin: true,
			assets: BoundedVec::new(),
			remote_xcm: xcm_on_ahk,
		},
	]));

	AssetHubPolkadot::force_xcm_version(asset_hub_kusama_location(), XCM_VERSION);
	BridgeHubPolkadot::force_xcm_version(bridge_hub_kusama_location(), XCM_VERSION);

	let ahp_from_collectives = Location::new(1, [Parachain(AssetHubPolkadot::para_id().into())]);
	CollectivesPolkadot::execute_with(|| {
		type RuntimeCall = <CollectivesPolkadot as Chain>::RuntimeCall;
		type RuntimeOrigin = <CollectivesPolkadot as Chain>::RuntimeOrigin;
		type Runtime = <CollectivesPolkadot as Chain>::Runtime;

		let send = RuntimeCall::PolkadotXcm(pallet_xcm::Call::<Runtime>::send {
			dest: bx!(VersionedLocation::from(ahp_from_collectives)),
			message: bx!(xcm_for_ahp),
		});
		assert_ok!(send.dispatch(RuntimeOrigin::from(OriginCaller::FellowshipOrigins(origin))));
	});

	AssetHubPolkadot::execute_with(|| {
		AssetHubPolkadot::assert_xcmp_queue_success(None);
	});
	assert_bridge_hub_polkadot_message_accepted(true);
	assert_bridge_hub_kusama_message_received();
}

#[test]
fn bot_track_pauses_on_kah_over_the_bridge() {
	let target = Target::Group(KillSwitchGroup::AssetTransfers);
	send_pause_from_track(Origin::KillSwitchBots, target.clone());

	AssetHubKusama::execute_with(|| {
		type RuntimeEvent = <AssetHubKusama as Chain>::RuntimeEvent;
		AssetHubKusama::assert_xcmp_queue_success(None);
		assert_expected_events!(
			AssetHubKusama,
			vec![
				RuntimeEvent::KillSwitch(pallet_kill_switch::Event::Paused { level, .. }) => {
					level: *level == BOT_LEVEL,
				},
			]
		);
		assert_eq!(Pauses::<AhkRuntime>::get(&target).map(|pause| pause.level), Some(BOT_LEVEL));
	});
}
