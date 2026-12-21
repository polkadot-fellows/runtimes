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

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod weights;

pub use self::currency::DOLLARS;

/// Money matters.
pub mod currency {
	use polkadot_primitives::Balance;

	/// The existential deposit.
	pub const EXISTENTIAL_DEPOSIT: Balance = 100 * CENTS;

	pub const UNITS: Balance = 10_000_000_000;
	pub const DOLLARS: Balance = UNITS; // 10_000_000_000
	pub const GRAND: Balance = DOLLARS * 1_000; // 10_000_000_000_000
	pub const CENTS: Balance = DOLLARS / 100; // 100_000_000
	pub const MILLICENTS: Balance = CENTS / 1_000; // 100_000

	pub const fn deposit(items: u32, bytes: u32) -> Balance {
		items as Balance * 20 * DOLLARS + (bytes as Balance) * 100 * MILLICENTS
	}
}

/// Time and blocks.
pub mod time {
	use polkadot_primitives::{BlockNumber, Moment};
	use polkadot_runtime_common::prod_or_fast;
	pub const MILLISECS_PER_BLOCK: Moment = 6000;
	pub const SLOT_DURATION: Moment = MILLISECS_PER_BLOCK;
	pub const EPOCH_DURATION_IN_SLOTS: BlockNumber = prod_or_fast!(4 * HOURS, MINUTES);

	// These time units are defined in number of blocks.
	pub const MINUTES: BlockNumber = 60_000 / (MILLISECS_PER_BLOCK as BlockNumber);
	pub const HOURS: BlockNumber = MINUTES * 60;
	pub const DAYS: BlockNumber = HOURS * 24;
	pub const WEEKS: BlockNumber = DAYS * 7;
	pub const YEARS: BlockNumber = (DAYS * 36525) / 100;

	// 1 in 4 blocks (on average, not counting collisions) will be primary babe blocks.
	// The choice of is done in accordance to the slot duration and expected target
	// block time, for safely resisting network delays of maximum two seconds.
	// <https://research.web3.foundation/en/latest/polkadot/BABE/Babe/#6-practical-results>
	pub const PRIMARY_PROBABILITY: (u64, u64) = (1, 4);
}

/// Fee-related.
pub mod fee {
	use crate::weights::ExtrinsicBaseWeight;
	use frame_support::weights::{
		WeightToFeeCoefficient, WeightToFeeCoefficients, WeightToFeePolynomial,
	};
	use polkadot_primitives::Balance;
	use smallvec::smallvec;
	pub use sp_runtime::Perbill;

	/// The block saturation level. Fees will be updates based on this value.
	pub const TARGET_BLOCK_FULLNESS: Perbill = Perbill::from_percent(25);

	/// Cost of every transaction byte at Polkadot relay chain.
	pub const TRANSACTION_BYTE_FEE: Balance = 10 * super::currency::MILLICENTS;

	/// Handles converting a weight scalar to a fee value, based on the scale and granularity of the
	/// node's balance type.
	///
	/// This should typically create a mapping between the following ranges:
	///   - [0, `MAXIMUM_BLOCK_WEIGHT`]
	///   - [Balance::min, Balance::max]
	///
	/// Yet, it can be used for any other sort of change to weight-fee. Some examples being:
	///   - Setting it to `0` will essentially disable the weight fee.
	///   - Setting it to `1` will cause the literal `#[weight = x]` values to be charged.
	pub struct WeightToFee;
	impl WeightToFeePolynomial for WeightToFee {
		type Balance = Balance;
		fn polynomial() -> WeightToFeeCoefficients<Self::Balance> {
			// in Polkadot, extrinsic base weight (smallest non-zero weight) is mapped to 1/10 CENT:
			let p = super::currency::CENTS;
			let q = 10 * Balance::from(ExtrinsicBaseWeight::get().ref_time());
			smallvec![WeightToFeeCoefficient {
				degree: 1,
				negative: false,
				coeff_frac: Perbill::from_rational(p % q, q),
				coeff_integer: p / q,
			}]
		}
	}
}

/// XCM protocol related constants.
pub mod xcm {
	use ::xcm::latest::{InteriorLocation, Junction::AccountId32};
	use frame_support::parameter_types;
	use sp_runtime::traits::AccountIdConversion;

	parameter_types! {
		/// The DAP staging account on Asset Hub. `pallet-dap` drains it into the DAP buffer and
		/// deactivates the funds, so inflows meant for the DAP must target this account.
		pub DapStagingLocation: InteriorLocation = AccountId32 {
			network: None,
			id: sp_dap::DAP_PALLET_ID.into_sub_account_truncating(sp_dap::DAP_STAGING_ACCOUNT_ID),
		}
		.into();
	}

	/// Pluralistic bodies existing within the consensus.
	pub mod body {
		// Preallocated for the Root body.
		#[allow(dead_code)]
		const ROOT_INDEX: u32 = 0;
		/// The FellowshipAdmin OpenGov body index.
		/// Used with `Plurality { id: BodyId::Index(..), .. }`.
		pub const FELLOWSHIP_ADMIN_INDEX: u32 = 1;
		/// The TechnicalMaintenance OpenGov body index.
		/// Used with `Plurality { id: BodyId::Index(..), .. }`.
		pub const TECHNICAL_MAINTENANCE_INDEX: u32 = 2;
		/// The ProsperityEmergency OpenGov body index.
		/// Used with `Plurality { id: BodyId::Index(..), .. }`.
		pub const PROSPERITY_EMERGENCY_INDEX: u32 = 3;
		/// The Fellowship's kill switch tracks on the Collectives chain, below the full
		/// Fellowship. Used with `Plurality { id: BodyId::Index(..), part: BodyPart::Voice }`,
		/// followed by `GeneralIndex(level)`.
		pub const KILL_SWITCH_INDEX: u32 = 4;
	}
}

/// The kill switch on Asset Hub. Its tracks on the Collectives chain send from
/// `[Plurality { id: BodyId::Index(xcm::body::KILL_SWITCH_INDEX), part: Voice },
/// GeneralIndex(level)]`, with one of these levels.
pub mod kill_switch {
	/// The Fellowship's bots.
	pub const BOT_LEVEL: u8 = 1;
	/// The Fellowship's responders: the first humans, about 15% of rank 3+.
	pub const RESPONDERS_LEVEL: u8 = 2;
	/// The Fellowship's confirm track, about 45% of rank 3+.
	pub const CONFIRM_LEVEL: u8 = 3;
}

/// Fellowship-related constants.
pub mod fellowship {
	use core::marker::PhantomData;
	use frame_support::traits::{Contains, Get};
	use xcm::latest::prelude::*;

	/// Fellowship Fellows rank (rank 3). The minimum rank with Fellowship privileges
	/// in XCM location filters. Used with `GeneralIndex` in XCM locations.
	pub const FELLOWS_RANK: u128 = 3;
	/// Fellowship Architects rank (rank 4). Used with `GeneralIndex` in XCM locations.
	pub const ARCHITECTS_RANK: u128 = 4;

	/// Matches Fellowship voice locations in both legacy and new (rank-qualified) formats.
	///
	/// - Legacy: `[Prefix, Plurality { id: Technical, part: Voice }]`
	/// - New: `[Prefix, Plurality { id: Technical, part: Voice }, GeneralIndex(rank)]` where `rank
	///   >= FELLOWS_RANK`
	///
	/// Use this as a drop-in replacement for `IsVoiceOfBody<Prefix, FellowsBodyId>` in dispatch
	/// origin checks to support the new rank-qualified Fellowship XCM locations.
	pub struct IsFellowshipVoice<Prefix>(PhantomData<Prefix>);
	impl<Prefix: Get<Location>> Contains<Location> for IsFellowshipVoice<Prefix> {
		fn contains(l: &Location) -> bool {
			let prefix = Prefix::get();
			let (prefix_parents, prefix_junctions) = prefix.unpack();
			let (parents, junctions) = l.unpack();
			if parents != prefix_parents {
				return false;
			}
			if !junctions.starts_with(prefix_junctions) {
				return false;
			}
			match &junctions[prefix_junctions.len()..] {
				// Legacy format: just Plurality{Technical, Voice}
				[Plurality { id: BodyId::Technical, part: BodyPart::Voice }] => true,
				// New format: Plurality{Technical, Voice} + GeneralIndex(rank >= FELLOWS_RANK)
				[Plurality { id: BodyId::Technical, part: BodyPart::Voice }, GeneralIndex(rank)]
					if *rank >= FELLOWS_RANK =>
					true,
				_ => false,
			}
		}
	}
}

/// System Parachains.
pub mod system_parachain {
	use frame_support::parameter_types;
	use polkadot_primitives::Id as ParaId;
	use xcm_builder::IsChildSystemParachain;

	parameter_types! {
		pub AssetHubParaId: ParaId = ASSET_HUB_ID.into();
		pub PeopleParaId: ParaId = PEOPLE_ID.into();
	}

	/// Asset Hub parachain ID.
	pub const ASSET_HUB_ID: u32 = 1000;
	/// Collectives parachain ID.
	pub const COLLECTIVES_ID: u32 = 1001;
	/// Bridge Hub parachain ID.
	pub const BRIDGE_HUB_ID: u32 = 1002;
	/// People parachain ID.
	pub const PEOPLE_ID: u32 = 1004;
	/// Coretime Chain ID.
	pub const BROKER_ID: u32 = 1005;
	/// Bulletin parachain ID.
	pub const BULLETIN_ID: u32 = 1010;

	// System parachains from Polkadot point of view.
	pub type SystemParachains = IsChildSystemParachain<ParaId>;

	/// Coretime constants
	pub mod coretime {
		/// Coretime timeslice period in blocks
		/// WARNING: This constant is used across chains, so additional care should be taken
		/// when changing it.
		#[cfg(feature = "fast-runtime")]
		pub const TIMESLICE_PERIOD: u32 = 20;
		#[cfg(not(feature = "fast-runtime"))]
		pub const TIMESLICE_PERIOD: u32 = 80;

		/// The index of the `HrmpPara` pallet in the Coretime chain's runtime.
		/// WARNING: This constant is used across chains, so additional care should be taken
		/// when changing it.
		pub const HRMP_PARA_PALLET_INDEX: u8 = 61;
	}
}

/// Polkadot Treasury pallet instance.
pub const TREASURY_PALLET_ID: u8 = 19;

/// The index of the `HrmpRelay` pallet in this runtime.
/// WARNING: This constant is used across chains, so additional care should be taken when changing
/// it.
pub const HRMP_RELAY_PALLET_INDEX: u8 = 251;

/// Account-related.
pub mod account {
	use frame_support::PalletId;

	/// Accumulate-and-forward pallet ID. Derives the account on the relay and on system parachains
	/// that gathers sinks before they are forwarded to the DAP on Asset Hub.
	pub const ACCUMULATE_FORWARD_PALLET_ID: PalletId = PalletId(*b"acf/dott");
}

pub mod proxy {
	use pallet_remote_proxy::ProxyDefinition;
	use polkadot_primitives::{AccountId, BlakeTwo256, BlockNumber, Hash};
	use sp_runtime::traits::Convert;

	/// The type used to represent the kinds of proxying allowed.
	#[derive(
		Copy,
		Clone,
		Eq,
		PartialEq,
		Ord,
		PartialOrd,
		codec::Encode,
		codec::Decode,
		codec::DecodeWithMemTracking,
		core::fmt::Debug,
		codec::MaxEncodedLen,
		scale_info::TypeInfo,
		Default,
	)]
	pub enum ProxyType {
		#[default]
		Any = 0,
		NonTransfer = 1,
		Governance = 2,
		Staking = 3,
		// Skip 4 as it is now removed (was SudoBalances)
		// Skip 5 as it was IdentityJudgement
		CancelProxy = 6,
		Auction = 7,
		NominationPools = 8,
		ParaRegistration = 9,
	}

	/// Remote proxy interface that uses the relay chain as remote location.
	pub struct RemoteProxyInterface<LocalProxyType, ProxyDefinitionConverter>(
		core::marker::PhantomData<(LocalProxyType, ProxyDefinitionConverter)>,
	);

	impl<
			LocalProxyType,
			ProxyDefinitionConverter: Convert<
				ProxyDefinition<AccountId, ProxyType, BlockNumber>,
				Option<ProxyDefinition<AccountId, LocalProxyType, BlockNumber>>,
			>,
		> pallet_remote_proxy::RemoteProxyInterface<AccountId, LocalProxyType, BlockNumber>
		for RemoteProxyInterface<LocalProxyType, ProxyDefinitionConverter>
	{
		type RemoteAccountId = AccountId;

		type RemoteProxyType = ProxyType;

		type RemoteBlockNumber = BlockNumber;

		type RemoteHash = Hash;

		type RemoteHasher = BlakeTwo256;

		fn block_to_storage_root(
			validation_data: &polkadot_primitives::PersistedValidationData,
		) -> Option<(Self::RemoteBlockNumber, <Self::RemoteHasher as sp_core::Hasher>::Out)> {
			Some((validation_data.relay_parent_number, validation_data.relay_parent_storage_root))
		}

		fn local_to_remote_account_id(local: &AccountId) -> Option<Self::RemoteAccountId> {
			Some(local.clone())
		}

		fn remote_to_local_proxy_defintion(
			remote: ProxyDefinition<
				Self::RemoteAccountId,
				Self::RemoteProxyType,
				Self::RemoteBlockNumber,
			>,
		) -> Option<ProxyDefinition<AccountId, LocalProxyType, BlockNumber>> {
			ProxyDefinitionConverter::convert(remote)
		}

		#[cfg(feature = "runtime-benchmarks")]
		fn create_remote_proxy_proof(
			caller: &AccountId,
			proxy: &AccountId,
		) -> (pallet_remote_proxy::RemoteProxyProof<Self::RemoteBlockNumber>, BlockNumber, Hash) {
			use codec::Encode;
			use sp_trie::TrieMut;

			let (mut db, mut root) = sp_trie::MemoryDB::<BlakeTwo256>::default_with_root();
			let mut trie =
				sp_trie::TrieDBMutBuilder::<sp_trie::LayoutV1<_>>::new(&mut db, &mut root).build();

			let proxy_definition =
				alloc::vec![ProxyDefinition::<AccountId, ProxyType, BlockNumber> {
					delegate: caller.clone(),
					proxy_type: ProxyType::default(),
					delay: 0,
				}];

			trie.insert(&Self::proxy_definition_storage_key(proxy), &proxy_definition.encode())
				.unwrap();
			drop(trie);

			(
				pallet_remote_proxy::RemoteProxyProof::RelayChain {
					proof: db.drain().into_values().map(|d| d.0).collect(),
					block: 1,
				},
				1,
				root,
			)
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{
		currency::{CENTS, DOLLARS, MILLICENTS},
		fee::WeightToFee,
		fellowship::{IsFellowshipVoice, ARCHITECTS_RANK, FELLOWS_RANK},
		proxy::ProxyType,
		time::YEARS,
	};
	use crate::weights::ExtrinsicBaseWeight;
	use codec::{Decode, DecodeWithMemTracking, Encode};
	use frame_support::weights::WeightToFee as WeightToFeeT;
	use polkadot_runtime_common::MAXIMUM_BLOCK_WEIGHT;

	#[test]
	// Test that the fee for `MAXIMUM_BLOCK_WEIGHT` of weight has sane bounds.
	fn full_block_fee_is_correct() {
		// A full block should cost between 10 and 100 DOLLARS.
		let full_block = WeightToFee::weight_to_fee(&MAXIMUM_BLOCK_WEIGHT);
		assert!(full_block >= 10 * DOLLARS);
		assert!(full_block <= 100 * DOLLARS);
	}

	#[test]
	// This function tests that the fee for `ExtrinsicBaseWeight` of weight is correct
	fn extrinsic_base_fee_is_correct() {
		// `ExtrinsicBaseWeight` should cost 1/10 of a CENT
		println!("Base: {}", ExtrinsicBaseWeight::get());
		let x = WeightToFee::weight_to_fee(&ExtrinsicBaseWeight::get());
		let y = CENTS / 10;
		assert!(x.max(y) - x.min(y) < MILLICENTS);
	}

	#[derive(
		Copy,
		Clone,
		Eq,
		PartialEq,
		Ord,
		PartialOrd,
		Encode,
		Decode,
		DecodeWithMemTracking,
		sp_runtime::Debug,
	)]
	pub enum OldProxyType {
		Any,
		NonTransfer,
		Governance,
		Staking,
		SudoBalances,
		IdentityJudgement,
	}

	#[test]
	fn proxy_type_decodes_correctly() {
		for (i, j) in vec![
			(OldProxyType::Any, ProxyType::Any),
			(OldProxyType::NonTransfer, ProxyType::NonTransfer),
			(OldProxyType::Governance, ProxyType::Governance),
			(OldProxyType::Staking, ProxyType::Staking),
		]
		.into_iter()
		{
			assert_eq!(i.encode(), j.encode());
		}
		assert!(ProxyType::decode(&mut &OldProxyType::SudoBalances.encode()[..]).is_err());
		assert!(ProxyType::decode(&mut &OldProxyType::IdentityJudgement.encode()[..]).is_err());
	}

	#[test]
	fn years_constant_does_not_round() {
		// Years should be 60 * 60 * 24 * 365.25 / 6 = 5259600
		assert_eq!(YEARS, 5259600);
	}

	mod is_fellowship_voice {
		use super::*;
		use frame_support::{parameter_types, traits::Contains};
		use xcm::latest::prelude::*;

		parameter_types! {
			pub Prefix: Location = Location::new(1, [Parachain(1001)]);
		}

		type TestFilter = IsFellowshipVoice<Prefix>;

		#[test]
		fn matches_legacy_format() {
			let loc = Location::new(
				1,
				[Parachain(1001), Plurality { id: BodyId::Technical, part: BodyPart::Voice }],
			);
			assert!(TestFilter::contains(&loc));
		}

		#[test]
		fn matches_new_format_fellows_rank() {
			let loc = Location::new(
				1,
				[
					Parachain(1001),
					Plurality { id: BodyId::Technical, part: BodyPart::Voice },
					GeneralIndex(FELLOWS_RANK),
				],
			);
			assert!(TestFilter::contains(&loc));
		}

		#[test]
		fn matches_new_format_architects_rank() {
			let loc = Location::new(
				1,
				[
					Parachain(1001),
					Plurality { id: BodyId::Technical, part: BodyPart::Voice },
					GeneralIndex(ARCHITECTS_RANK),
				],
			);
			assert!(TestFilter::contains(&loc));
		}

		#[test]
		fn rejects_insufficient_rank() {
			let loc = Location::new(
				1,
				[
					Parachain(1001),
					Plurality { id: BodyId::Technical, part: BodyPart::Voice },
					GeneralIndex(2),
				],
			);
			assert!(!TestFilter::contains(&loc));
		}

		#[test]
		fn rejects_wrong_body_id() {
			let loc = Location::new(
				1,
				[Parachain(1001), Plurality { id: BodyId::Administration, part: BodyPart::Voice }],
			);
			assert!(!TestFilter::contains(&loc));
		}

		#[test]
		fn rejects_wrong_prefix() {
			let loc = Location::new(
				1,
				[Parachain(9999), Plurality { id: BodyId::Technical, part: BodyPart::Voice }],
			);
			assert!(!TestFilter::contains(&loc));
		}

		#[test]
		fn rejects_wrong_parents() {
			let loc =
				Location::new(0, [Plurality { id: BodyId::Technical, part: BodyPart::Voice }]);
			assert!(!TestFilter::contains(&loc));
		}
	}
}
