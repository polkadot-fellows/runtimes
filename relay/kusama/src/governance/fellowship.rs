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
// along with Polkadot. If not, see <http://www.gnu.org/licenses/>.

//! Elements of governance concerning the Polkadot Fellowship. This is only a temporary arrangement
//! since the Polkadot Fellowship belongs under the Polkadot Relay. However, that is not yet in
//! place, so until then it will need to live here. Once it is in place and there exists a bridge
//! between Polkadot/Kusama then this code can be removed.

use alloc::borrow::Cow;
use frame_support::traits::{MapSuccess, TryMapSuccess};
use kusama_runtime_constants::xcm::body::FELLOWSHIP_ADMIN_INDEX;
use sp_arithmetic::traits::CheckedSub;
use sp_runtime::{
	morph_types, str_array as s,
	traits::{Replace, ReplaceWithDefault, TypedGet},
};

use super::*;

parameter_types! {
	pub const AlarmInterval: BlockNumber = 1;
	pub const SubmissionDeposit: Balance = 0;
	pub const UndecidingTimeout: BlockNumber = 7 * DAYS;
	pub const FellowshipAdminBodyId: BodyId = BodyId::Index(FELLOWSHIP_ADMIN_INDEX);
}

/// The IDs of the Fellowship's named tracks. The other tracks have the rank they need as their ID.
pub mod constants {
	// Kill switch tracks, voted by rank 3 or above, each pausing on Asset Hub at its own level. The
	// same IDs as the Polkadot Fellowship's on Collectives. A stop-gap: the AHM v2 lockdown turns
	// the Fellowship on this chain off, and with it these tracks.
	pub const KILL_SWITCH_BOTS: u16 = 41;
	pub const KILL_SWITCH_RESPONDERS: u16 = 42;
	pub const KILL_SWITCH_CONFIRM: u16 = 43;
}

/// Convert the track ID into the minimum rank (i.e. fellowship Dan grade) required to vote on the
/// track.
pub struct MinRankOfClass;
impl sp_runtime::traits::Convert<u16, u16> for MinRankOfClass {
	fn convert(track_id: u16) -> u16 {
		match track_id {
			// A rank track: its ID is the minimum rank.
			rank @ 0..=9 => rank,
			// A kill switch track: rank 3 or above, like the Fellows track.
			41..=43 => 3,
			_ => u16::MAX,
		}
	}
}

/// Approval and support that stay the same for the whole decision period. Support on Fellowship
/// tracks is a headcount of the voters of at least the track's rank, so this is a fixed share of
/// them.
const fn flat(percent: u32) -> pallet_referenda::Curve {
	pallet_referenda::Curve::LinearDecreasing {
		length: Perbill::from_percent(100),
		floor: Perbill::from_percent(percent),
		ceil: Perbill::from_percent(percent),
	}
}

// Kill switch tracks. Nothing to prepare, a short confirm and enacted right away: a pause that
// waits is no pause. Approval is weighted by rank like the other tracks for now, it becomes one
// vote each on the human tracks once ranked collective can weigh votes per track.
const KILL_SWITCH_DECISION_DEPOSIT: Balance = QUID;
/// Half the votes for the short pauses: they're there for speed, last an hour or 12 hours and the
/// Fellowship can lift them. Votes are weighted by rank for now, so a single high rank nay already
/// outweighs several rank 3 ayes, and asking for more would give a couple of people a veto on the
/// tracks that are meant to be fast.
///
/// TODO: a fixed number of ayes per track, one vote per member, as on Collectives. Support and
/// approval are shares of rank 3+ today, so the number of ayes needed moves with membership. One
/// vote per member needs polkadot-sdk#14246, fixed counts need their own tally.
const KILL_SWITCH_MIN_APPROVAL: pallet_referenda::Curve = flat(50);
/// Two thirds for the confirm track, its pause lasts 2 days.
const KILL_SWITCH_CONFIRM_MIN_APPROVAL: pallet_referenda::Curve = flat(67);
/// 5 of the 17 at rank 3 or above. A bot is weaker evidence than a person, so it takes more bots
/// than the 3 humans of the responders track.
const KILL_SWITCH_BOTS_MIN_SUPPORT: pallet_referenda::Curve = flat(25);
/// About 15% of rank 3 or above, 3 of 17.
const KILL_SWITCH_RESPONDERS_MIN_SUPPORT: pallet_referenda::Curve = flat(15);
/// About 45% of rank 3 or above, 8 of 17.
const KILL_SWITCH_CONFIRM_MIN_SUPPORT: pallet_referenda::Curve = flat(45);

const TRACKS_DATA: [pallet_referenda::Track<u16, Balance, BlockNumber>; 13] = [
	pallet_referenda::Track {
		id: 0,
		info: pallet_referenda::TrackInfo {
			name: s("candidates"),
			max_deciding: 10,
			decision_deposit: 100 * QUID,
			prepare_period: 30 * MINUTES,
			decision_period: 7 * DAYS,
			confirm_period: 30 * MINUTES,
			min_enactment_period: MINUTES,
			min_approval: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(50),
				ceil: Perbill::from_percent(100),
			},
			min_support: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(0),
				ceil: Perbill::from_percent(50),
			},
		},
	},
	pallet_referenda::Track {
		id: 1,
		info: pallet_referenda::TrackInfo {
			name: s("members"),
			max_deciding: 10,
			decision_deposit: 10 * QUID,
			prepare_period: 30 * MINUTES,
			decision_period: 7 * DAYS,
			confirm_period: 30 * MINUTES,
			min_enactment_period: MINUTES,
			min_approval: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(50),
				ceil: Perbill::from_percent(100),
			},
			min_support: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(0),
				ceil: Perbill::from_percent(50),
			},
		},
	},
	pallet_referenda::Track {
		id: 2,
		info: pallet_referenda::TrackInfo {
			name: s("proficients"),
			max_deciding: 10,
			decision_deposit: 10 * QUID,
			prepare_period: 30 * MINUTES,
			decision_period: 7 * DAYS,
			confirm_period: 30 * MINUTES,
			min_enactment_period: MINUTES,
			min_approval: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(50),
				ceil: Perbill::from_percent(100),
			},
			min_support: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(0),
				ceil: Perbill::from_percent(50),
			},
		},
	},
	pallet_referenda::Track {
		id: 3,
		info: pallet_referenda::TrackInfo {
			name: s("fellows"),
			max_deciding: 10,
			decision_deposit: 10 * QUID,
			prepare_period: 30 * MINUTES,
			decision_period: 7 * DAYS,
			confirm_period: 30 * MINUTES,
			min_enactment_period: MINUTES,
			min_approval: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(50),
				ceil: Perbill::from_percent(100),
			},
			min_support: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(0),
				ceil: Perbill::from_percent(50),
			},
		},
	},
	pallet_referenda::Track {
		id: 4,
		info: pallet_referenda::TrackInfo {
			name: s("senior fellows"),
			max_deciding: 10,
			decision_deposit: 10 * QUID,
			prepare_period: 30 * MINUTES,
			decision_period: 7 * DAYS,
			confirm_period: 30 * MINUTES,
			min_enactment_period: MINUTES,
			min_approval: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(50),
				ceil: Perbill::from_percent(100),
			},
			min_support: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(0),
				ceil: Perbill::from_percent(50),
			},
		},
	},
	pallet_referenda::Track {
		id: 5,
		info: pallet_referenda::TrackInfo {
			name: s("experts"),
			max_deciding: 10,
			decision_deposit: QUID,
			prepare_period: 30 * MINUTES,
			decision_period: 7 * DAYS,
			confirm_period: 30 * MINUTES,
			min_enactment_period: MINUTES,
			min_approval: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(50),
				ceil: Perbill::from_percent(100),
			},
			min_support: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(0),
				ceil: Perbill::from_percent(50),
			},
		},
	},
	pallet_referenda::Track {
		id: 6,
		info: pallet_referenda::TrackInfo {
			name: s("senior experts"),
			max_deciding: 10,
			decision_deposit: QUID,
			prepare_period: 30 * MINUTES,
			decision_period: 7 * DAYS,
			confirm_period: 30 * MINUTES,
			min_enactment_period: MINUTES,
			min_approval: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(50),
				ceil: Perbill::from_percent(100),
			},
			min_support: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(0),
				ceil: Perbill::from_percent(50),
			},
		},
	},
	pallet_referenda::Track {
		id: 7,
		info: pallet_referenda::TrackInfo {
			name: s("masters"),
			max_deciding: 10,
			decision_deposit: QUID,
			prepare_period: 30 * MINUTES,
			decision_period: 7 * DAYS,
			confirm_period: 30 * MINUTES,
			min_enactment_period: MINUTES,
			min_approval: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(50),
				ceil: Perbill::from_percent(100),
			},
			min_support: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(0),
				ceil: Perbill::from_percent(50),
			},
		},
	},
	pallet_referenda::Track {
		id: 8,
		info: pallet_referenda::TrackInfo {
			name: s("senior masters"),
			max_deciding: 10,
			decision_deposit: QUID,
			prepare_period: 30 * MINUTES,
			decision_period: 7 * DAYS,
			confirm_period: 30 * MINUTES,
			min_enactment_period: MINUTES,
			min_approval: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(50),
				ceil: Perbill::from_percent(100),
			},
			min_support: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(0),
				ceil: Perbill::from_percent(50),
			},
		},
	},
	pallet_referenda::Track {
		id: 9,
		info: pallet_referenda::TrackInfo {
			name: s("grand masters"),
			max_deciding: 10,
			decision_deposit: QUID,
			prepare_period: 30 * MINUTES,
			decision_period: 7 * DAYS,
			confirm_period: 30 * MINUTES,
			min_enactment_period: MINUTES,
			min_approval: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(50),
				ceil: Perbill::from_percent(100),
			},
			min_support: pallet_referenda::Curve::LinearDecreasing {
				length: Perbill::from_percent(100),
				floor: Perbill::from_percent(0),
				ceil: Perbill::from_percent(50),
			},
		},
	},
	pallet_referenda::Track {
		id: constants::KILL_SWITCH_BOTS,
		info: pallet_referenda::TrackInfo {
			name: s("kill switch bots"),
			// Bots of different Fellows may open the same proposal at once, and a leaked bot key
			// could open junk ones, so leave room for as many as can be queued.
			max_deciding: 100,
			decision_deposit: KILL_SWITCH_DECISION_DEPOSIT,
			prepare_period: 0,
			decision_period: HOURS,
			confirm_period: 1,
			min_enactment_period: 0,
			min_approval: KILL_SWITCH_MIN_APPROVAL,
			min_support: KILL_SWITCH_BOTS_MIN_SUPPORT,
		},
	},
	pallet_referenda::Track {
		id: constants::KILL_SWITCH_RESPONDERS,
		info: pallet_referenda::TrackInfo {
			name: s("kill switch responders"),
			max_deciding: 10,
			decision_deposit: KILL_SWITCH_DECISION_DEPOSIT,
			prepare_period: 0,
			decision_period: 12 * HOURS,
			confirm_period: 10 * MINUTES,
			min_enactment_period: 0,
			min_approval: KILL_SWITCH_MIN_APPROVAL,
			min_support: KILL_SWITCH_RESPONDERS_MIN_SUPPORT,
		},
	},
	pallet_referenda::Track {
		id: constants::KILL_SWITCH_CONFIRM,
		info: pallet_referenda::TrackInfo {
			name: s("kill switch confirm"),
			max_deciding: 10,
			decision_deposit: KILL_SWITCH_DECISION_DEPOSIT,
			prepare_period: 0,
			// As long as the responders' pause: if it doesn't pass by then, that pause runs out
			// and so should this.
			decision_period: 12 * HOURS,
			confirm_period: 30 * MINUTES,
			min_enactment_period: 0,
			min_approval: KILL_SWITCH_CONFIRM_MIN_APPROVAL,
			min_support: KILL_SWITCH_CONFIRM_MIN_SUPPORT,
		},
	},
];

pub struct TracksInfo;
impl pallet_referenda::TracksInfo<Balance, BlockNumber> for TracksInfo {
	type Id = u16;
	type RuntimeOrigin = <RuntimeOrigin as frame_support::traits::OriginTrait>::PalletsOrigin;
	fn tracks(
	) -> impl Iterator<Item = Cow<'static, pallet_referenda::Track<Self::Id, Balance, BlockNumber>>>
	{
		TRACKS_DATA.iter().map(Cow::Borrowed)
	}
	fn track_for(id: &Self::RuntimeOrigin) -> Result<Self::Id, ()> {
		use super::origins::Origin;

		#[cfg(feature = "runtime-benchmarks")]
		{
			// For benchmarks, we enable a root origin.
			// It is important that this is not available in production!
			let root: Self::RuntimeOrigin = frame_system::RawOrigin::Root.into();
			if &root == id {
				return Ok(9)
			}
		}

		match Origin::try_from(id.clone()) {
			Ok(Origin::FellowshipInitiates) => Ok(0),
			Ok(Origin::Fellowship1Dan) => Ok(1),
			Ok(Origin::Fellowship2Dan) => Ok(2),
			Ok(Origin::Fellowship3Dan) | Ok(Origin::Fellows) => Ok(3),
			Ok(Origin::Fellowship4Dan) => Ok(4),
			Ok(Origin::Fellowship5Dan) | Ok(Origin::FellowshipExperts) => Ok(5),
			Ok(Origin::Fellowship6Dan) => Ok(6),
			Ok(Origin::Fellowship7Dan | Origin::FellowshipMasters) => Ok(7),
			Ok(Origin::Fellowship8Dan) => Ok(8),
			Ok(Origin::Fellowship9Dan) => Ok(9),
			Ok(Origin::KillSwitchBots) => Ok(constants::KILL_SWITCH_BOTS),
			Ok(Origin::KillSwitchResponders) => Ok(constants::KILL_SWITCH_RESPONDERS),
			Ok(Origin::KillSwitchConfirm) => Ok(constants::KILL_SWITCH_CONFIRM),
			_ => Err(()),
		}
	}
}

pub type FellowshipReferendaInstance = pallet_referenda::Instance2;

/// Any member can open a referendum, except on the kill switch tracks: only rank 3 or above, who
/// vote on them, as on Collectives. Otherwise a member who can't vote could fill the tracks with
/// junk referenda for the price of the decision deposits, and a real pause would wait in the
/// queue.
pub struct SubmitOrigin;
impl frame_support::traits::EnsureOriginWithArg<RuntimeOrigin, OriginCaller> for SubmitOrigin {
	type Success = AccountId;

	fn try_origin(
		o: RuntimeOrigin,
		proposal_origin: &OriginCaller,
	) -> Result<AccountId, RuntimeOrigin> {
		use frame_support::traits::EnsureOrigin;
		use pallet_ranked_collective::EnsureMember;
		use pallet_referenda::TracksInfo as _;

		match TracksInfo::track_for(proposal_origin) {
			Ok(constants::KILL_SWITCH_BOTS..=constants::KILL_SWITCH_CONFIRM) =>
				<EnsureMember<Runtime, FellowshipCollectiveInstance, 3> as EnsureOrigin<_>>::try_origin(o),
			_ => <EnsureMember<Runtime, FellowshipCollectiveInstance, 1> as EnsureOrigin<_>>::try_origin(o),
		}
	}

	#[cfg(feature = "runtime-benchmarks")]
	fn try_successful_origin(_: &OriginCaller) -> Result<RuntimeOrigin, ()> {
		// Rank 3 may open a referendum on any track.
		<pallet_ranked_collective::EnsureMember<Runtime, FellowshipCollectiveInstance, 3> as
			frame_support::traits::EnsureOrigin<RuntimeOrigin>>::try_successful_origin()
	}
}

impl pallet_referenda::Config<FellowshipReferendaInstance> for Runtime {
	type WeightInfo = weights::pallet_referenda_fellowship_referenda::WeightInfo<Self>;
	type RuntimeCall = RuntimeCall;
	type RuntimeEvent = RuntimeEvent;
	type Scheduler = Scheduler;
	type Currency = Balances;
	type SubmitOrigin = SubmitOrigin;
	type CancelOrigin = FellowshipExperts;
	type KillOrigin = FellowshipMasters;
	type Slash = Treasury;
	type Votes = pallet_ranked_collective::Votes;
	type Tally = pallet_ranked_collective::TallyOf<Runtime, FellowshipCollectiveInstance>;
	type SubmissionDeposit = SubmissionDeposit;
	type MaxQueued = ConstU32<100>;
	type UndecidingTimeout = UndecidingTimeout;
	type AlarmInterval = AlarmInterval;
	type Tracks = TracksInfo;
	type Preimages = Preimage;
	type BlockNumberProvider = System;
}

pub type FellowshipCollectiveInstance = pallet_ranked_collective::Instance1;

morph_types! {
	/// A `TryMorph` implementation to reduce a scalar by a particular amount, checking for
	/// underflow.
	pub type CheckedReduceBy<N: TypedGet>: TryMorph = |r: N::Type| -> Result<N::Type, ()> {
		r.checked_sub(&N::get()).ok_or(())
	} where N::Type: CheckedSub;
}

impl pallet_ranked_collective::Config<FellowshipCollectiveInstance> for Runtime {
	type WeightInfo = weights::pallet_ranked_collective::WeightInfo<Self>;
	type RuntimeEvent = RuntimeEvent;
	// Promotion is by any of:
	// - Root can demote arbitrarily.
	// - the FellowshipAdmin origin (i.e. token holder referendum);
	// - a vote by the rank *above* the new rank.
	type PromoteOrigin = EitherOf<
		frame_system::EnsureRootWithSuccess<Self::AccountId, ConstU16<65535>>,
		EitherOf<
			EitherOf<
				// Allow FellowshipAdmin from OpenGov on RC
				MapSuccess<FellowshipAdmin, Replace<ConstU16<9>>>,
				// Allow FellowshipAdmin from OpenGov on AH
				MapSuccess<
					EnsureXcm<IsVoiceOfBody<AssetHubLocation, FellowshipAdminBodyId>>,
					Replace<ConstU16<9>>,
				>,
			>,
			TryMapSuccess<origins::EnsureFellowship, CheckedReduceBy<ConstU16<1>>>,
		>,
	>;
	// Demotion is by any of:
	// - Root can demote arbitrarily.
	// - the FellowshipAdmin origin (i.e. token holder referendum);
	// - a vote by the rank two above the current rank.
	type DemoteOrigin = EitherOf<
		frame_system::EnsureRootWithSuccess<Self::AccountId, ConstU16<65535>>,
		EitherOf<
			EitherOf<
				// Allow FellowshipAdmin from OpenGov on RC
				MapSuccess<FellowshipAdmin, Replace<ConstU16<9>>>,
				// Allow FellowshipAdmin from OpenGov on AH
				MapSuccess<
					EnsureXcm<IsVoiceOfBody<AssetHubLocation, FellowshipAdminBodyId>>,
					Replace<ConstU16<9>>,
				>,
			>,
			TryMapSuccess<origins::EnsureFellowship, CheckedReduceBy<ConstU16<2>>>,
		>,
	>;
	// Exchange is by any of:
	// - Root can exchange arbitrarily.
	// - the Fellows origin
	type ExchangeOrigin =
		EitherOf<frame_system::EnsureRootWithSuccess<Self::AccountId, ConstU16<65535>>, Fellows>;
	type AddOrigin = MapSuccess<Self::PromoteOrigin, ReplaceWithDefault<()>>;
	type RemoveOrigin = Self::DemoteOrigin;
	type Polls = FellowshipReferenda;
	type MinRankOfClass = MinRankOfClass;
	type MemberSwappedHandler = ();
	type VoteWeight = pallet_ranked_collective::Geometric;
	type MaxMemberCount = ();
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkSetup = ();
}
