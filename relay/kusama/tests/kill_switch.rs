// Copyright (C) Parity Technologies (UK) Ltd.
// This file is part of Polkadot.

// Polkadot is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// Polkadot is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with Polkadot.  If not, see <http://www.gnu.org/licenses/>.

//! The kill switch tracks on the Kusama relay chain: their origins, how they show up on Asset Hub
//! Kusama, and the proxy type the bots vote through.

use codec::Encode;
use frame_support::{
	assert_noop, assert_ok,
	traits::{schedule::DispatchTime, Bounded, Currency, InstanceFilter, UnfilteredDispatchable},
};
use kusama_runtime_constants::{
	currency::UNITS, kill_switch, proxy::ProxyType, xcm::body::KILL_SWITCH_INDEX,
};
use pallet_referenda::{Deposit, ReferendumInfo, ReferendumInfoFor, ReferendumStatus};
use polkadot_primitives::AccountId;
use sp_runtime::{
	traits::{Convert, TryConvert},
	BuildStorage,
};
use staging_kusama_runtime::{
	governance::{
		fellowship::{constants as tracks, MinRankOfClass, TracksInfo},
		pallet_custom_origins::Origin,
		FellowshipCollectiveInstance, FellowshipReferendaInstance,
	},
	xcm_config::{
		AssetHubLocation, KillSwitchTracksToLocation, LocalPalletOrSignedOriginToLocation,
	},
	Balances, FellowshipCollective, OriginCaller, Proxy, Runtime, RuntimeCall, RuntimeEvent,
	RuntimeOrigin, System, TransparentProxyType,
};
use xcm::prelude::*;

const KILL_SWITCH_TRACKS: [(u16, Origin, u8); 3] = [
	(tracks::KILL_SWITCH_BOTS, Origin::KillSwitchBots, kill_switch::BOT_LEVEL),
	(tracks::KILL_SWITCH_RESPONDERS, Origin::KillSwitchResponders, kill_switch::RESPONDERS_LEVEL),
	(tracks::KILL_SWITCH_CONFIRM, Origin::KillSwitchConfirm, kill_switch::CONFIRM_LEVEL),
];

/// The Fellows track: the rank tracks have the rank they need as their ID.
const FELLOWS: u16 = 3;

type FellowshipCollectiveError =
	pallet_ranked_collective::Error<Runtime, FellowshipCollectiveInstance>;

fn pallets_origin(origin: Origin) -> OriginCaller {
	OriginCaller::Origins(origin)
}

fn new_test_ext() -> sp_io::TestExternalities {
	let storage = frame_system::GenesisConfig::<Runtime>::default().build_storage().unwrap();
	let mut ext = sp_io::TestExternalities::new(storage);
	ext.execute_with(|| System::set_block_number(1));
	ext
}

/// Puts an ongoing Fellowship referendum on `track` at `index`.
fn ongoing_referendum(index: u32, track: u16, origin: Origin) {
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

/// An `XcmPallet::send` of an empty message to `dest`, small enough to go inline.
fn send_to(dest: Location) -> RuntimeCall {
	RuntimeCall::XcmPallet(pallet_xcm::Call::send {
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
		let expected = Location::new(
			0,
			[
				Plurality { id: BodyId::Index(KILL_SWITCH_INDEX), part: BodyPart::Voice },
				GeneralIndex(level.into()),
			],
		);
		let origin = RuntimeOrigin::from(pallets_origin(origin));
		assert_eq!(
			KillSwitchTracksToLocation::try_convert(origin.clone()).ok(),
			Some(expected.clone())
		);
		// And so does the converter that `XcmPallet::send` uses.
		assert_eq!(
			<LocalPalletOrSignedOriginToLocation as TryConvert<_, _>>::try_convert(origin).ok(),
			Some(expected)
		);
	}
	// No other Fellowship origin sends from there: the Fellows still send as the Fellowship's
	// voice.
	let fellows = RuntimeOrigin::from(pallets_origin(Origin::Fellows));
	assert!(KillSwitchTracksToLocation::try_convert(fellows.clone()).is_err());
	assert_eq!(
		<LocalPalletOrSignedOriginToLocation as TryConvert<_, _>>::try_convert(fellows).ok(),
		Some(Location::new(0, [Plurality { id: BodyId::Technical, part: BodyPart::Voice }]))
	);
}

#[test]
fn track_proxy_only_acts_on_its_track() {
	new_test_ext().execute_with(|| {
		let bots = TransparentProxyType(ProxyType::Track(tracks::KILL_SWITCH_BOTS));
		ongoing_referendum(0, tracks::KILL_SWITCH_BOTS, Origin::KillSwitchBots);
		ongoing_referendum(1, FELLOWS, Origin::Fellows);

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

		// Nothing else, also not in a batch.
		let remark = RuntimeCall::System(frame_system::Call::remark { remark: vec![] });
		assert!(!bots.filter(&remark));
		assert!(!bots.filter(&RuntimeCall::FellowshipCollective(
			pallet_ranked_collective::Call::cleanup_poll { poll_index: 0, max: 1 }
		)));
		assert!(!bots
			.filter(&RuntimeCall::Utility(pallet_utility::Call::batch { calls: vec![vote(0)] })));

		// A referendum that's over has no track to check against.
		ReferendumInfoFor::<Runtime, FellowshipReferendaInstance>::insert(
			0,
			ReferendumInfo::Cancelled(1, None, None),
		);
		assert!(!bots.filter(&vote(0)));
	});
}

#[test]
fn track_proxy_superset_relations() {
	new_test_ext().execute_with(|| {
		ongoing_referendum(0, tracks::KILL_SWITCH_BOTS, Origin::KillSwitchBots);
		let bots = TransparentProxyType(ProxyType::Track(tracks::KILL_SWITCH_BOTS));
		let responders = TransparentProxyType(ProxyType::Track(tracks::KILL_SWITCH_RESPONDERS));

		assert!(!bots.is_superset(&responders));
		for sup in [ProxyType::Any, ProxyType::NonTransfer, ProxyType::Governance] {
			let sup = TransparentProxyType(sup);
			assert!(sup.is_superset(&bots), "{sup:?}");
			// And it really allows what the track proxy can do.
			for call in [vote(0), place_decision_deposit(0), submit(Origin::KillSwitchBots)] {
				assert!(sup.filter(&call), "{sup:?} {call:?}");
			}
		}
		for sub in [ProxyType::NonTransfer, ProxyType::Governance, ProxyType::Staking] {
			assert!(!bots.is_superset(&TransparentProxyType(sub)), "{sub:?}");
		}
	});
}

// Kusama only: the relay chain's Fellowship lets any member open a referendum and its rank tracks
// need their own rank to vote, so these check that the kill switch tracks are rank 3+ for both. And
// a vote through the proxy end to end.

/// A Fellow of `rank` with enough to pay the deposits.
fn fellow(n: u8, rank: u16) -> AccountId {
	let who = AccountId::from([n; 32]);
	assert_ok!(FellowshipCollective::do_add_member_to_rank(who.clone(), rank, false));
	Balances::make_free_balance_be(&who, 100 * UNITS);
	who
}

/// Has `who` open a referendum on `origin`'s track and returns its index.
fn open(who: &AccountId, origin: Origin) -> u32 {
	let index = pallet_referenda::ReferendumCount::<Runtime, FellowshipReferendaInstance>::get();
	assert_ok!(submit(origin).dispatch_bypass_filter(RuntimeOrigin::signed(who.clone())));
	index
}

#[test]
fn only_rank_3_and_above_vote_on_the_tracks() {
	new_test_ext().execute_with(|| {
		let proposer = fellow(1, 3);
		let rank_2 = fellow(2, 2);
		let rank_3 = fellow(3, 3);
		for (_, origin, _) in KILL_SWITCH_TRACKS {
			let poll = open(&proposer, origin);
			assert_noop!(
				FellowshipCollective::vote(RuntimeOrigin::signed(rank_2.clone()), poll, true),
				FellowshipCollectiveError::RankTooLow
			);
			assert_ok!(FellowshipCollective::vote(
				RuntimeOrigin::signed(rank_3.clone()),
				poll,
				true
			));
		}
	});
}

#[test]
fn only_rank_3_and_above_open_kill_switch_referenda() {
	new_test_ext().execute_with(|| {
		let rank_1 = fellow(1, 1);
		let rank_2 = fellow(2, 2);
		let rank_3 = fellow(3, 3);
		let not_a_member = AccountId::from([9u8; 32]);
		let try_open = |who: &AccountId, origin| {
			submit(origin)
				.dispatch_bypass_filter(RuntimeOrigin::signed(who.clone()))
				.map(|_| ())
		};
		for (_, origin, _) in KILL_SWITCH_TRACKS {
			for who in [&rank_1, &rank_2, &not_a_member] {
				assert_noop!(
					try_open(who, origin.clone()).map_err(|e| e.error),
					sp_runtime::DispatchError::BadOrigin
				);
			}
			assert_ok!(try_open(&rank_3, origin));
		}
		// Any member still opens referenda on the other tracks.
		assert_ok!(try_open(&rank_1, Origin::Fellows));
		assert_ok!(try_open(&rank_1, Origin::FellowshipInitiates));
	});
}

#[test]
fn a_bot_votes_through_its_track_proxy() {
	new_test_ext().execute_with(|| {
		let who = fellow(1, 3);
		let bot = AccountId::from([7u8; 32]);
		let bots = open(&who, Origin::KillSwitchBots);
		let responders = open(&who, Origin::KillSwitchResponders);
		assert_ok!(Proxy::add_proxy(
			RuntimeOrigin::signed(who.clone()),
			bot.clone().into(),
			TransparentProxyType(ProxyType::Track(tracks::KILL_SWITCH_BOTS)),
			0
		));

		let vote_through_proxy = |poll| {
			System::reset_events();
			assert_ok!(Proxy::proxy(
				RuntimeOrigin::signed(bot.clone()),
				who.clone().into(),
				None,
				Box::new(vote(poll)),
			));
			System::events()
				.into_iter()
				.find_map(|record| match record.event {
					RuntimeEvent::Proxy(pallet_proxy::Event::ProxyExecuted { result }) =>
						Some(result),
					_ => None,
				})
				.expect("the proxy executed")
		};

		// The vote counts as the Fellow's.
		assert_eq!(vote_through_proxy(bots), Ok(()));
		assert!(
			pallet_ranked_collective::Voting::<Runtime, FellowshipCollectiveInstance>::contains_key(
				bots, &who
			)
		);
		// Not on another track.
		assert_eq!(
			vote_through_proxy(responders),
			Err(frame_system::Error::<Runtime>::CallFiltered.into())
		);
	});
}
