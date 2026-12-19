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

//! The kill switch tracks on Collectives: their origins, how they show up on Asset Hub, and the
//! proxy type the bots vote through.

use codec::Encode;
use collectives_polkadot_runtime::{
	fellowship::{
		pallet_fellowship_origins::Origin,
		tracks::{constants as tracks, MinRankOfClass, TrackId, TracksInfo},
		FellowshipCollectiveInstance, FellowshipReferendaInstance,
	},
	xcm_config::{AssetHubLocation, KillSwitchTracksToLocation},
	BuildStorage, OriginCaller, ProxyType, Runtime, RuntimeCall, RuntimeOrigin,
};
use frame_support::traits::{schedule::DispatchTime, Bounded, InstanceFilter};
use pallet_referenda::{Deposit, ReferendumInfo, ReferendumInfoFor, ReferendumStatus};
use parachains_common::AccountId;
use polkadot_runtime_constants::{kill_switch, xcm::body::KILL_SWITCH_INDEX};
use sp_runtime::traits::{Convert, TryConvert};
use xcm::prelude::*;

const KILL_SWITCH_TRACKS: [(TrackId, Origin, u8); 3] = [
	(tracks::KILL_SWITCH_BOTS, Origin::KillSwitchBots, kill_switch::BOT_LEVEL),
	(tracks::KILL_SWITCH_RESPONDERS, Origin::KillSwitchResponders, kill_switch::RESPONDERS_LEVEL),
	(tracks::KILL_SWITCH_CONFIRM, Origin::KillSwitchConfirm, kill_switch::CONFIRM_LEVEL),
];

fn pallets_origin(origin: Origin) -> OriginCaller {
	OriginCaller::FellowshipOrigins(origin)
}

fn new_test_ext() -> sp_io::TestExternalities {
	let storage = frame_system::GenesisConfig::<Runtime>::default().build_storage().unwrap();
	let mut ext = sp_io::TestExternalities::new(storage);
	ext.execute_with(|| frame_system::Pallet::<Runtime>::set_block_number(1));
	ext
}

/// Puts an ongoing Fellowship referendum on `track` at `index`.
fn ongoing_referendum(index: u32, track: TrackId, origin: Origin) {
	let remark = RuntimeCall::System(frame_system::Call::remark { remark: vec![] });
	let status = ReferendumStatus {
		track,
		origin: pallets_origin(origin),
		proposal: Bounded::Inline(remark.encode().try_into().unwrap()),
		enactment: DispatchTime::After(0),
		submitted: 1,
		submission_deposit: Deposit { who: AccountId::from([1u8; 32]), amount: 0 },
		decision_deposit: None,
		deciding: None,
		tally:
			pallet_ranked_collective::TallyOf::<Runtime, FellowshipCollectiveInstance>::from_parts(
				0, 0, 0,
			),
		in_queue: false,
		alarm: None,
	};
	ReferendumInfoFor::<Runtime, FellowshipReferendaInstance>::insert(
		index,
		ReferendumInfo::Ongoing(status),
	);
}

fn vote(poll: u32) -> RuntimeCall {
	RuntimeCall::FellowshipCollective(pallet_ranked_collective::Call::vote { poll, aye: true })
}

fn place_decision_deposit(index: u32) -> RuntimeCall {
	RuntimeCall::FellowshipReferenda(pallet_referenda::Call::place_decision_deposit { index })
}

/// A `PolkadotXcm::send` of an empty message to `dest`, small enough to go inline.
fn send_to(dest: Location) -> RuntimeCall {
	RuntimeCall::PolkadotXcm(pallet_xcm::Call::send {
		dest: Box::new(VersionedLocation::from(dest)),
		message: Box::new(VersionedXcm::from(Xcm::<()>(vec![ClearOrigin]))),
	})
}

/// Opens a referendum on `origin`'s track with `call` as the proposal.
fn submit_call(origin: Origin, call: RuntimeCall) -> RuntimeCall {
	RuntimeCall::FellowshipReferenda(pallet_referenda::Call::submit {
		proposal_origin: Box::new(pallets_origin(origin)),
		proposal: Bounded::Inline(call.encode().try_into().unwrap()),
		enactment_moment: DispatchTime::After(0),
	})
}

/// Opens a referendum on `origin`'s track that sends to Asset Hub, like a pause.
fn submit(origin: Origin) -> RuntimeCall {
	submit_call(origin, send_to(AssetHubLocation::get()))
}

#[test]
fn kill_switch_tracks_are_rank_3_and_have_their_origins() {
	use pallet_referenda::TracksInfo as _;
	for (track, origin, _) in KILL_SWITCH_TRACKS {
		assert_eq!(MinRankOfClass::convert(track), 3);
		assert_eq!(TracksInfo::track_for(&pallets_origin(origin)), Ok(track));
		let info = TracksInfo::info(track).expect("the track exists");
		assert_eq!(info.prepare_period, 0);
		assert_eq!(info.min_enactment_period, 0);
	}
}

#[test]
fn kill_switch_origins_send_from_their_level() {
	for (_, origin, level) in KILL_SWITCH_TRACKS {
		let location = KillSwitchTracksToLocation::try_convert(RuntimeOrigin::from(origin)).ok();
		assert_eq!(
			location,
			Some(Location::new(
				0,
				[
					Plurality { id: BodyId::Index(KILL_SWITCH_INDEX), part: BodyPart::Voice },
					GeneralIndex(level.into()),
				],
			))
		);
	}
	// No other Fellowship origin sends from there.
	assert!(KillSwitchTracksToLocation::try_convert(RuntimeOrigin::from(Origin::Fellows)).is_err());
}

#[test]
fn track_proxy_only_acts_on_its_track() {
	new_test_ext().execute_with(|| {
		let bots = ProxyType::Track(tracks::KILL_SWITCH_BOTS);
		ongoing_referendum(0, tracks::KILL_SWITCH_BOTS, Origin::KillSwitchBots);
		ongoing_referendum(1, tracks::FELLOWS, Origin::Fellows);

		// Its own track.
		assert!(bots.filter(&vote(0)));
		assert!(bots.filter(&place_decision_deposit(0)));
		assert!(bots.filter(&submit(Origin::KillSwitchBots)));

		// Another track, or a referendum that isn't there.
		assert!(!bots.filter(&vote(1)));
		assert!(!bots.filter(&place_decision_deposit(1)));
		assert!(!bots.filter(&vote(2)));
		assert!(!bots.filter(&submit(Origin::Fellows)));
		assert!(!bots.filter(&submit(Origin::KillSwitchResponders)));

		// Any proposal on its own track: what it can do is up to the origin, which only pauses on
		// Asset Hub.
		let remark = RuntimeCall::System(frame_system::Call::remark { remark: vec![] });
		assert!(bots.filter(&submit_call(Origin::KillSwitchBots, remark)));

		// Nothing else.
		let remark = RuntimeCall::System(frame_system::Call::remark { remark: vec![] });
		assert!(!bots.filter(&remark));
		assert!(!bots.filter(&RuntimeCall::FellowshipCollective(
			pallet_ranked_collective::Call::cleanup_poll { poll_index: 0, max: 1 }
		)));
	});
}

#[test]
fn track_proxy_only_votes_aye() {
	new_test_ext().execute_with(|| {
		let bots = ProxyType::Track(tracks::KILL_SWITCH_BOTS);
		ongoing_referendum(0, tracks::KILL_SWITCH_BOTS, Origin::KillSwitchBots);

		assert!(bots.filter(&vote(0)));
		// A nay would let a leaked bot key outvote a pause with its Fellow's rank.
		let nay = RuntimeCall::FellowshipCollective(pallet_ranked_collective::Call::vote {
			poll: 0,
			aye: false,
		});
		assert!(!bots.filter(&nay));
		// The Fellow can still vote nay through a wider proxy.
		assert!(ProxyType::Fellowship.filter(&nay));
	});
}

#[test]
fn track_proxy_only_opens_referenda_enacted_right_away() {
	new_test_ext().execute_with(|| {
		let bots = ProxyType::Track(tracks::KILL_SWITCH_BOTS);
		let with_enactment = |enactment_moment| {
			RuntimeCall::FellowshipReferenda(pallet_referenda::Call::submit {
				proposal_origin: Box::new(pallets_origin(Origin::KillSwitchBots)),
				proposal: Bounded::Inline(
					send_to(AssetHubLocation::get()).encode().try_into().unwrap(),
				),
				enactment_moment,
			})
		};

		assert!(bots.filter(&with_enactment(DispatchTime::After(0))));
		// A pause that only lands later is no pause.
		assert!(!bots.filter(&with_enactment(DispatchTime::After(1))));
		assert!(!bots.filter(&with_enactment(DispatchTime::At(1_000))));
		assert!(!bots.filter(&with_enactment(DispatchTime::At(0))));
	});
}

#[test]
fn track_proxy_superset_relations() {
	new_test_ext().execute_with(|| {
		ongoing_referendum(0, tracks::KILL_SWITCH_BOTS, Origin::KillSwitchBots);
		let bots = ProxyType::Track(tracks::KILL_SWITCH_BOTS);
		let responders = ProxyType::Track(tracks::KILL_SWITCH_RESPONDERS);

		assert!(!bots.is_superset(&responders));
		for sup in [ProxyType::Any, ProxyType::NonTransfer, ProxyType::Fellowship] {
			assert!(sup.is_superset(&bots), "{sup:?}");
			// And it really allows what the track proxy can do.
			for call in [vote(0), place_decision_deposit(0), submit(Origin::KillSwitchBots)] {
				assert!(sup.filter(&call), "{sup:?} {call:?}");
			}
		}
		for sub in [ProxyType::NonTransfer, ProxyType::Fellowship, ProxyType::Collator] {
			assert!(!bots.is_superset(&sub), "{sub:?}");
		}
	});
}
