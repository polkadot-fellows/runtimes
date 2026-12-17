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
/// Individuality deployment and must stay frozen so already-built signers keep working, while
/// version 1 carries the Individuality origin modifiers.
///
/// This pins both: the identifiers of version 0 in order, and the fact that version 1 exists and is
/// version 0 plus the Individuality extensions. Any reordering of version 0 breaks live signers, so
/// it should only ever change together with `transaction_version`.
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

	// Version 1 must be advertised in the metadata, otherwise no wallet can construct it.
	let mut builder = PipelineMetadataBuilder::new();
	<crate::TxExtensionOtherVersions as Pipeline<RuntimeCall>>::build_metadata(&mut builder);
	let v1_indices = builder.by_version.get(&1).expect("extension version 1 must be advertised");
	let v1: Vec<&str> =
		v1_indices.iter().map(|i| builder.in_versions[*i as usize].identifier).collect();
	assert_eq!(builder.by_version.len(), 1, "only version 1 lives outside version 0");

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
		BulletinStorage(bulletin_storage::LongTermStorageClaimsPerPeriod.into()),
		BulletinStorage(bulletin_storage::LongTermStorageCleanupLimit.into()),
		BulletinStorage(bulletin_storage::LongTermStorageAllowanceForPeople.into()),
		BulletinStorage(bulletin_storage::LongTermStorageAllowanceForLitePeople.into()),
		OriginRestriction(origin_restriction::PeopleIdentityAndAliasAllowanceMax.into()),
		OriginRestriction(origin_restriction::PeopleIdentityAndAliasAllowanceRecovery.into()),
		OriginRestriction(origin_restriction::LitePeopleAllowanceMax.into()),
		OriginRestriction(origin_restriction::LitePeopleAllowanceRecovery.into()),
		LitePersonhood(lite_personhood::RegistrationFee.into()),
		LitePersonhood(lite_personhood::PaidRegistrationThreshold.into()),
		LitePersonhood(lite_personhood::PaidRegistrationPeriod.into()),
		LitePersonhood(lite_personhood::PaidRegistrationsPerPeriod.into()),
		LitePersonhood(lite_personhood::MaxLitePeople.into()),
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
	#[ignore = "needs pallet-validator-collators with polkadot-sdk#14282"]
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
	#[ignore = "needs pallet-validator-collators with polkadot-sdk#14282"]
	fn only_drawn_collators_earn_points() {
		system_parachains_test_utils::validator_collators::only_drawn_collators_earn_points::<
			Runtime,
			XcmpQueue,
		>(AssetHubLocation::get(), ReportBlocksToAssetHub::encoded_call);
	}

	#[test]
	#[ignore = "needs pallet-validator-collators with polkadot-sdk#14282"]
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
	fn set_max_collators_replaces_governance_cap() {
		system_parachains_test_utils::validator_collators::set_max_collators_replaces_governance_cap::<
			Runtime,
			crate::migrations::SingleBlockMigrations,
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
					call: Box::new(set_keys()),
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
				call: Box::new(remark.clone()),
			}),
			RuntimeCall::Multisig(pallet_multisig::Call::as_multi_threshold_1 {
				other_signatories: vec![],
				call: Box::new(remark),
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
