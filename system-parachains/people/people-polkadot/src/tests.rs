// Copyright (C) Parity Technologies and the various Polkadot contributors, see Contributions.md
// for a list of specific contributors.
// SPDX-License-Identifier: Apache-2.0

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use crate::{
	assets::hollar::HOLLAR_UNITS,
	xcm_config::{AssetHubLocation, LocationToAccountId, RelayChainLocation},
	AccumulateForward, Balances, Block, DotWeightToFee as WeightToFee, ExistentialDeposit,
	Identity, Runtime, RuntimeCall, RuntimeOrigin, SessionKeys,
};
use codec::Encode;
use cumulus_primitives_core::relay_chain::AccountId;
use sp_core::crypto::Ss58Codec;
use xcm::prelude::*;
use xcm_runtime_apis::conversions::LocationToAccountHelper;

use frame_support::{assert_err, assert_noop, assert_ok};
use parachains_runtimes_test_utils::GovernanceOrigin;
use sp_runtime::{Either, MultiAddress};

const ALICE: [u8; 32] = [1u8; 32];

#[test]
fn location_conversion_works() {
	let alice_32 = AccountId32 { network: None, id: AccountId::from(ALICE).into() };
	let bob_20 = AccountKey20 { network: None, key: [123u8; 20] };

	// the purpose of hardcoded values is to catch an unintended location conversion logic change.
	struct TestCase {
		description: &'static str,
		location: Location,
		expected_account_id_str: &'static str,
	}

	let test_cases = vec![
		// DescribeTerminus
		TestCase {
			description: "DescribeTerminus Parent",
			location: Location::new(1, Here),
			expected_account_id_str: "5Dt6dpkWPwLaH4BBCKJwjiWrFVAGyYk3tLUabvyn4v7KtESG",
		},
		TestCase {
			description: "DescribeTerminus Sibling",
			location: Location::new(1, [Parachain(1111)]),
			expected_account_id_str: "5Eg2fnssmmJnF3z1iZ1NouAuzciDaaDQH7qURAy3w15jULDk",
		},
		// DescribePalletTerminal
		TestCase {
			description: "DescribePalletTerminal Parent",
			location: Location::new(1, [PalletInstance(50)]),
			expected_account_id_str: "5CnwemvaAXkWFVwibiCvf2EjqwiqBi29S5cLLydZLEaEw6jZ",
		},
		TestCase {
			description: "DescribePalletTerminal Sibling",
			location: Location::new(1, [Parachain(1111), PalletInstance(50)]),
			expected_account_id_str: "5GFBgPjpEQPdaxEnFirUoa51u5erVx84twYxJVuBRAT2UP2g",
		},
		// DescribeAccountId32Terminal
		TestCase {
			description: "DescribeAccountId32Terminal Parent",
			location: Location::new(1, [alice_32]),
			expected_account_id_str: "5DN5SGsuUG7PAqFL47J9meViwdnk9AdeSWKFkcHC45hEzVz4",
		},
		TestCase {
			description: "DescribeAccountId32Terminal Sibling",
			location: Location::new(1, [Parachain(1111), alice_32]),
			expected_account_id_str: "5DGRXLYwWGce7wvm14vX1Ms4Vf118FSWQbJkyQigY2pfm6bg",
		},
		// DescribeAccountKey20Terminal
		TestCase {
			description: "DescribeAccountKey20Terminal Parent",
			location: Location::new(1, [bob_20]),
			expected_account_id_str: "5CJeW9bdeos6EmaEofTUiNrvyVobMBfWbdQvhTe6UciGjH2n",
		},
		TestCase {
			description: "DescribeAccountKey20Terminal Sibling",
			location: Location::new(1, [Parachain(1111), bob_20]),
			expected_account_id_str: "5CE6V5AKH8H4rg2aq5KMbvaVUDMumHKVPPQEEDMHPy3GmJQp",
		},
		// DescribeTreasuryVoiceTerminal
		TestCase {
			description: "DescribeTreasuryVoiceTerminal Parent",
			location: Location::new(1, [Plurality { id: BodyId::Treasury, part: BodyPart::Voice }]),
			expected_account_id_str: "5CUjnE2vgcUCuhxPwFoQ5r7p1DkhujgvMNDHaF2bLqRp4D5F",
		},
		TestCase {
			description: "DescribeTreasuryVoiceTerminal Sibling",
			location: Location::new(
				1,
				[Parachain(1111), Plurality { id: BodyId::Treasury, part: BodyPart::Voice }],
			),
			expected_account_id_str: "5G6TDwaVgbWmhqRUKjBhRRnH4ry9L9cjRymUEmiRsLbSE4gB",
		},
		// DescribeBodyTerminal
		TestCase {
			description: "DescribeBodyTerminal Parent",
			location: Location::new(1, [Plurality { id: BodyId::Unit, part: BodyPart::Voice }]),
			expected_account_id_str: "5EBRMTBkDisEXsaN283SRbzx9Xf2PXwUxxFCJohSGo4jYe6B",
		},
		TestCase {
			description: "DescribeBodyTerminal Sibling",
			location: Location::new(
				1,
				[Parachain(1111), Plurality { id: BodyId::Unit, part: BodyPart::Voice }],
			),
			expected_account_id_str: "5DBoExvojy8tYnHgLL97phNH975CyT45PWTZEeGoBZfAyRMH",
		},
	];

	for tc in test_cases {
		let expected =
			AccountId::from_string(tc.expected_account_id_str).expect("Invalid AccountId string");

		let got = LocationToAccountHelper::<AccountId, LocationToAccountId>::convert_location(
			tc.location.into(),
		)
		.unwrap();

		assert_eq!(got, expected, "{}", tc.description);
	}
}

#[test]
fn xcm_payment_api_works() {
	parachains_runtimes_test_utils::test_cases::xcm_payment_api_with_native_token_works::<
		Runtime,
		RuntimeCall,
		RuntimeOrigin,
		Block,
		WeightToFee<Runtime>,
	>();
}

/// XCM execution fees can be paid in any asset governance registered a rate for, at that rate.
/// HOLLAR is the first such asset, but nothing here is specific to it.
#[test]
fn xcm_execution_fees_can_be_paid_in_any_asset_with_a_registered_rate() {
	use crate::{
		xcm_config::{RelayLocation, XcmConfig},
		AssetRate, Assets as AssetsPallet, PolkadotXcm,
	};
	use frame_support::weights::WeightToFee as WeightToFeeT;
	use parachains_runtimes_test_utils::ExtBuilder;
	use sp_runtime::FixedU128;
	use xcm_runtime_apis::fees::runtime_decl_for_xcm_payment_api::XcmPaymentApi;

	// An asset worth 4 DOT apiece, and one governance never registered a rate for.
	let rated = Location::new(1, [Parachain(2034), GeneralIndex(222)]);
	let unrated = Location::new(1, [Parachain(2034), GeneralIndex(333)]);
	let rate = FixedU128::from_u32(4);

	ExtBuilder::<Runtime>::default().build().execute_with(|| {
		assert_ok!(AssetsPallet::force_create(
			RuntimeOrigin::root(),
			rated.clone(),
			AccountId::from(ALICE).into(),
			true,
			1,
		));
		assert_ok!(AssetRate::create(RuntimeOrigin::root(), Box::new(rated.clone()), rate));

		// Execution fees are priced in DOT, then converted at the registered rate.
		let weight = Weight::from_parts(1_000_000_000, 10_000);
		let native_fee = WeightToFee::<Runtime>::weight_to_fee(&weight);
		type Trader = <XcmConfig as xcm_executor::Config>::Trader;
		assert_eq!(
			PolkadotXcm::query_weight_to_asset_fee::<Trader>(weight, AssetId(rated.clone()).into())
				.unwrap(),
			native_fee / 4,
		);
		// An asset without a rate buys no execution.
		assert!(PolkadotXcm::query_weight_to_asset_fee::<Trader>(
			weight,
			AssetId(unrated.clone()).into()
		)
		.is_err());

		// And the runtime API advertises DOT and every rated asset, nothing else.
		let acceptable = Runtime::query_acceptable_payment_assets(XCM_VERSION).unwrap();
		assert_eq!(
			acceptable,
			vec![
				VersionedAssetId::from(AssetId(RelayLocation::get())),
				VersionedAssetId::from(AssetId(rated)),
			],
		);
	});
}

#[test]
fn governance_authorize_upgrade_works() {
	use polkadot_runtime_constants::system_parachain::COLLECTIVES_ID;

	// no - random non-system para
	assert_err!(
		parachains_runtimes_test_utils::test_cases::can_governance_authorize_upgrade::<
			Runtime,
			RuntimeOrigin,
		>(GovernanceOrigin::Location(Location::new(1, Parachain(12334)))),
		Either::Right(InstructionError { index: 0, error: XcmError::Barrier })
	);
	// no - random system para
	assert_err!(
		parachains_runtimes_test_utils::test_cases::can_governance_authorize_upgrade::<
			Runtime,
			RuntimeOrigin,
		>(GovernanceOrigin::Location(Location::new(1, Parachain(1765)))),
		Either::Right(InstructionError { index: 0, error: XcmError::Barrier })
	);

	// no - Collectives
	assert_err!(
		parachains_runtimes_test_utils::test_cases::can_governance_authorize_upgrade::<
			Runtime,
			RuntimeOrigin,
		>(GovernanceOrigin::Location(Location::new(1, Parachain(COLLECTIVES_ID)))),
		Either::Right(InstructionError { index: 0, error: XcmError::Barrier })
	);
	// no - Collectives Voice of Fellows plurality
	assert_err!(
		parachains_runtimes_test_utils::test_cases::can_governance_authorize_upgrade::<
			Runtime,
			RuntimeOrigin,
		>(GovernanceOrigin::LocationAndDescendOrigin(
			Location::new(1, Parachain(COLLECTIVES_ID)),
			Plurality { id: BodyId::Technical, part: BodyPart::Voice }.into()
		)),
		Either::Right(InstructionError { index: 2, error: XcmError::BadOrigin })
	);

	// ok - relaychain
	assert_ok!(parachains_runtimes_test_utils::test_cases::can_governance_authorize_upgrade::<
		Runtime,
		RuntimeOrigin,
	>(GovernanceOrigin::Location(RelayChainLocation::get())));

	// ok - AssetHub
	assert_ok!(parachains_runtimes_test_utils::test_cases::can_governance_authorize_upgrade::<
		Runtime,
		RuntimeOrigin,
	>(GovernanceOrigin::Location(AssetHubLocation::get())));
}

/// The transaction extension pipeline is versioned: version 0 is the pipeline that predates the
/// Individuality deployment and must stay frozen so already-built signers keep working, version 1
/// carries the Individuality origin modifiers shipped in 2.5.0, and version 2 adds the Score and
/// Honour origin modifiers on top of version 1.
///
/// This pins the identifiers of version 0 in order, that version 1 is version 0 plus the
/// Individuality extensions, and that version 2 is version 1 plus the Score and Honour extensions.
/// Any reordering of a released version breaks live signers, so a new pipeline must be added as a
/// new version rather than by amending an existing one.
#[test]
fn transaction_extension_versions_are_stable() {
	use sp_runtime::traits::{Pipeline, PipelineMetadataBuilder, TransactionExtension};

	let v0: Vec<&str> = <crate::TxExtensionV0 as TransactionExtension<RuntimeCall>>::metadata()
		.into_iter()
		.map(|m| m.identifier)
		.collect();
	assert_eq!(
		v0,
		vec![
			"AuthorizeCall",
			"CheckNonZeroSender",
			"CheckSpecVersion",
			"CheckTxVersion",
			"CheckGenesis",
			"CheckMortality",
			"CheckNonce",
			"CheckWeight",
			"ChargeAssetTxPayment",
			"CheckMetadataHash",
			"StorageWeightReclaim",
		],
	);

	// Versions 1 and 2 must be advertised in the metadata, otherwise no wallet can construct them.
	let mut builder = PipelineMetadataBuilder::new();
	<crate::TxExtensionOtherVersions as Pipeline<RuntimeCall>>::build_metadata(&mut builder);
	let identifiers = |version: u8| -> Vec<&str> {
		builder
			.by_version
			.get(&version)
			.unwrap_or_else(|| panic!("extension version {version} must be advertised"))
			.iter()
			.map(|i| builder.in_versions[*i as usize].identifier)
			.collect()
	};
	let v1 = identifiers(1);
	let v2 = identifiers(2);
	assert_eq!(builder.by_version.len(), 2, "only versions 1 and 2 live outside version 0");

	// Version 1 is version 0 plus the Individuality pipeline: same non-Individuality identifiers,
	// in the same relative order.
	let indiv = [
		"UnitTransactionExtension",
		"VerifyMultiSignature",
		"AsPerson",
		"PeopleLiteAuth",
		"AsMember",
		"AsCoinage",
		"AsResources",
		"RestrictOrigins",
	];
	let v1_without_indiv: Vec<&str> = v1.iter().copied().filter(|id| !indiv.contains(id)).collect();
	assert_eq!(v1_without_indiv, v0, "version 1 must extend version 0, not reshuffle it");
	for id in indiv {
		assert!(v1.contains(&id), "version 1 must carry `{id}`");
	}

	// Version 2 is version 1 plus the Score and Honour origin modifiers, without the unit
	// extension.
	let v2_additions = ["ScoreAsParticipant", "HonourAuth"];
	let v2_without_new: Vec<&str> =
		v2.iter().copied().filter(|id| !v2_additions.contains(id)).collect();
	let v1_without_unit: Vec<&str> =
		v1.iter().copied().filter(|id| *id != "UnitTransactionExtension").collect();
	assert_eq!(
		v2_without_new, v1_without_unit,
		"version 2 must extend version 1, not reshuffle it"
	);
	for id in v2_additions {
		assert!(v2.contains(&id), "version 2 must carry `{id}`");
	}
}

#[test]
fn individuality_cross_runtime_pallet_indices_are_pinned() {
	use crate::{individuality::ASSET_HUB_MEMBERS_SUBSCRIBER_INDEX, MembersNotifier};
	use asset_hub_polkadot_runtime::individuality::RingRootsNotifierEndpoint;
	use frame_support::traits::PalletInfoAccess;

	assert_eq!(MembersNotifier::index(), 69);
	assert_eq!(RingRootsNotifierEndpoint::get().pallet_index, MembersNotifier::index() as u8,);
	assert_eq!(asset_hub_polkadot_runtime::MembersSubscriber::index(), 97);
	assert_eq!(
		ASSET_HUB_MEMBERS_SUBSCRIBER_INDEX,
		asset_hub_polkadot_runtime::MembersSubscriber::index() as u8,
	);
	// The copy each runtime keeps of these two is checked in
	// `nft_claim_credit_settings_match_asset_hub`.
	assert_eq!(crate::NftCredits::index(), 57);
	assert_eq!(asset_hub_polkadot_runtime::NftClaims::index(), 96);
}

/// NFT claim credits cross between this chain and Asset Hub Polkadot: credit trees go there and
/// tree deletions come back. Each runtime keeps its own copy of the other's pallet index, message
/// bounds and claim deadline, and only this test holds the two copies together.
#[test]
fn nft_claim_credit_settings_match_asset_hub() {
	use crate::NftCredits;
	use asset_hub_polkadot_runtime::Runtime as AssetHub;
	use frame_support::traits::{Get, PalletInfoAccess};
	use indiv_pallet_nft_claims::Config as ClaimsConfig;
	use indiv_pallet_nft_credits::Config as CreditsConfig;
	use polkadot_runtime_constants::system_parachain::{ASSET_HUB_ID, PEOPLE_ID};

	// Each chain addresses the other chain, and the pallet there by its index.
	let claims_para_id: u32 = <Runtime as CreditsConfig>::NftClaimsParaId::get().into();
	assert_eq!(claims_para_id, ASSET_HUB_ID);
	let claims_pallet_index: u8 = <Runtime as CreditsConfig>::NftClaimsPalletIndex::get();
	assert_eq!(claims_pallet_index, asset_hub_polkadot_runtime::NftClaims::index() as u8);
	let game_chain: Location = <AssetHub as ClaimsConfig>::GameChainLocation::get();
	assert_eq!(game_chain, Location::new(1, [Parachain(PEOPLE_ID)]));
	let credits_pallet_index: u8 = <AssetHub as ClaimsConfig>::GameChainPalletIndex::get();
	assert_eq!(credits_pallet_index, NftCredits::index() as u8);

	// A message over the receiver's bound fails to decode there.
	let trees_sent: u32 = <Runtime as CreditsConfig>::MaxCreditTreesPerMessage::get();
	let trees_accepted: u32 = <AssetHub as ClaimsConfig>::MaxTreesPerMessage::get();
	assert!(trees_sent <= trees_accepted);
	let deletions_sent: u32 = <AssetHub as ClaimsConfig>::MaxTreeDeletionsPerMessage::get();
	let deletions_accepted: u32 = <Runtime as CreditsConfig>::MaxTreeDeletionsPerMessage::get();
	assert!(deletions_sent <= deletions_accepted);

	// This chain derives how long it keeps a root from the deadline Asset Hub gives a claimant.
	let claims_chain_ttl: u64 = <Runtime as CreditsConfig>::ClaimsChainTreeTtl::get();
	let tree_ttl: u64 = <AssetHub as ClaimsConfig>::TreeTtl::get();
	assert_eq!(claims_chain_ttl, tree_ttl);
}

/// The credits pallet names the claims pallet's call by index only. A full batch of credit trees,
/// encoded as this chain sends it, must decode on Asset Hub Polkadot as `receive_credit_trees`.
#[test]
fn asset_hub_decodes_the_credit_trees_this_chain_sends() {
	use codec::DecodeAll;
	use frame_support::{traits::Get, BoundedVec};
	use indiv_support::credit_trees::{
		CreditProofNode, CreditTreeBatch, CreditTreeDelivery, NftClaimCreditTree,
	};

	type MaxTrees = <Runtime as indiv_pallet_nft_credits::Config>::MaxCreditTreesPerMessage;
	/// The call index of `receive_credit_trees` that `indiv-pallet-nft-credits` encodes.
	const RECEIVE_CREDIT_TREES: u8 = 0;

	// GIVEN the largest batch this chain sends.
	let delivery = |block: u32| CreditTreeDelivery {
		sequence: Some(block.into()),
		block,
		tree: NftClaimCreditTree {
			game_index: 0,
			root: CreditProofNode([1u8; 32]),
			leaf_count: 3,
			timestamp: 1_000_000,
		},
	};
	let max_trees: u32 = MaxTrees::get();
	let sent = CreditTreeBatch::<MaxTrees> {
		source_time: 1_000_000,
		trees: BoundedVec::truncate_from((0..max_trees).map(delivery).collect()),
	};
	let claims_pallet_index: u8 =
		<Runtime as indiv_pallet_nft_credits::Config>::NftClaimsPalletIndex::get();
	let encoded = (claims_pallet_index, RECEIVE_CREDIT_TREES, &sent).encode();

	// WHEN Asset Hub decodes it.
	let call = asset_hub_polkadot_runtime::RuntimeCall::decode_all(&mut &encoded[..])
		.expect("Asset Hub decodes the call this chain sends");

	// THEN it is the call that stores the trees, with every tree of the batch.
	let asset_hub_polkadot_runtime::RuntimeCall::NftClaims(
		indiv_pallet_nft_claims::Call::receive_credit_trees { batch: received },
	) = call
	else {
		panic!("the call decoded as {call:?}");
	};
	assert_eq!(received.encode(), sent.encode());
}

/// The claims pallet names this chain's call by index only. A full list of tree deletions,
/// encoded as Asset Hub Polkadot sends it, must decode here as `receive_tree_deletions`.
#[test]
fn the_tree_deletions_asset_hub_sends_decode_here() {
	use asset_hub_polkadot_runtime::Runtime as AssetHub;
	use codec::DecodeAll;
	use frame_support::{traits::Get, BoundedVec};

	type MaxDeletions = <AssetHub as indiv_pallet_nft_claims::Config>::MaxTreeDeletionsPerMessage;
	/// The call index of `receive_tree_deletions` that `indiv-pallet-nft-claims` encodes.
	const RECEIVE_TREE_DELETIONS: u8 = 20;

	// GIVEN the longest list of deletions Asset Hub sends.
	let max_deletions: u32 = MaxDeletions::get();
	let sent: BoundedVec<u32, MaxDeletions> =
		BoundedVec::truncate_from((0..max_deletions).collect());
	let credits_pallet_index: u8 =
		<AssetHub as indiv_pallet_nft_claims::Config>::GameChainPalletIndex::get();
	let encoded = (credits_pallet_index, RECEIVE_TREE_DELETIONS, &sent).encode();

	// WHEN this chain decodes it.
	let call = RuntimeCall::decode_all(&mut &encoded[..])
		.expect("this chain decodes the call Asset Hub sends");

	// THEN it is the call that deletes the roots, with every block of the list.
	let RuntimeCall::NftCredits(indiv_pallet_nft_credits::Call::receive_tree_deletions {
		blocks: received,
	}) = call
	else {
		panic!("the call decoded as {call:?}");
	};
	assert_eq!(received.into_inner(), sent.into_inner());
}

/// Whoever may delete a credit root can strand a credit inside its claim deadline, so only Asset
/// Hub Polkadot, where the credits are claimed, may.
#[test]
fn only_asset_hub_deletes_a_credit_root() {
	use crate::{NftCredits, RuntimeGenesisConfig};
	use frame_support::BoundedVec;
	use indiv_pallet_nft_credits::{NftClaimCreditRoots, RootExpiries};
	use indiv_support::credit_trees::{CreditProofNode, ExpiryTimestamp, NftClaimCreditTree};
	use polkadot_runtime_constants::system_parachain::ASSET_HUB_ID;
	use sp_runtime::{BuildStorage, DispatchError};

	const BLOCK: u32 = 42;
	const TIMESTAMP: u32 = 1_000_000;

	let sibling = |para_id: u32| -> RuntimeOrigin {
		cumulus_pallet_xcm::Origin::SiblingParachain(para_id.into()).into()
	};
	let blocks = || BoundedVec::truncate_from(vec![BLOCK]);

	let mut ext = sp_io::TestExternalities::new(
		RuntimeGenesisConfig::default().build_storage().expect("runtime genesis builds"),
	);
	ext.execute_with(|| {
		// GIVEN a recorded credit root.
		NftCredits::record_credit_root_for_tests(
			BLOCK,
			NftClaimCreditTree {
				game_index: 0,
				root: CreditProofNode([1u8; 32]),
				leaf_count: 3,
				timestamp: TIMESTAMP,
			},
		);

		// WHEN another sibling, the relay chain or Root asks to delete it.
		// THEN the call is refused and the root stays.
		for origin in [
			sibling(ASSET_HUB_ID + 1),
			cumulus_pallet_xcm::Origin::Relay.into(),
			RuntimeOrigin::root(),
		] {
			assert_noop!(
				NftCredits::receive_tree_deletions(origin, blocks()),
				DispatchError::BadOrigin
			);
		}
		assert!(NftClaimCreditRoots::<Runtime>::contains_key(BLOCK));

		// WHEN Asset Hub asks.
		assert_ok!(NftCredits::receive_tree_deletions(sibling(ASSET_HUB_ID), blocks()));

		// THEN the root and its expiry entry are gone.
		assert!(!NftClaimCreditRoots::<Runtime>::contains_key(BLOCK));
		assert!(!RootExpiries::<Runtime>::contains_key(ExpiryTimestamp::from(TIMESTAMP), BLOCK));
	});
}

/// `MaxCreditBlocksPerClaimant` counts tree blocks while `AwardRetentionTtl` counts seconds, so
/// the two only agree at an assumed game cadence. This pins the one-game-a-week assumption the
/// bound is sized for: change the schedule assumption, the retention window or the group and
/// round bounds, and this fails rather than the index evicting blocks whose credits are still
/// claimable.
///
/// The benchmarking build widens the group and round bounds, so this only holds without it.
#[cfg(not(feature = "runtime-benchmarks"))]
#[test]
fn credit_blocks_index_spans_the_award_retention_window() {
	use frame_support::traits::Get;

	const GAME_PERIOD_SECONDS: u64 = 7 * 24 * 60 * 60;
	// The attendance backfill and the tenure claim each award in one call, whose credits can
	// spill into the next block.
	const BACKFILL_AND_TENURE_BLOCKS: u32 = 4;

	let group_size = <<Runtime as indiv_pallet_game::Config>::MaxGroupSize as Get<u32>>::get();
	let rounds = <<Runtime as indiv_pallet_game::Config>::MaxRounds as Get<u32>>::get();
	// Each report of a co-player in each round can land in a block of its own.
	let per_game = (group_size - 1) * rounds + BACKFILL_AND_TENURE_BLOCKS;

	let ttl = <<Runtime as indiv_pallet_nft_credits::Config>::AwardRetentionTtl as Get<u64>>::get();
	let games = ttl.div_ceil(GAME_PERIOD_SECONDS) as u32;
	let needed = games * per_game;
	let bound =
		<<Runtime as indiv_pallet_nft_credits::Config>::MaxCreditBlocksPerClaimant as Get<u32>>::get();

	assert!(
		bound >= needed,
		"`MaxCreditBlocksPerClaimant` ({bound}) is below the {needed} tree blocks a claimant \
		 reaches over `AwardRetentionTtl`: {games} games of up to {per_game} blocks each",
	);
}

#[test]
fn asset_hub_subscription_whitelist_matches_asset_hub() {
	use crate::individuality::{
		asset_hub_subscription_whitelist, LitePeopleRingExponent, MembersFlexibleRingExponent,
	};
	use cumulus_primitives_core::ParaId;
	use frame_support::traits::PalletInfoAccess;
	use indiv_support::traits::{PEOPLE_IDENTIFIER, PEOPLE_LITE_IDENTIFIER};
	use polkadot_runtime_constants::system_parachain::ASSET_HUB_ID;

	let whitelist = asset_hub_subscription_whitelist();
	assert_eq!(whitelist.len(), 1);
	let entry = &whitelist[0];
	assert_eq!(entry.para_id, ParaId::from(ASSET_HUB_ID));
	assert_eq!(entry.pallet_index, asset_hub_polkadot_runtime::MembersSubscriber::index() as u8);
	assert_eq!(
		entry.collections,
		vec![
			(*PEOPLE_IDENTIFIER, MembersFlexibleRingExponent::get().exponent()),
			(*PEOPLE_LITE_IDENTIFIER, LitePeopleRingExponent::get().exponent()),
		],
	);
	assert!(entry.collections.windows(2).all(|pair| pair[0].0 < pair[1].0));
}

#[test]
fn individuality_deployment_order_guards_are_enforced() {
	use crate::{
		assets::hollar::HollarLocation, Assets, ChunksManager, Coinage, RuntimeGenesisConfig,
	};
	use indiv_support::traits::RingExponent;
	use sp_runtime::{transaction_validity::TransactionValidityError, BuildStorage};

	let mut ext = sp_io::TestExternalities::new(
		RuntimeGenesisConfig::default().build_storage().expect("runtime genesis builds"),
	);
	ext.execute_with(|| {
		// `add_chunks` is authorized only after its page hash is committed.
		assert!(matches!(
			ChunksManager::authorize_add_chunks(&RingExponent::R2e9, &0, &[]),
			Err(TransactionValidityError::Invalid(
				sp_runtime::transaction_validity::InvalidTransaction::Call
			))
		));

		// Coinage refuses an unregistered backing asset. Once governance funds the pallet account's
		// minimum balance, it can create sufficient instances for that backing asset.
		let stable = HollarLocation::get();
		assert_noop!(
			Coinage::create_sufficient_instance(
				RuntimeOrigin::root(),
				stable.clone(),
				HOLLAR_UNITS / 100,
			),
			indiv_pallet_coinage::Error::<Runtime>::UnknownAsset,
		);
		assert_ok!(Assets::force_create(
			RuntimeOrigin::root(),
			stable.clone(),
			AccountId::from(ALICE).into(),
			true,
			1,
		));
		assert_ok!(Assets::mint(
			RuntimeOrigin::signed(AccountId::from(ALICE)),
			stable.clone(),
			MultiAddress::Id(Coinage::pallet_account()),
			1,
		));
		assert_ok!(Coinage::create_sufficient_instance(
			RuntimeOrigin::root(),
			stable.clone(),
			HOLLAR_UNITS / 100,
		));
		assert_ok!(Coinage::create_sufficient_instance(
			RuntimeOrigin::root(),
			stable.clone(),
			HOLLAR_UNITS / 100,
		));
		let mut instances = Coinage::get_instance_ids(stable);
		instances.sort();
		assert_eq!(instances, vec![0, 1]);
	});
}

#[test]
fn bulletin_destination_is_governable_but_must_remain_a_sibling_parachain() {
	use crate::{
		individuality::BulletinDataStore,
		parameters::{dynamic_params, RuntimeParameters},
		Parameters, RuntimeGenesisConfig,
	};
	use sp_runtime::BuildStorage;

	let mut ext = sp_io::TestExternalities::new(
		RuntimeGenesisConfig::default().build_storage().expect("runtime genesis builds"),
	);
	ext.execute_with(|| {
		assert_ok!(Parameters::set_parameter(
			RuntimeOrigin::root(),
			RuntimeParameters::BulletinStorage(
				dynamic_params::bulletin_storage::Parameters::BulletinChainLocation(
					dynamic_params::bulletin_storage::BulletinChainLocation,
					Some(Location::parent()),
				),
			),
		));
		assert_eq!(
			BulletinDataStore::bulletin_chain_location(),
			Err(sp_runtime::DispatchError::Other(
				"Bulletin destination must be a sibling parachain"
			)),
		);
	});
}

#[test]
fn people_airdrops_context_is_an_account_context() {
	use crate::{individuality::AccountContexts, PeopleAirdrops, RuntimeGenesisConfig};
	use frame_support::traits::Contains;
	use sp_runtime::BuildStorage;

	let mut ext = sp_io::TestExternalities::new(
		RuntimeGenesisConfig::default().build_storage().expect("runtime genesis builds"),
	);
	ext.execute_with(|| {
		let airdrops = PeopleAirdrops::people_airdrops_context();
		assert!(AccountContexts::contains(&airdrops));
	});
}

/// `AccountIdToSr25519Public` cannot tell an sr25519 account from another kind, so the airdrop
/// pallet's VRF check is what keeps other accounts out of a draw.
///
/// There are some public keys of different types that can decode into an sr25519 key, so even a key
/// validity check alone would not be enough at the `AccountIdToSr25519Public` level.
#[test]
fn only_sr25519_accounts_enter_an_airdrop_with_an_account() {
	use crate::{individuality::AccountIdToSr25519Public, Airdrop, RuntimeGenesisConfig};
	use indiv_pallet_airdrop::{
		vrf::{transcript_for_event, VRF_EXPAND_CONTEXT},
		Airdrop as AirdropInterface, Error,
	};
	use sp_core::{crypto::VrfSecret, ed25519, sr25519, Pair as _};
	use sp_runtime::{traits::TryConvert, BuildStorage};

	let event_id = [7u8; 32];
	let as_public = |account: &AccountId| {
		AccountIdToSr25519Public::try_convert(account.clone())
			.expect("the conversion accepts any account")
	};
	// The best an account without an sr25519 secret can do: have some sr25519 key sign the
	// transcript the pallet builds for the account.
	let sign_for = |signer: &sr25519::Pair, account: &AccountId| {
		signer.vrf_sign(&transcript_for_event(&event_id, &as_public(account)).into_sign_data())
	};

	let owner = sr25519::Pair::from_seed(&[1u8; 32]);
	let attacker = sr25519::Pair::from_seed(&[2u8; 32]);

	let mut others = Vec::new();
	for index in 0u32..64 {
		let seed = sp_io::hashing::blake2_256(&index.to_le_bytes());
		// An ed25519 account, and an account derived from a hash, like a multisig or a pallet's.
		others.push(AccountId::from(ed25519::Pair::from_seed(&seed).public().0));
		others.push(AccountId::from(sp_io::hashing::blake2_256(&seed)));
	}

	let mut ext = sp_io::TestExternalities::new(
		RuntimeGenesisConfig::default().build_storage().expect("runtime genesis builds"),
	);
	ext.execute_with(|| {
		// An sr25519 account signing for itself passes the VRF check. The event does not exist,
		// which the pallet only finds out once it has a verified ticket to register.
		let account = AccountId::from(owner.public().0);
		assert_noop!(
			<Airdrop as AirdropInterface<_, _, _>>::participate_with_account(
				account.clone(),
				event_id,
				sign_for(&owner, &account),
			),
			Error::<Runtime>::UnknownEvent
		);
		// A signature by another key does not.
		assert_noop!(
			<Airdrop as AirdropInterface<_, _, _>>::participate_with_account(
				account.clone(),
				event_id,
				sign_for(&attacker, &account),
			),
			Error::<Runtime>::InvalidVrfProof
		);

		let mut valid_keys = 0;
		for account in &others {
			let signature = sign_for(&attacker, account);
			let transcript = transcript_for_event(&event_id, &as_public(account));
			// Deriving the VRF output only fails here when the account's bytes are not a valid
			// sr25519 public key, since the pre-output comes from a real signature.
			if as_public(account)
				.make_bytes::<32>(VRF_EXPAND_CONTEXT, &transcript, &signature.pre_output)
				.is_ok()
			{
				valid_keys += 1;
			}
			assert_noop!(
				<Airdrop as AirdropInterface<_, _, _>>::participate_with_account(
					account.clone(),
					event_id,
					signature,
				),
				Error::<Runtime>::InvalidVrfProof
			);
		}
		assert!(valid_keys > 0, "no account covered the case a key validity check lets through");
		assert!(valid_keys < others.len(), "no account covered the invalid key case");
	});
}

/// The Score and Game pallets check a person's and a lite person's origin against the score
/// context. Both extensions refuse an alias in a context outside these lists, so without it no
/// alias can sign up for a game.
#[test]
fn score_context_is_an_account_context_for_people_and_lite_people() {
	use crate::{
		individuality::{AccountContexts, LiteAccountContexts},
		RuntimeGenesisConfig, Score,
	};
	use frame_support::traits::Contains;
	use sp_runtime::BuildStorage;

	let mut ext = sp_io::TestExternalities::new(
		RuntimeGenesisConfig::default().build_storage().expect("runtime genesis builds"),
	);
	ext.execute_with(|| {
		let score = Score::score_context();
		assert!(AccountContexts::contains(&score));
		assert!(LiteAccountContexts::contains(&score));
	});
}

/// `RestrictedEntity` is a storage key of `indiv-pallet-origin-restriction`, so the encoding of
/// a released variant must not change. New variants go last.
#[test]
fn restricted_entity_encoding_is_stable() {
	use crate::individuality::RestrictedEntity;

	let account = AccountId::from(ALICE);
	let variants = [
		RestrictedEntity::PersonalAlias([0u8; 32]),
		RestrictedEntity::PersonalIdentity(0),
		RestrictedEntity::LitePerson(account.clone()),
		RestrictedEntity::LiteAlias([0u8; 32]),
		RestrictedEntity::StmtStoreHolder([0u8; 32]),
		RestrictedEntity::AccountParticipant(account),
	];
	for (index, variant) in variants.iter().enumerate() {
		assert_eq!(variant.encode()[0], index as u8, "{variant:?} changed its variant index");
	}
}

/// Only assets Asset Hub itself issues may be reserve transferred here from Asset Hub.
///
/// Accepting an asset from a chain that is not its real reserve gives it two reserves, and
/// `ReserveAssetDeposited` mints locally — so the impostor reserve can credit this chain with
/// holdings nobody is backing. The cases below are the ones that would actually hurt.
#[test]
fn only_asset_hub_native_assets_are_reserve_accepted_from_asset_hub() {
	use crate::{
		assets::hollar::{HollarLocation, HydrationLocation},
		xcm_config::TrustedReserves,
	};
	use frame_support::traits::ContainsPair;

	let asset_hub = AssetHubLocation::get();
	let hydration = HydrationLocation::get();
	let accepted = |asset: Location, from: &Location| {
		TrustedReserves::contains(&Asset { id: AssetId(asset), fun: Fungible(1) }, from)
	};
	// A trust backed asset (`pallet-assets` instance 50) and a pool token (instance 54) on AH.
	let ah_asset = Location::new(1, [Parachain(1000), PalletInstance(50), GeneralIndex(4242)]);
	let ah_pool_token = Location::new(1, [Parachain(1000), PalletInstance(54), GeneralIndex(7)]);

	// Asset Hub is the reserve for the assets it issues.
	assert!(accepted(ah_asset.clone(), &asset_hub));
	assert!(accepted(ah_pool_token, &asset_hub));

	// DOT must never arrive as a reserve asset: `FungibleTransactor` has no checking account, so
	// depositing it mints into `Balances`. DOT only ever arrives by teleport.
	assert!(!accepted(Location::parent(), &asset_hub));

	// HOLLAR has a reserve already — Hydration — and must not gain a second one.
	assert!(accepted(HollarLocation::get(), &hydration), "Hydration backs HOLLAR");
	assert!(!accepted(HollarLocation::get(), &asset_hub));

	// Neither may Asset Hub vouch for assets it merely custodies.
	assert!(!accepted(
		Location::new(2, [GlobalConsensus(NetworkId::Ethereum { chain_id: 1 })]),
		&asset_hub,
	));
	assert!(!accepted(Location::new(2, [GlobalConsensus(NetworkId::Kusama)]), &asset_hub));
	assert!(!accepted(Location::new(1, [Parachain(2000), GeneralIndex(1)]), &asset_hub));

	// And an Asset Hub asset is only accepted *from* Asset Hub.
	assert!(!accepted(ah_asset.clone(), &hydration));
	assert!(!accepted(ah_asset, &Location::parent()));
}

#[test]
fn asset_hub_technical_maintenance_voice_is_recognized() {
	use crate::RootOrTechnicalMaintenance;
	use frame_support::traits::EnsureOrigin;
	use polkadot_runtime_constants::{
		system_parachain::ASSET_HUB_ID, xcm::body::TECHNICAL_MAINTENANCE_INDEX,
	};

	let voice = |parachain: u32, body_index: u32| {
		RuntimeOrigin::from(pallet_xcm::Origin::Xcm(Location::new(
			1,
			[
				Parachain(parachain),
				Plurality { id: BodyId::Index(body_index), part: BodyPart::Voice },
			],
		)))
	};

	assert!(RootOrTechnicalMaintenance::ensure_origin(RuntimeOrigin::root()).is_ok());
	assert!(RootOrTechnicalMaintenance::ensure_origin(voice(
		ASSET_HUB_ID,
		TECHNICAL_MAINTENANCE_INDEX
	))
	.is_ok());

	assert!(RootOrTechnicalMaintenance::ensure_origin(voice(
		ASSET_HUB_ID + 1,
		TECHNICAL_MAINTENANCE_INDEX
	))
	.is_err());
	assert!(RootOrTechnicalMaintenance::ensure_origin(voice(
		ASSET_HUB_ID,
		TECHNICAL_MAINTENANCE_INDEX + 1
	))
	.is_err());
	assert!(RootOrTechnicalMaintenance::ensure_origin(RuntimeOrigin::signed(ALICE.into())).is_err());
}

#[test]
fn dynamic_parameter_origin_routes_keys_by_scope() {
	use crate::{
		parameters::{
			dynamic_params::{
				bulletin_storage, coinage, lite_personhood, origin_restriction, statement_storage,
			},
			DynamicParameterOrigin, RuntimeParameters, RuntimeParametersKey,
		},
		Parameters, RuntimeGenesisConfig,
	};
	use frame_support::traits::{EnsureOriginWithArg, Get};
	use polkadot_runtime_constants::{
		system_parachain::ASSET_HUB_ID, xcm::body::TECHNICAL_MAINTENANCE_INDEX,
	};
	use sp_runtime::{BuildStorage, DispatchError};

	// GIVEN the voice and a key of each scope.
	let technical_maintenance = RuntimeOrigin::from(pallet_xcm::Origin::Xcm(Location::new(
		1,
		[
			Parachain(ASSET_HUB_ID),
			Plurality { id: BodyId::Index(TECHNICAL_MAINTENANCE_INDEX), part: BodyPart::Voice },
		],
	)));
	use RuntimeParametersKey::*;
	let operational = [
		StatementStorage(statement_storage::StmtStoreSlotsPerPeriod.into()),
		StatementStorage(statement_storage::LiteStmtStoreSlotsPerPeriod.into()),
		StatementStorage(statement_storage::StmtStoreCleanupLimit.into()),
		StatementStorage(statement_storage::StmtStoreGraceWindow.into()),
		StatementStorage(statement_storage::NotificationSlotsPerPeriod.into()),
		StatementStorage(statement_storage::LiteNotificationSlotsPerPeriod.into()),
		StatementStorage(statement_storage::LitePersonStatementLimit.into()),
		StatementStorage(statement_storage::PersonStatementLimit.into()),
		StatementStorage(statement_storage::PlayerStatementLimit.into()),
		BulletinStorage(bulletin_storage::LongTermStorageClaimsPerPeriod.into()),
		BulletinStorage(bulletin_storage::LongTermStorageCleanupLimit.into()),
		BulletinStorage(bulletin_storage::LongTermStorageAllowanceForPeople.into()),
		BulletinStorage(bulletin_storage::LongTermStorageAllowanceForLitePeople.into()),
		OriginRestriction(origin_restriction::PeopleIdentityAndAliasAllowanceMax.into()),
		OriginRestriction(origin_restriction::PeopleIdentityAndAliasAllowanceRecovery.into()),
		OriginRestriction(origin_restriction::LitePeopleAllowanceMax.into()),
		OriginRestriction(origin_restriction::LitePeopleAllowanceRecovery.into()),
		OriginRestriction(origin_restriction::AccountParticipantAllowanceRecovery.into()),
		LitePersonhood(lite_personhood::RegistrationFee.into()),
		LitePersonhood(lite_personhood::PaidRegistrationThreshold.into()),
		LitePersonhood(lite_personhood::PaidRegistrationPeriod.into()),
		LitePersonhood(lite_personhood::PaidRegistrationsPerPeriod.into()),
		LitePersonhood(lite_personhood::MaxLitePeople.into()),
		StatementStorage(statement_storage::AccountsApiAllowance.into()),
		StatementStorage(statement_storage::NotificationAllowance.into()),
	];
	let root_only = [
		BulletinStorage(bulletin_storage::BulletinChainLocation.into()),
		BulletinStorage(bulletin_storage::BulletinTransactionStoragePalletIndex.into()),
		Coinage(coinage::LoadDepositPrice.into()),
		Coinage(coinage::InstanceCreationDeposit.into()),
		Coinage(coinage::MaximumAge.into()),
		Coinage(coinage::UnloadTokenAllowancePerTimePeriodForPeople.into()),
		Coinage(coinage::UnloadTokenAllowancePerTimePeriodForLitePeople.into()),
		Coinage(coinage::MaxFreeUnloadTokensPerTimePeriod.into()),
	];

	// THEN Root passes all, the voice only the operational keys.
	for key in operational.iter().chain(&root_only) {
		assert!(DynamicParameterOrigin::try_origin(RuntimeOrigin::root(), key).is_ok());
	}
	for key in &operational {
		assert!(DynamicParameterOrigin::try_origin(technical_maintenance.clone(), key).is_ok());
	}
	for key in &root_only {
		assert!(DynamicParameterOrigin::try_origin(technical_maintenance.clone(), key).is_err());
	}

	let mut ext = sp_io::TestExternalities::new(
		RuntimeGenesisConfig::default().build_storage().expect("runtime genesis builds"),
	);
	ext.execute_with(|| {
		// a quota is on the track, so the voice may set it.
		assert_ok!(Parameters::set_parameter(
			technical_maintenance.clone(),
			RuntimeParameters::StatementStorage(
				statement_storage::Parameters::StmtStoreSlotsPerPeriod(
					statement_storage::StmtStoreSlotsPerPeriod,
					Some(40),
				),
			),
		));
		assert_eq!(<statement_storage::StmtStoreSlotsPerPeriod as Get<u32>>::get(), 40);
		// The coinage settings are Root only, so the voice is refused.
		assert_noop!(
			Parameters::set_parameter(
				technical_maintenance,
				RuntimeParameters::Coinage(coinage::Parameters::InstanceCreationDeposit(
					coinage::InstanceCreationDeposit,
					Some(0),
				)),
			),
			DispatchError::BadOrigin,
		);
	});
}

#[test]
fn game_uses_the_configured_player_statement_limit() {
	use crate::{
		parameters::{dynamic_params::statement_storage, RuntimeParameters},
		Parameters,
	};
	use frame_support::traits::Get;
	use indiv_support::statement_allowance::BoundedStatementAllowance;
	use sp_runtime::DispatchError;
	use sp_statement_store::StatementAllowance;

	type PlayerLimit = <Runtime as indiv_pallet_game::Config>::PlayerStatementLimit;
	let parameter = |value| {
		RuntimeParameters::StatementStorage(statement_storage::Parameters::PlayerStatementLimit(
			statement_storage::PlayerStatementLimit,
			value,
		))
	};

	sp_io::TestExternalities::default().execute_with(|| {
		let default = StatementAllowance { max_size: 24 * 1024, max_count: 24 };
		assert_eq!(PlayerLimit::get(), default);

		let updated = BoundedStatementAllowance { max_size: 32 * 1024, max_count: 30 };
		assert_noop!(
			Parameters::set_parameter(
				RuntimeOrigin::signed(ALICE.into()),
				parameter(Some(updated.clone()))
			),
			DispatchError::BadOrigin,
		);
		assert_ok!(Parameters::set_parameter(
			RuntimeOrigin::root(),
			parameter(Some(updated.clone()))
		));
		assert_eq!(PlayerLimit::get(), StatementAllowance::from(updated));

		assert_ok!(Parameters::set_parameter(RuntimeOrigin::root(), parameter(None)));
		assert_eq!(PlayerLimit::get(), default);
	});
}

#[test]
fn coinage_parameters_reach_the_pallet() {
	use crate::{
		parameters::{dynamic_params::coinage, RuntimeParameters},
		xcm_config::RelayLocation,
		Coinage, Parameters, RuntimeGenesisConfig, UNITS,
	};
	use sp_runtime::BuildStorage;

	let set = |parameter| {
		assert_ok!(Parameters::set_parameter(
			RuntimeOrigin::root(),
			RuntimeParameters::Coinage(parameter)
		));
	};

	let mut ext = sp_io::TestExternalities::new(
		RuntimeGenesisConfig::default().build_storage().expect("runtime genesis builds"),
	);
	ext.execute_with(|| {
		// GIVEN the defaults.
		assert_eq!(Coinage::get_load_deposit(), (RelayLocation::get(), UNITS / 10));
		assert_eq!(Coinage::get_maximum_age(), 16);
		assert_eq!(Coinage::get_unload_token_allowance_per_time_period_for_people(), 20 * UNITS);
		assert_eq!(
			Coinage::get_unload_token_allowance_per_time_period_for_lite_people(),
			10 * UNITS
		);
		assert_eq!(Coinage::get_max_free_unload_tokens_per_time_period(), 1000);

		// WHEN Root sets each parameter.
		set(coinage::Parameters::LoadDepositPrice(coinage::LoadDepositPrice, Some(UNITS)));
		set(coinage::Parameters::MaximumAge(coinage::MaximumAge, Some(32)));
		set(coinage::Parameters::UnloadTokenAllowancePerTimePeriodForPeople(
			coinage::UnloadTokenAllowancePerTimePeriodForPeople,
			Some(40 * UNITS),
		));
		set(coinage::Parameters::UnloadTokenAllowancePerTimePeriodForLitePeople(
			coinage::UnloadTokenAllowancePerTimePeriodForLitePeople,
			Some(0),
		));
		set(coinage::Parameters::MaxFreeUnloadTokensPerTimePeriod(
			coinage::MaxFreeUnloadTokensPerTimePeriod,
			Some(5),
		));

		// THEN coinage reads the new values.
		assert_eq!(Coinage::get_load_deposit(), (RelayLocation::get(), UNITS));
		assert_eq!(Coinage::get_maximum_age(), 32);
		assert_eq!(Coinage::get_unload_token_allowance_per_time_period_for_people(), 40 * UNITS);
		assert_eq!(Coinage::get_unload_token_allowance_per_time_period_for_lite_people(), 0);
		assert_eq!(Coinage::get_max_free_unload_tokens_per_time_period(), 5);

		// The maximum age is kept at 2 or more and the load deposit price non-zero.
		set(coinage::Parameters::MaximumAge(coinage::MaximumAge, Some(0)));
		set(coinage::Parameters::LoadDepositPrice(coinage::LoadDepositPrice, Some(0)));
		assert_eq!(Coinage::get_maximum_age(), 2);
		assert_eq!(Coinage::get_load_deposit().1, 1);
	});
}

#[test]
fn session_key_deposit_works() {
	system_parachains_test_utils::session_key_deposit_works::<Runtime>(|owner| {
		let generated = SessionKeys::generate(&owner.encode(), None);
		(generated.keys, generated.proof.encode())
	});
}

/// The extension version byte a general (v5) transaction selects for `TxExtensionV2`.
#[cfg(not(feature = "runtime-benchmarks"))]
const TX_EXT_V2_VERSION: u8 = 2;

/// The version-2 pipeline with no origin modifier in use.
#[cfg(not(feature = "runtime-benchmarks"))]
fn tx_extension_v2(nonce: u32) -> crate::TxExtensionV2 {
	cumulus_pallet_weight_reclaim::StorageWeightReclaim::new((
		(
			pallet_verify_signature::VerifySignature::<Runtime>::new_disabled(),
			indiv_pallet_people::extension::AsPerson::<Runtime>::new(None),
			indiv_pallet_score::ScoreAsParticipant::<Runtime>::new(None),
			indiv_pallet_people_lite::extension::PeopleLiteAuth::<Runtime>::new(None),
			indiv_pallet_members::extension::AsMember::<Runtime>::new(None),
			indiv_pallet_coinage::extension::AsCoinage::<Runtime>::new(None),
			indiv_pallet_resources::extension::AsResources::<Runtime>::new(None),
			indiv_pallet_honour::extension::VoterAuth::<Runtime>::new(None),
			frame_system::AuthorizeCall::<Runtime>::new(),
		),
		indiv_pallet_origin_restriction::RestrictOrigin::<Runtime>::new(true),
		frame_system::CheckNonZeroSender::<Runtime>::new(),
		frame_system::CheckSpecVersion::<Runtime>::new(),
		frame_system::CheckTxVersion::<Runtime>::new(),
		frame_system::CheckGenesis::<Runtime>::new(),
		frame_system::CheckEra::<Runtime>::from(sp_runtime::generic::Era::Immortal),
		frame_system::CheckNonce::<Runtime>::from(nonce),
		frame_system::CheckWeight::<Runtime>::new(),
		pallet_asset_tx_payment::ChargeAssetTxPayment::<Runtime>::from(0, None),
		frame_metadata_hash_extension::CheckMetadataHash::<Runtime>::new(false),
	))
}

/// The version-2 pipeline, with `ScoreAsParticipant` turning the signer into a participant.
#[cfg(not(feature = "runtime-benchmarks"))]
fn score_participant_tx_extension(nonce: u32) -> crate::TxExtensionV2 {
	let mut tx_ext = tx_extension_v2(nonce);
	tx_ext.0 .0 .2 = indiv_pallet_score::ScoreAsParticipant::<Runtime>::new(Some(
		indiv_pallet_score::ScoreAsParticipantData { nonce },
	));
	tx_ext
}

#[cfg(not(feature = "runtime-benchmarks"))]
#[test]
fn score_participant_origin_is_restricted() {
	use crate::{individuality::RestrictedEntity, Balances};
	use cumulus_pallet_parachain_system::RelaychainDataProvider;
	use frame_support::{
		dispatch::GetDispatchInfo,
		traits::{fungible::Mutate, Get},
	};
	use sp_runtime::{
		traits::{BlockNumberProvider, DispatchTransaction},
		transaction_validity::{InvalidTransaction, TransactionValidityError},
	};
	use system_parachains_constants::polkadot::currency::UNITS;

	const RATE_LIMITED: TransactionValidityError =
		TransactionValidityError::Invalid(InvalidTransaction::Payment);

	let dispatch = |nonce: u32, call: RuntimeCall| {
		let info = call.get_dispatch_info();
		score_participant_tx_extension(nonce).dispatch_transaction(
			RuntimeOrigin::signed(AccountId::from(ALICE)),
			call,
			&info,
			0,
			TX_EXT_V2_VERSION,
		)
	};
	let cash_out = || RuntimeCall::Score(indiv_pallet_score::Call::cash_out {});
	let remark = || RuntimeCall::System(frame_system::Call::remark { remark: vec![] });

	parachains_runtimes_test_utils::ExtBuilder::<Runtime>::default()
		.build()
		.execute_with(|| {
			// GIVEN an active participant with a balance that could pay fees.
			let alice = AccountId::from(ALICE);
			assert_ok!(<Balances as Mutate<_>>::mint_into(&alice, UNITS));
			indiv_pallet_score::Participants::<Runtime>::insert(
				indiv_pallet_score::AccountOrPerson::Account(alice.clone()),
				indiv_pallet_score::Participant {
					score: 2,
					streak: indiv_pallet_score::Streak::Attended(1),
					attendance_history: Default::default(),
					credit: 0,
					cashed_out: false,
					reached_personhood: false,
					has_ever_reached_personhood: false,
					recognition: indiv_pallet_score::Recognition::NotRecognized,
					last_attended_game: None,
					attended_games_while_recognized: 0,
				},
			);
			RelaychainDataProvider::<Runtime>::set_block_number(1);
			let entity = RestrictedEntity::AccountParticipant(alice.clone());

			// WHEN it sends a call that does not take the participant origin.
			// THEN it is rejected without going into debt.
			assert_eq!(dispatch(0, remark()), Err(RATE_LIMITED));
			assert!(!indiv_pallet_origin_restriction::Usages::<Runtime>::contains_key(&entity));

			// WHEN it sends a call that takes the participant origin and succeeds.
			// THEN it dispatches without a fee, and the call being `Pays::No` clears its debt.
			assert!(matches!(dispatch(0, cash_out()), Ok(Ok(_))));
			assert_eq!(Balances::free_balance(&alice), UNITS);
			assert!(!indiv_pallet_origin_restriction::Usages::<Runtime>::contains_key(&entity));

			// WHEN it sends one that fails, here a second cash out within the cooldown.
			// THEN it dispatches without a fee but goes into debt instead.
			assert!(matches!(dispatch(1, cash_out()), Ok(Err(_))));
			assert_eq!(Balances::free_balance(&alice), UNITS);
			let debt = indiv_pallet_origin_restriction::Usages::<Runtime>::get(&entity)
				.expect("participant went into debt")
				.used;
			assert!(debt > 0);

			// AND any further transaction is rejected until the debt is recovered.
			assert_eq!(dispatch(2, cash_out()), Err(RATE_LIMITED));
			let recovery = crate::parameters::AccountParticipantAllowanceRecovery::get();
			let blocks_to_recover = debt.div_ceil(recovery) as u32;
			RelaychainDataProvider::<Runtime>::set_block_number(blocks_to_recover);
			assert_eq!(dispatch(2, cash_out()), Err(RATE_LIMITED));

			// WHEN the debt is recovered.
			RelaychainDataProvider::<Runtime>::set_block_number(1 + blocks_to_recover);

			// THEN only a call taking the participant origin passes the pipeline again.
			assert_eq!(dispatch(2, remark()), Err(RATE_LIMITED));
			assert!(dispatch(2, cash_out()).is_ok());
		});
}

#[cfg(not(feature = "runtime-benchmarks"))]
type RingCrypto = indiv_support::crypto::BandersnatchVrfVerifiable;
#[cfg(not(feature = "runtime-benchmarks"))]
type RingSecret = <RingCrypto as indiv_support::crypto::GenerateVerifiable>::Secret;

/// Stores a people ring that holds one person in the member service, at ring index 0 and revision
/// 0, and returns the secret of that person.
#[cfg(not(feature = "runtime-benchmarks"))]
fn seed_people_ring_with_one_person() -> RingSecret {
	use crate::individuality::{
		MembersFlexibleRingExponent, PeopleCollectionOwner, SelfInclusionDelayValue,
	};
	use indiv_pallet_members::types::{CollectionInfo, CollectionOwner, RingRoot};
	use indiv_support::{
		crypto::{BandersnatchSuite, GenerateVerifiable},
		genesis::ring_verifier_builder_params,
		traits::{RingMode, PEOPLE_IDENTIFIER},
	};
	use verifiable::ring::RingDomainSize;

	let ring_exponent = MembersFlexibleRingExponent::get();
	let domain: RingDomainSize = ring_exponent
		.try_into()
		.expect("people ring exponent maps to a ring domain size");
	let chunks = ring_verifier_builder_params::<BandersnatchSuite>(domain);

	let secret = RingCrypto::new_secret([7u8; 32]);
	let member = RingCrypto::member_from_secret(&secret);
	let mut intermediate = RingCrypto::start_members(domain);
	RingCrypto::push_members(&mut intermediate, core::iter::once(member), |range| {
		Ok(chunks[range].to_vec())
	})
	.expect("the ring takes one member");

	indiv_pallet_members::Collections::<Runtime>::insert(
		PEOPLE_IDENTIFIER,
		CollectionInfo {
			owner: CollectionOwner::External(PeopleCollectionOwner::get()),
			mode: RingMode::Flexible,
			ring_size: ring_exponent,
			self_inclusion_delay: Some(SelfInclusionDelayValue::get()),
		},
	);
	indiv_pallet_members::Root::<Runtime>::insert(
		PEOPLE_IDENTIFIER,
		0u32,
		RingRoot {
			root: RingCrypto::finish_members(intermediate.clone()),
			revision: 0,
			intermediate,
		},
	);

	secret
}

/// The version-2 pipeline, with `VoterAuth` carrying a proof by the person of
/// [`seed_people_ring_with_one_person`] for `call` in `contexts`.
#[cfg(not(feature = "runtime-benchmarks"))]
fn honour_voter_tx_extension(
	secret: &RingSecret,
	call: &RuntimeCall,
	contexts: &[indiv_support::traits::Context],
) -> crate::TxExtensionV2 {
	use crate::individuality::MembersFlexibleRingExponent;
	use indiv_pallet_honour::extension::{VoterAuth, VoterAuthData};
	use indiv_support::crypto::GenerateVerifiable;
	use sp_runtime::traits::TransactionExtension;
	use verifiable::ring::RingDomainSize;

	let mut tx_ext = tx_extension_v2(0);

	// The proof signs the inherited implication of `VoterAuth`: the extension version, the call
	// and the extensions that follow `VoterAuth` in the pipeline.
	let following = (
		(tx_ext.0 .0 .8.clone(),), // AuthorizeCall
		tx_ext.0 .1.clone(),       // RestrictOrigin
		tx_ext.0 .2.clone(),       // CheckNonZeroSender
		tx_ext.0 .3.clone(),       // CheckSpecVersion
		tx_ext.0 .4.clone(),       // CheckTxVersion
		tx_ext.0 .5.clone(),       // CheckGenesis
		tx_ext.0 .6.clone(),       // CheckEra
		tx_ext.0 .7.clone(),       // CheckNonce
		tx_ext.0 .8.clone(),       // CheckWeight
		tx_ext.0 .9.clone(),       // ChargeAssetTxPayment
		tx_ext.0 .10.clone(),      // CheckMetadataHash
	);
	let following_implicit = TransactionExtension::<RuntimeCall>::implicit(&following)
		.expect("the implicit data of the pipeline is available");
	let message = ((TX_EXT_V2_VERSION, call), &following, &following_implicit)
		.using_encoded(sp_io::hashing::blake2_256);

	let domain: RingDomainSize = MembersFlexibleRingExponent::get()
		.try_into()
		.expect("people ring exponent maps to a ring domain size");
	let member = RingCrypto::member_from_secret(secret);
	let commitment = RingCrypto::open(domain, &member, core::iter::once(member))
		.expect("the person is in the ring");
	let contexts = contexts.iter().map(|context| &context[..]).collect::<Vec<_>>();
	let (proof, _) = RingCrypto::create_multi_context(commitment, secret, &contexts, &message)
		.expect("the person can prove the contexts");

	tx_ext.0 .0 .7 = VoterAuth::new(Some(VoterAuthData { proof, ring_index: 0, revision: 0 }));
	tx_ext
}

/// A person votes in the honour system with a general transaction of the version-2 pipeline. The
/// transaction has no account and pays no fee, and the freeze of the point is its only rate limit.
#[cfg(not(feature = "runtime-benchmarks"))]
#[test]
fn a_person_votes_in_the_honour_system_through_tx_extension_v2() {
	use crate::{
		individuality::{HonourCallMortality, HonourPointFreezeDuration},
		Honour,
	};
	use frame_support::dispatch::GetDispatchInfo;
	use indiv_pallet_honour::{
		context, inspect::Score, Call, Direction, PointId, Seconds, SubjectId, VoteData,
		SUBJECT_DEFAULT_SCORE,
	};
	use sp_runtime::{
		traits::DispatchTransaction,
		transaction_validity::{InvalidTransaction, TransactionValidityError},
	};

	const SUBJECT: SubjectId = [42u8; 32];
	const POINT: PointId = 0;
	const START: Seconds = 1_700_000_000;
	const FROZEN: TransactionValidityError =
		TransactionValidityError::Invalid(InvalidTransaction::Future);
	const EXPIRED: TransactionValidityError =
		TransactionValidityError::Invalid(InvalidTransaction::Stale);

	let set_time = |now: Seconds| pallet_timestamp::Now::<Runtime>::put(now * 1_000);
	let dispatch = |tx_ext: crate::TxExtensionV2, call: RuntimeCall| {
		let info = call.get_dispatch_info();
		let len = call.encoded_size();
		tx_ext.dispatch_transaction(RuntimeOrigin::none(), call, &info, len, TX_EXT_V2_VERSION)
	};
	let clear = |call_valid_from: Seconds| {
		RuntimeCall::Honour(Call::clear { point: POINT, call_valid_from })
	};

	parachains_runtimes_test_utils::ExtBuilder::<Runtime>::default()
		.build()
		.execute_with(|| {
			// GIVEN a person in the people ring.
			let person = seed_people_ring_with_one_person();
			set_time(START);
			assert_eq!(Honour::read(&SUBJECT), SUBJECT_DEFAULT_SCORE);

			// WHEN the person bestows a point on a subject.
			let vote =
				VoteData { subject: SUBJECT, point: POINT, direction: Direction::Honourable };
			let bestow =
				RuntimeCall::Honour(Call::bestow { vote: vote.clone(), call_valid_from: START });
			let tx_ext = honour_voter_tx_extension(&person, &bestow, &vote.get_contexts());

			// THEN the call dispatches and the honour of the subject goes up.
			assert!(matches!(dispatch(tx_ext, bestow.clone()), Ok(Ok(_))));
			assert_eq!(Honour::read(&SUBJECT), SUBJECT_DEFAULT_SCORE + 1);

			// WHEN the person uses the point again before its freeze ends.
			// THEN the pipeline rejects the transaction.
			let freeze_end = START + HonourPointFreezeDuration::get();
			set_time(freeze_end - 1);
			let call = clear(freeze_end - 1);
			let tx_ext = honour_voter_tx_extension(&person, &call, &[context::point(POINT)]);
			assert_eq!(dispatch(tx_ext, call), Err(FROZEN));
			assert_eq!(Honour::read(&SUBJECT), SUBJECT_DEFAULT_SCORE + 1);

			// WHEN the freeze ends, but the mortality of the next transaction ends before a block
			// includes it.
			// THEN the pipeline rejects the transaction.
			let call = clear(freeze_end);
			let tx_ext = honour_voter_tx_extension(&person, &call, &[context::point(POINT)]);
			set_time(freeze_end + HonourCallMortality::get());
			assert_eq!(dispatch(tx_ext.clone(), call.clone()), Err(EXPIRED));
			assert_eq!(Honour::read(&SUBJECT), SUBJECT_DEFAULT_SCORE + 1);

			// WHEN a block includes it in the last second of its mortality.
			// THEN the person clears the point, which withdraws the vote.
			set_time(freeze_end + HonourCallMortality::get() - 1);
			assert!(matches!(dispatch(tx_ext, call), Ok(Ok(_))));
			assert_eq!(Honour::read(&SUBJECT), SUBJECT_DEFAULT_SCORE);
		});
}

/// Only the `VoterAuth` extension creates the origins of the honour calls, and only from a proof
/// of personhood.
#[cfg(not(feature = "runtime-benchmarks"))]
#[test]
fn honour_calls_need_a_proof_of_personhood() {
	use crate::Balances;
	use frame_support::{dispatch::GetDispatchInfo, traits::fungible::Mutate};
	use indiv_pallet_honour::{
		extension::{VoterAuth, VoterAuthData},
		Call, Direction, Seconds, VoteData,
	};
	use sp_runtime::{
		traits::{BadOrigin, DispatchTransaction},
		transaction_validity::{InvalidTransaction, TransactionValidityError},
	};
	use system_parachains_constants::polkadot::currency::UNITS;

	const NOW: Seconds = 1_700_000_000;

	let bestow = RuntimeCall::Honour(Call::bestow {
		vote: VoteData { subject: [42u8; 32], point: 0, direction: Direction::Honourable },
		call_valid_from: NOW,
	});
	let dispatch = |tx_ext: crate::TxExtensionV2, origin: RuntimeOrigin| {
		let info = bestow.get_dispatch_info();
		let len = bestow.encoded_size();
		tx_ext.dispatch_transaction(origin, bestow.clone(), &info, len, TX_EXT_V2_VERSION)
	};

	parachains_runtimes_test_utils::ExtBuilder::<Runtime>::default()
		.build()
		.execute_with(|| {
			let _person = seed_people_ring_with_one_person();
			pallet_timestamp::Now::<Runtime>::put(NOW * 1_000);
			// GIVEN the accumulation account holds its ED, so that it can receive the fee.
			let ed: crate::Balance = ExistentialDeposit::get();
			let accumulation_account = AccumulateForward::accumulation_account();
			assert_ok!(<Balances as Mutate<_>>::mint_into(&accumulation_account, ed));
			let alice = AccountId::from(ALICE);
			assert_ok!(<Balances as Mutate<_>>::mint_into(&alice, UNITS));

			// WHEN an account signs an honour call.
			// THEN the account pays the fee and the call fails.
			let result = dispatch(tx_extension_v2(0), RuntimeOrigin::signed(alice.clone()));
			assert!(matches!(result, Ok(Err(error)) if error.error == BadOrigin.into()));
			assert!(Balances::free_balance(&alice) < UNITS);

			// WHEN a transaction has a proof that no person of the ring made.
			// THEN the pipeline rejects the transaction.
			let mut tx_ext = tx_extension_v2(0);
			tx_ext.0 .0 .7 = VoterAuth::new(Some(VoterAuthData {
				proof: Default::default(),
				ring_index: 0,
				revision: 0,
			}));
			assert_eq!(
				dispatch(tx_ext, RuntimeOrigin::none()),
				Err(TransactionValidityError::Invalid(InvalidTransaction::BadProof))
			);
		});
}

#[test]
fn identity_slashes_accumulate_instead_of_being_burned() {
	use crate::people::IdentityInfo;
	use frame_support::traits::{
		fungible::{Inspect, Mutate},
		ReservableCurrency,
	};
	use parachains_runtimes_test_utils::ExtBuilder;

	ExtBuilder::<Runtime>::default().build().execute_with(|| {
		// GIVEN the accumulation account funded with its ED, as done out of band before upgrade.
		let ed: crate::Balance = ExistentialDeposit::get();
		let accumulation_account = AccumulateForward::accumulation_account();
		assert_ok!(Balances::mint_into(&accumulation_account, ed));
		let carol = AccountId::from([3u8; 32]);
		assert_ok!(Balances::mint_into(&carol, 100 * crate::UNITS));
		assert_ok!(Identity::set_identity(
			RuntimeOrigin::signed(carol.clone()),
			Box::new(IdentityInfo::default())
		));
		let deposit = <Balances as ReservableCurrency<_>>::reserved_balance(&carol);
		assert!(deposit > 0);
		let accumulated_before = Balances::balance(&accumulation_account);
		let issuance_before = Balances::total_issuance();

		// WHEN an identity is killed, slashing its deposit.
		assert_ok!(Identity::kill_identity(RuntimeOrigin::root(), carol.clone().into()));

		// THEN the slash reaches the accumulation account and is not burnt.
		assert_eq!(Balances::balance(&accumulation_account), accumulated_before + deposit);
		assert_eq!(Balances::total_issuance(), issuance_before);
	});
}

#[test]
fn dust_accumulates_instead_of_being_burned() {
	use parachains_runtimes_test_utils::ExtBuilder;

	ExtBuilder::<Runtime>::default().build().execute_with(
		system_parachains_test_utils::dust_accumulates_instead_of_being_burned::<Runtime>,
	);
}

#[test]
fn legacy_treasuries_drain_to_the_accumulation_account() {
	use crate::migrations::{LegacyRelayTreasuryAccount, LegacyTreasuryAccount, Unreleased};
	parachains_runtimes_test_utils::ExtBuilder::<Runtime>::default()
		.build()
		.execute_with(|| {
			system_parachains_test_utils::legacy_treasuries_drain_to_the_accumulation_account::<
				Runtime,
				Unreleased,
			>(vec![LegacyTreasuryAccount::get(), LegacyRelayTreasuryAccount::get()])
		});
}

#[test]
fn fees_accumulate_and_tips_go_to_collators() {
	parachains_runtimes_test_utils::ExtBuilder::<Runtime>::default()
		.build()
		.execute_with(|| {
			system_parachains_test_utils::fees_accumulate_and_tips_go_to_collators::<
				Runtime,
				crate::DealWithFeesAccumulate,
			>(crate::xcm_config::StakingPot::get())
		});
}

#[test]
fn xcm_execution_fees_go_to_the_accumulation_account() {
	parachains_runtimes_test_utils::ExtBuilder::<Runtime>::default()
		.build()
		.execute_with(|| {
			system_parachains_test_utils::xcm_execution_fees_go_to_the_accumulation_account::<
				Runtime,
				crate::xcm_config::XcmConfig,
			>(crate::xcm_config::RelayLocation::get())
		});
}

#[test]
fn forward_period_counts_relay_blocks() {
	use parachains_runtimes_test_utils::ExtBuilder;

	ExtBuilder::<Runtime>::default().build().execute_with(|| {
		system_parachains_test_utils::forward_period_counts_relay_blocks::<Runtime>(
			polkadot_runtime_constants::time::HOURS,
		)
	});
}

mod validator_collators {
	use super::*;
	use crate::{
		xcm_config::XcmConfig, AllPalletsWithoutSystem, MessageQueueServiceWeight,
		ReportBlocksToAssetHub, ValidatorCollators, XcmpQueue,
	};
	use parachains_runtimes_test_utils::ExtBuilder;
	use polkadot_runtime_constants::system_parachain::{ASSET_HUB_ID, BULLETIN_ID};

	fn asset_hub_origin() -> RuntimeOrigin {
		pallet_xcm::Origin::Xcm(AssetHubLocation::get()).into()
	}

	#[test]
	fn validators_collate_only_after_governance_raises_the_cap() {
		system_parachains_test_utils::validator_collators::validators_collate_only_after_governance_raises_the_cap::<
			Runtime,
			AllPalletsWithoutSystem,
		>(
			|owner| {
				let generated = SessionKeys::generate(&owner.encode(), None);
				(generated.keys, generated.proof.encode())
			},
			|era, validators| {
				assert_ok!(ValidatorCollators::set_validators(
					asset_hub_origin(),
					era,
					validators.into_iter().collect::<std::collections::BTreeSet<_>>().try_into().unwrap(),
				));
			},
		);
	}

	#[test]
	fn drawn_validators_sit_between_the_invulnerables() {
		system_parachains_test_utils::validator_collators::drawn_validators_sit_between_the_invulnerables::<
			Runtime,
			AllPalletsWithoutSystem,
		>(
			|owner| {
				let generated = SessionKeys::generate(&owner.encode(), None);
				(generated.keys, generated.proof.encode())
			},
			|era, validators| {
				assert_ok!(ValidatorCollators::set_validators(
					asset_hub_origin(),
					era,
					validators.into_iter().collect::<std::collections::BTreeSet<_>>().try_into().unwrap(),
				));
			},
		);
	}

	#[test]
	fn governance_stops_validator_collation() {
		system_parachains_test_utils::validator_collators::governance_stops_validator_collation::<
			Runtime,
			AllPalletsWithoutSystem,
		>(
			|owner| {
				let generated = SessionKeys::generate(&owner.encode(), None);
				(generated.keys, generated.proof.encode())
			},
			|era, validators| {
				assert_ok!(ValidatorCollators::set_validators(
					asset_hub_origin(),
					era,
					validators
						.into_iter()
						.collect::<std::collections::BTreeSet<_>>()
						.try_into()
						.unwrap(),
				));
			},
			|| {
				cumulus_pallet_parachain_system::Pallet::<Runtime>::open_outbound_hrmp_channel_for_benchmarks_or_tests(
					ASSET_HUB_ID.into(),
				);
				frame_system::Pallet::<Runtime>::reset_events();
				<ValidatorCollators as frame_support::traits::Hooks<_>>::on_poll(
					pallet_validator_collators::ReportPeriod::<Runtime>::get(),
					&mut frame_support::weights::WeightMeter::new(),
				);
				frame_system::Pallet::<Runtime>::events().iter().any(|record| {
					matches!(
						record.event,
						crate::RuntimeEvent::XcmpQueue(
							cumulus_pallet_xcmp_queue::Event::XcmpMessageSent { .. }
						)
					)
				})
			},
		);
	}

	#[test]
	fn only_asset_hub_sets_the_validator_set() {
		system_parachains_test_utils::validator_collators::only_asset_hub_sets_the_validator_set::<
			Runtime,
			LocationToAccountId,
		>(
			AssetHubLocation::get(),
			vec![
				Location::new(1, Parachain(BULLETIN_ID)),
				Location::new(
					1,
					[
						Parachain(ASSET_HUB_ID),
						Plurality { id: BodyId::Technical, part: BodyPart::Voice },
					],
				),
			],
		);
	}

	#[test]
	fn asset_hub_message_sets_the_validator_set_unpaid() {
		system_parachains_test_utils::validator_collators::asset_hub_message_sets_the_validator_set_unpaid::<
			Runtime,
			XcmConfig,
		>(ExtBuilder::<Runtime>::default().build(), AssetHubLocation::get(), Location::new(
				1,
				[
					Parachain(ASSET_HUB_ID),
					Plurality { id: BodyId::Technical, part: BodyPart::Voice },
				],
			));
	}

	#[test]
	fn report_reaches_asset_hub_as_an_unpaid_transact() {
		system_parachains_test_utils::validator_collators::report_reaches_asset_hub_as_an_unpaid_transact::<
			Runtime,
			XcmpQueue,
		>(AssetHubLocation::get(), ReportBlocksToAssetHub::encoded_call);
	}

	#[test]
	fn only_drawn_collators_earn_points() {
		system_parachains_test_utils::validator_collators::only_drawn_collators_earn_points::<
			Runtime,
			XcmpQueue,
		>(AssetHubLocation::get(), ReportBlocksToAssetHub::encoded_call);
	}

	#[test]
	fn blocks_count_for_the_draw_they_were_authored_under() {
		system_parachains_test_utils::validator_collators::blocks_count_for_the_draw_they_were_authored_under::<
			Runtime,
			XcmpQueue,
		>(AssetHubLocation::get(), ReportBlocksToAssetHub::encoded_call);
	}

	#[test]
	fn failed_report_keeps_the_counts() {
		system_parachains_test_utils::validator_collators::failed_report_keeps_the_counts::<Runtime>(
			AssetHubLocation::get(),
		);
	}

	#[test]
	fn migrations_run_at_the_release_that_ships_them() {
		// GIVEN the gate of the one-off migrations
		// THEN this runtime's spec is not above it, else they never run on chain
		assert!(
			crate::VERSION.spec_version <= crate::ValidatorCollationMigrationVersion::get(),
			"set `ValidatorCollationMigrationVersion` to the released `spec_version`, or remove these \
			 migrations if a release already shipped them"
		);
	}

	#[test]
	fn shipped_upgrade_leaves_validator_collation_off() {
		system_parachains_test_utils::validator_collators::upgrade_stores_no_cap::<
			Runtime,
			crate::migrations::SingleBlockMigrations,
		>(crate::ValidatorCollationMigrationVersion::get());
	}

	#[test]
	fn set_max_collators_replaces_governance_cap() {
		// Not part of `SingleBlockMigrations`, so tested on its own.
		system_parachains_test_utils::validator_collators::set_max_collators_replaces_governance_cap::<
			Runtime,
			system_parachains_common::validator_collators::SetMaxCollators<
				Runtime,
				frame_support::traits::ConstU32<
					{ system_parachains_common::validator_collators::INITIAL_MAX_COLLATORS },
				>,
				crate::ValidatorCollationMigrationVersion,
			>,
		>(
			pallet_validator_collators::CollatorDraw::UpTo(20),
			crate::ValidatorCollationMigrationVersion::get(),
			AssetHubLocation::get(),
		);
	}

	#[test]
	fn full_validator_set_fits_the_message_queue() {
		system_parachains_test_utils::validator_collators::full_validator_set_fits_the_message_queue::<Runtime>(
			MessageQueueServiceWeight::get(),
		);
	}

	#[test]
	fn kick_threshold_follows_the_cap() {
		use pallet_validator_collators::CollatorDraw::{All, UpTo};
		system_parachains_test_utils::validator_collators::kick_threshold_follows_the_cap::<Runtime>(
			crate::PERIOD,
			&[(UpTo(1000), 27_000), (UpTo(320), 10_800), (UpTo(500), 16_200), (All, 27_000)],
		);
	}

	#[test]
	fn regular_rotation_keeps_its_period() {
		system_parachains_test_utils::validator_collators::regular_rotation_keeps_its_period::<
			Runtime,
		>(crate::PERIOD, crate::OFFSET);
	}

	#[test]
	fn aura_authorities_fit_the_relay_head_data() {
		system_parachains_test_utils::validator_collators::aura_authorities_fit_the_relay_head_data::<
			Runtime,
		>();
	}

	#[test]
	fn relay_proof_request_includes_the_validator_collators_randomness_key() {
		system_parachains_test_utils::validator_collators::relay_proof_request_includes_the_validator_collators_randomness_key::<
			Runtime,
			Block,
		>();
	}
}

/// Calls that `MembersSubscriber` on Asset Hub sends to `MembersNotifier` over XCM.
///
/// `MembersSubscriber` sends them in a `Transact` with `OriginKind::SovereignAccount`, so they
/// arrive as the signed sovereign account of Asset Hub.
mod members_notifier_subscriber_xcm {
	use super::*;
	use crate::{
		individuality::{
			asset_hub_subscription_whitelist, EnsureSiblingParachain, MembersReplayRemoteWeight,
		},
		xcm_config::XcmConfig,
		MembersNotifier, PolkadotXcm, RuntimeEvent, RuntimeGenesisConfig, System,
	};
	use asset_hub_polkadot_runtime::individuality::RingRootsNotifierEndpoint;
	use cumulus_pallet_parachain_system::{
		relay_state_snapshot::MessagingStateSnapshot, RelevantMessagingState,
	};
	use cumulus_primitives_core::{relay_chain::AbridgedHrmpChannel, ParaId};
	use frame_support::traits::{EnsureOrigin, Get};
	use indiv_pallet_members_notifier::{
		Error as NotifierError, Event as NotifierEvent, LastReplayTime, Subscribers,
	};
	use indiv_support::{
		crypto::{BandersnatchVrfVerifiable, GenerateVerifiable},
		traits::{Identifier, RingIndex, PEOPLE_IDENTIFIER},
	};
	use polkadot_runtime_constants::system_parachain::ASSET_HUB_ID;
	use sp_runtime::{BuildStorage, DispatchError};
	use verifiable::ring::RingDomainSize;
	use xcm_executor::{
		traits::{ConvertLocation, WeightBounds},
		XcmExecutor,
	};

	type Weigher = <XcmConfig as xcm_executor::Config>::Weigher;

	/// A sibling parachain that is not a subscriber.
	const OTHER_SIBLING_ID: u32 = 4242;

	fn asset_hub() -> ParaId {
		ParaId::from(ASSET_HUB_ID)
	}

	fn sibling_location(para_id: u32) -> Location {
		Location::new(1, [Parachain(para_id)])
	}

	/// Returns the account that a `Transact` with `OriginKind::SovereignAccount` from the sibling
	/// parachain is dispatched as.
	fn sovereign_account(para_id: u32) -> AccountId {
		LocationToAccountId::convert_location(&sibling_location(para_id))
			.expect("a sibling parachain has a sovereign account")
	}

	fn third_party_origin() -> RuntimeOrigin {
		RuntimeOrigin::signed(AccountId::from(ALICE))
	}

	/// The call is feeless and authorized, so it carries no signature.
	fn authorized_origin() -> RuntimeOrigin {
		RuntimeOrigin::from(frame_system::RawOrigin::Authorized)
	}

	/// Storage that holds the subscription whitelist entry of Asset Hub.
	fn new_test_ext() -> sp_io::TestExternalities {
		let mut ext = sp_io::TestExternalities::new(
			RuntimeGenesisConfig {
				members_notifier: indiv_pallet_members_notifier::GenesisConfig {
					subscription_whitelist: asset_hub_subscription_whitelist(),
					_phantom: Default::default(),
				},
				..Default::default()
			}
			.build_storage()
			.expect("runtime genesis builds"),
		);
		// Block 0 records no events.
		ext.execute_with(|| System::set_block_number(1));
		ext
	}

	fn set_time(secs: u64) {
		pallet_timestamp::Now::<Runtime>::put(secs * 1000);
	}

	/// Pallet index of `MembersNotifier` that `MembersSubscriber` on Asset Hub sends its calls to.
	fn notifier_pallet_index() -> u8 {
		RingRootsNotifierEndpoint::get().pallet_index
	}

	/// Encodes `unsubscribe` as `MembersSubscriber` does, with no parachain specified.
	fn subscriber_unsubscribe_call() -> Vec<u8> {
		(notifier_pallet_index(), 1u8, Option::<u32>::None).encode()
	}

	/// Encodes `request_replay` as `MembersSubscriber` does, for its own parachain.
	fn subscriber_request_replay_call(identifier: Identifier, indices: Vec<RingIndex>) -> Vec<u8> {
		(notifier_pallet_index(), 2u8, ASSET_HUB_ID, identifier, indices).encode()
	}

	/// Builds the message that `MembersSubscriber` sends for `call`.
	fn subscriber_message(call: Vec<u8>, origin_kind: OriginKind) -> Xcm<RuntimeCall> {
		Xcm(vec![
			UnpaidExecution { weight_limit: Unlimited, check_origin: None },
			Transact { origin_kind, call: call.into(), fallback_max_weight: None },
		])
	}

	/// Executes the message that `MembersSubscriber` sends for `call`, as Asset Hub.
	///
	/// The outcome is `Complete` also when the call fails, so a test must check the state.
	fn execute_from_asset_hub(call: Vec<u8>, origin_kind: OriginKind) -> Outcome {
		XcmExecutor::<XcmConfig>::prepare_and_execute(
			sibling_location(ASSET_HUB_ID),
			subscriber_message(call, origin_kind),
			&mut [0; 32],
			Weight::MAX,
			Weight::zero(),
		)
	}

	/// Stores a ring root at `ring_index`, which makes the index valid for a replay request.
	fn insert_ring_root(identifier: Identifier, ring_index: RingIndex) {
		let intermediate = BandersnatchVrfVerifiable::start_members(RingDomainSize::Domain11);
		let root = BandersnatchVrfVerifiable::finish_members(intermediate.clone());
		indiv_pallet_members::Root::<Runtime>::insert(
			identifier,
			ring_index,
			indiv_pallet_members::RingRoot::<Runtime> { root, revision: 0, intermediate },
		);
	}

	/// Opens an HRMP channel to Asset Hub, so that `MembersNotifier` can send it a replay.
	fn open_channel_to_asset_hub() {
		let channel = AbridgedHrmpChannel {
			max_capacity: 1000,
			max_total_size: 1_000_000,
			max_message_size: 100_000,
			msg_count: 0,
			total_size: 0,
			mqc_head: None,
		};
		RelevantMessagingState::<Runtime>::put(MessagingStateSnapshot {
			dmq_mqc_head: Default::default(),
			relay_dispatch_queue_remaining_capacity: Default::default(),
			ingress_channels: Vec::new(),
			egress_channels: vec![(asset_hub(), channel)],
		});
		assert_ok!(PolkadotXcm::force_default_xcm_version(
			RuntimeOrigin::root(),
			Some(xcm::latest::VERSION)
		));
	}

	/// Returns the number of replays that `MembersNotifier` sent.
	fn replay_count() -> usize {
		System::events()
			.iter()
			.filter(|record| {
				matches!(
					record.event,
					RuntimeEvent::MembersNotifier(NotifierEvent::ReplayRequested { .. })
				)
			})
			.count()
	}

	#[test]
	fn subscriber_origin_accepts_only_sibling_origins() {
		let resolve = |origin: RuntimeOrigin| EnsureSiblingParachain::try_origin(origin).ok();

		assert_eq!(
			resolve(cumulus_pallet_xcm::Origin::SiblingParachain(asset_hub()).into()),
			Some(asset_hub())
		);
		assert_eq!(
			resolve(RuntimeOrigin::signed(sovereign_account(ASSET_HUB_ID))),
			Some(asset_hub())
		);
		assert_eq!(
			resolve(RuntimeOrigin::signed(sovereign_account(OTHER_SIBLING_ID))),
			Some(ParaId::from(OTHER_SIBLING_ID))
		);

		// A sovereign account ends in zeroes after the parachain ID.
		let mut near_miss: [u8; 32] = sovereign_account(ASSET_HUB_ID).into();
		near_miss[31] = 1;

		assert_eq!(resolve(third_party_origin()), None);
		assert_eq!(resolve(RuntimeOrigin::signed(near_miss.into())), None);
		assert_eq!(resolve(RuntimeOrigin::root()), None);
		assert_eq!(resolve(cumulus_pallet_xcm::Origin::Relay.into()), None);
	}

	#[test]
	fn subscriber_unsubscribe_message_removes_asset_hub() {
		for origin_kind in [OriginKind::SovereignAccount, OriginKind::Native] {
			new_test_ext().execute_with(|| {
				assert_ok!(MembersNotifier::subscribe_whitelisted(
					authorized_origin(),
					asset_hub()
				));

				let outcome = execute_from_asset_hub(subscriber_unsubscribe_call(), origin_kind);

				assert!(
					matches!(outcome, Outcome::Complete { .. }),
					"{origin_kind:?}: {outcome:?}"
				);
				assert!(!Subscribers::<Runtime>::contains_key(asset_hub()), "{origin_kind:?}");
			});
		}
	}

	#[test]
	fn third_party_and_other_sibling_cannot_unsubscribe_asset_hub() {
		new_test_ext().execute_with(|| {
			assert_ok!(MembersNotifier::subscribe_whitelisted(authorized_origin(), asset_hub()));

			assert_noop!(
				MembersNotifier::unsubscribe(third_party_origin(), Some(asset_hub())),
				DispatchError::BadOrigin
			);
			// A sibling unsubscribes only itself, whatever parachain the call specifies.
			assert_noop!(
				MembersNotifier::unsubscribe(
					RuntimeOrigin::signed(sovereign_account(OTHER_SIBLING_ID)),
					Some(asset_hub())
				),
				NotifierError::<Runtime>::SubscriberNotFound
			);
		});
	}

	#[test]
	fn subscriber_replay_message_is_served_during_third_party_cooldown() {
		new_test_ext().execute_with(|| {
			let identifier = *PEOPLE_IDENTIFIER;
			let cooldown: u64 =
				<Runtime as indiv_pallet_members_notifier::Config>::ReplayCooldownSeconds::get();
			assert_ok!(MembersNotifier::subscribe_whitelisted(authorized_origin(), asset_hub()));
			insert_ring_root(identifier, 0);
			open_channel_to_asset_hub();

			// A third party starts the cooldown before the subscriber's request arrives.
			let now = 10_000;
			set_time(now);
			assert_ok!(MembersNotifier::request_replay(
				third_party_origin(),
				asset_hub(),
				identifier,
				vec![0].try_into().expect("one index is within the bound")
			));

			set_time(now + cooldown / 2);
			let call = subscriber_request_replay_call(identifier, vec![0]);
			let declared_weight = Weigher::weight(
				&mut subscriber_message(call.clone(), OriginKind::SovereignAccount),
				Weight::MAX,
			)
			.expect("the message has a weight");
			let outcome = execute_from_asset_hub(call, OriginKind::SovereignAccount);

			// The message does not use the weight of the remote surcharge.
			let surcharge = MembersReplayRemoteWeight::get();
			assert_eq!(outcome, Outcome::Complete { used: declared_weight - surcharge });
			assert_eq!(replay_count(), 2);
			// The subscriber's request leaves the third party's cooldown unchanged.
			assert_eq!(LastReplayTime::<Runtime>::get(asset_hub(), identifier), Some(now));
		});
	}
}
mod proxies {
	//! `Staking` and `StakingOperator` let validators hand their People session keys to their
	//! operator, and nothing else.

	use super::*;
	use crate::ProxyType;
	use system_parachains_test_utils::staking_proxies;

	fn set_keys() -> RuntimeCall {
		RuntimeCall::Session(pallet_session::Call::set_keys {
			keys: codec::Decode::decode(&mut sp_runtime::traits::TrailingZeroInput::zeroes())
				.unwrap(),
			proof: vec![],
		})
	}

	#[test]
	fn staking_proxies_stay_narrow() {
		staking_proxies::staking_proxies_stay_narrow::<Runtime>(
			ProxyType::Staking,
			ProxyType::StakingOperator,
			&[
				RuntimeCall::Multisig(pallet_multisig::Call::as_multi_threshold_1 {
					other_signatories: vec![],
					call: Box::new(set_keys().into()),
				}),
				RuntimeCall::Identity(pallet_identity::Call::clear_identity {}),
				RuntimeCall::Identity(pallet_identity::Call::quit_sub {}),
			],
		);
	}

	#[test]
	fn proxy_type_superset_relation_matches_call_filters() {
		let who = MultiAddress::Id(AccountId::from([0u8; 32]));
		let remark = RuntimeCall::System(frame_system::Call::remark { remark: vec![] });
		let calls = vec![
			remark.clone(),
			RuntimeCall::Balances(pallet_balances::Call::transfer_keep_alive {
				dest: who.clone(),
				value: 1,
			}),
			set_keys(),
			RuntimeCall::Session(pallet_session::Call::purge_keys {}),
			RuntimeCall::CollatorSelection(pallet_collator_selection::Call::leave_intent {}),
			RuntimeCall::Identity(pallet_identity::Call::clear_identity {}),
			RuntimeCall::Utility(pallet_utility::Call::batch { calls: vec![] }),
			RuntimeCall::Utility(pallet_utility::Call::batch_all { calls: vec![] }),
			RuntimeCall::Utility(pallet_utility::Call::force_batch { calls: vec![] }),
			RuntimeCall::Utility(pallet_utility::Call::as_derivative {
				index: 0,
				call: Box::new(remark.clone().into()),
			}),
			RuntimeCall::Multisig(pallet_multisig::Call::as_multi_threshold_1 {
				other_signatories: vec![],
				call: Box::new(remark.into()),
			}),
			RuntimeCall::Proxy(pallet_proxy::Call::reject_announcement {
				delegate: who.clone(),
				call_hash: Default::default(),
			}),
			RuntimeCall::Proxy(pallet_proxy::Call::add_proxy {
				delegate: who.clone(),
				proxy_type: ProxyType::StakingOperator,
				delay: 0,
			}),
			RuntimeCall::Proxy(pallet_proxy::Call::add_proxy {
				delegate: who.clone(),
				proxy_type: ProxyType::Staking,
				delay: 0,
			}),
			RuntimeCall::Proxy(pallet_proxy::Call::remove_proxy {
				delegate: who,
				proxy_type: ProxyType::StakingOperator,
				delay: 0,
			}),
		];
		let proxy_types = [
			ProxyType::Any,
			ProxyType::NonTransfer,
			ProxyType::CancelProxy,
			ProxyType::Identity,
			ProxyType::IdentityJudgement,
			ProxyType::Collator,
			ProxyType::Staking,
			ProxyType::StakingOperator,
		];

		staking_proxies::proxy_superset_relation_matches_call_filters(&proxy_types, &calls);
	}

	#[test]
	fn staking_operator_manages_session_keys() {
		staking_proxies::staking_operator_manages_session_keys::<Runtime>(
			ProxyType::Staking,
			ProxyType::StakingOperator,
			|owner| {
				let generated = SessionKeys::generate(&owner.encode(), None);
				(generated.keys, generated.proof.encode())
			},
		);
	}
}

/// `pallet_xcm`'s trap account migration funds the trap account and keeps old traps claimable.
#[test]
fn pallet_xcm_trap_account_migration_works() {
	parachains_runtimes_test_utils::test_cases::pallet_xcm_trap_account_migration_works::<Runtime>(
		Default::default(),
		polkadot_runtime_constants::system_parachain::PEOPLE_ID,
	)
}
