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

/// Consensus-related.
pub mod consensus {
	/// Maximum number of blocks simultaneously accepted by the Runtime, not yet included
	/// into the relay chain.
	pub const UNINCLUDED_SEGMENT_CAPACITY: u32 = 1;
	/// How many parachain blocks are processed by the relay chain per parent. Limits the
	/// number of blocks authored per slot.
	pub const BLOCK_PROCESSING_VELOCITY: u32 = 1;
	/// Relay chain slot duration, in milliseconds.
	pub const RELAY_CHAIN_SLOT_DURATION_MILLIS: u32 = 6000;

	/// 32 bytes per authority in a header must fit the relay chain's `max_head_data_size`.
	pub const MAX_AURA_AUTHORITIES: u32 = 600;

	/// Parameters enabling async backing functionality.
	///
	/// Once all system chains have migrated to the new async backing mechanism, the parameters
	/// in this namespace will replace those currently defined in `super::*`.
	pub mod async_backing {
		/// Maximum number of blocks simultaneously accepted by the Runtime, not yet included into
		/// the relay chain.
		pub const UNINCLUDED_SEGMENT_CAPACITY: u32 = 3;
	}

	/// Parameters enabling elastic scaling functionality.
	pub mod elastic_scaling {
		/// Build with an offset of 1 behind the relay chain.
		pub const RELAY_PARENT_OFFSET: u32 = 1;

		/// The upper limit of how many parachain blocks are processed by the relay chain per
		/// parent. Limits the number of blocks authored per slot. This determines the minimum
		/// block time of the parachain:
		/// `RELAY_CHAIN_SLOT_DURATION_MILLIS/BLOCK_PROCESSING_VELOCITY`
		pub const BLOCK_PROCESSING_VELOCITY: u32 = 3;

		/// Maximum number of blocks simultaneously accepted by the Runtime, not yet included
		/// into the relay chain.
		pub const UNINCLUDED_SEGMENT_CAPACITY: u32 =
			(3 + RELAY_PARENT_OFFSET) * BLOCK_PROCESSING_VELOCITY;
	}
}

/// Constants relating to KSM.
pub mod currency {
	use polkadot_core_primitives::Balance;

	/// The default existential deposit for system chains. 1/10th of the Relay Chain's existential
	/// deposit. Individual system parachains may modify this in special cases.
	pub const SYSTEM_PARA_EXISTENTIAL_DEPOSIT: Balance =
		kusama_runtime_constants::currency::EXISTENTIAL_DEPOSIT / 10;

	/// One "KSM" that a UI would show a user.
	pub const UNITS: Balance = 1_000_000_000_000;
	pub const QUID: Balance = UNITS / 30;
	pub const CENTS: Balance = QUID / 100;
	pub const GRAND: Balance = QUID * 1_000;
	pub const MILLICENTS: Balance = CENTS / 1_000;

	/// Deposit rate for stored data. 1/100th of the Relay Chain's deposit rate. `items` is the
	/// number of keys in storage and `bytes` is the size of the value.
	pub const fn system_para_deposit(items: u32, bytes: u32) -> Balance {
		kusama_runtime_constants::currency::deposit(items, bytes) / 100
	}
}

/// Constants related to Kusama fee payment.
pub mod fee {
	use kusama_runtime_constants::weights::ExtrinsicBaseWeight;
	use polkadot_core_primitives::Balance;
	pub use sp_runtime::Perbill;

	/// The block saturation level. Fees will be updates based on this value.
	pub const TARGET_BLOCK_FULLNESS: Perbill = Perbill::from_percent(25);

	/// Cost of every transaction byte at Kusama system parachains.
	///
	/// It is the Relay Chain (Kusama) `TransactionByteFee` / 10.
	pub const TRANSACTION_BYTE_FEE: Balance = super::currency::MILLICENTS;

	/// The two generic parameters of `BlockRatioFee` define a rational number that defines the
	/// ref_time to fee mapping. The numbers chosen here are exactly the same as the one from the
	/// `WeightToFeePolynomial` that was used before.
	pub type WeightToFee<Runtime> = pallet_revive::evm::fees::BlockRatioFee<
		{ super::currency::CENTS },
		{ (100 * ExtrinsicBaseWeight::get().ref_time()) as u128 },
		Runtime,
		Balance,
	>;
}

pub mod locations {
	use frame_support::{parameter_types, traits::Contains};
	pub use kusama_runtime_constants::system_parachain::{AssetHubParaId, PeopleParaId};
	use xcm::latest::prelude::{Junction::*, Location};

	parameter_types! {
		pub RelayChainLocation: Location = Location::parent();
		pub AssetHubLocation: Location =
			Location::new(1, Parachain(kusama_runtime_constants::system_parachain::ASSET_HUB_ID));
		pub PeopleLocation: Location =
			Location::new(1, Parachain(kusama_runtime_constants::system_parachain::PEOPLE_ID));
	}

	/// `Contains` implementation for the asset hub location pluralities.
	pub struct AssetHubPlurality;
	impl Contains<Location> for AssetHubPlurality {
		fn contains(loc: &Location) -> bool {
			matches!(
				loc.unpack(),
				(
					1,
					[
						Parachain(kusama_runtime_constants::system_parachain::ASSET_HUB_ID),
						Plurality { .. }
					]
				)
			)
		}
	}
}

/// Fellowship-related constants.
pub mod fellowship {
	use frame_support::traits::Contains;
	use xcm::latest::prelude::*;

	/// Fellowship Fellows rank (rank 3). The minimum rank with Fellowship privileges
	/// in XCM location filters. Used with `GeneralIndex` in XCM locations.
	pub const FELLOWS_RANK: u128 = 3;
	/// Fellowship Architects rank (rank 4). Used with `GeneralIndex` in XCM locations.
	pub const ARCHITECTS_RANK: u128 = 4;

	/// Matches Fellowship voice locations in both Kusama and Polkadot Technical Fellowships.
	///
	/// - Kusama: `[Parent, Plurality { id: Technical, part: Voice }]`
	/// - Bridged Polkadot: `[Parent, Parent, GlobalConsensus(Polkadot), Parachain(1001), Plurality
	///   { id: Technical, part: Voice }, GeneralIndex(rank)]` where `rank >= FELLOWS_RANK`
	///
	/// Use this in Parachain runtimes as a drop-in replacement for `IsVoiceOfBody<Prefix,
	/// FellowsBodyId>` in dispatch origin checks to support the new rank-qualified Fellowship XCM
	/// locations.
	///
	/// WARNING: only use this on parachains, the hardcoded fellowship locations do not match when
	/// used in the context of the Relay Chain.
	pub struct IsFellowshipVoice;
	impl Contains<Location> for IsFellowshipVoice {
		fn contains(l: &Location) -> bool {
			match l.unpack() {
				// Kusama Technical Fellowship
				(1, [Plurality { id: BodyId::Technical, part: BodyPart::Voice }]) => true,
				// Polkadot Technical Fellowship
				(
					2,
					[GlobalConsensus(Polkadot), Parachain(1001), Plurality { id: BodyId::Technical, part: BodyPart::Voice }, GeneralIndex(rank)],
				) if *rank >= FELLOWS_RANK => true,
				_ => false,
			}
		}
	}

	/// The kill switch tracks, as seen from a Kusama parachain. There are two of each, and both
	/// speak for the same level:
	///
	/// - the Kusama Fellowship's tracks on the Kusama relay chain: `[Parent, Plurality { id:
	///   Index(KILL_SWITCH_INDEX), part: Voice }, GeneralIndex(level)]`
	/// - the Polkadot Fellowship's tracks on Polkadot Collectives, over the bridge: `[Parent,
	///   Parent, GlobalConsensus(Polkadot), Parachain(1001), Plurality { id:
	///   Index(KILL_SWITCH_INDEX), part: Voice }, GeneralIndex(level)]`
	///
	/// Deliberately not matched by [`IsFellowshipVoice`], the tracks speak for less than the
	/// Fellowship.
	pub struct KillSwitchTrackLocations;
	impl KillSwitchTrackLocations {
		/// The track's `GeneralIndex`, if `location` is one of the tracks. The runtime decides
		/// which indices it accepts as kill switch levels.
		pub fn index(location: &Location) -> Option<u128> {
			use kusama_runtime_constants::xcm::body::KILL_SWITCH_INDEX as KUSAMA_KILL_SWITCH_INDEX;
			use polkadot_runtime_constants::{
				system_parachain::COLLECTIVES_ID, xcm::body::KILL_SWITCH_INDEX,
			};
			match location.unpack() {
				(
					1,
					[Plurality {
						id: BodyId::Index(KUSAMA_KILL_SWITCH_INDEX),
						part: BodyPart::Voice,
					}, GeneralIndex(index)],
				) => Some(*index),
				(
					2,
					[GlobalConsensus(Polkadot), Parachain(COLLECTIVES_ID), Plurality { id: BodyId::Index(KILL_SWITCH_INDEX), part: BodyPart::Voice }, GeneralIndex(index)],
				) => Some(*index),
				_ => None,
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::fellowship::KillSwitchTrackLocations;
	use xcm::latest::prelude::*;

	/// A track pauses at the same level on both Asset Hubs, and both Fellowships' tracks speak
	/// for the same level on Asset Hub Kusama.
	#[test]
	fn kill_switch_levels_match_polkadot() {
		use kusama_runtime_constants::kill_switch::*;
		// Asset Hub Polkadot's levels. TODO: compare with `polkadot_runtime_constants::kill_switch`
		// once #1411 has added it.
		assert_eq!([BOT_LEVEL, RESPONDERS_LEVEL, CONFIRM_LEVEL], [1, 2, 3]);
		assert_eq!(
			kusama_runtime_constants::xcm::body::KILL_SWITCH_INDEX,
			polkadot_runtime_constants::xcm::body::KILL_SWITCH_INDEX
		);
	}

	#[test]
	fn kill_switch_tracks_of_both_fellowships() {
		let body = Plurality { id: BodyId::Index(4), part: BodyPart::Voice };
		let kusama = Location::new(1, [body, GeneralIndex(2)]);
		let polkadot = Location::new(
			2,
			[GlobalConsensus(NetworkId::Polkadot), Parachain(1001), body, GeneralIndex(2)],
		);
		assert_eq!(KillSwitchTrackLocations::index(&kusama), Some(2));
		assert_eq!(KillSwitchTrackLocations::index(&polkadot), Some(2));
		for other in [
			Location::new(0, [body, GeneralIndex(2)]),
			Location::new(1, [Parachain(1001), body, GeneralIndex(2)]),
			Location::new(1, [Plurality { id: BodyId::Technical, part: BodyPart::Voice }]),
			Location::new(2, [GlobalConsensus(NetworkId::Polkadot), Parachain(1000), body]),
		] {
			assert_eq!(KillSwitchTrackLocations::index(&other), None, "{other:?}");
		}
	}
}
