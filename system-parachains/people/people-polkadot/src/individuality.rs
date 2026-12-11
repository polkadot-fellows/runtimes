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

//! The Individuality SDK on People Polkadot.
//!
//! # The pieces
//!
//! * [`indiv_pallet_chunks_manager`] holds the Bandersnatch ring-VRF SRS. Everything below that
//!   proves ring membership needs it, and it must be uploaded before any ring root can be built.
//! * [`indiv_pallet_members`] is the ring-membership service: it owns member collections, bakes
//!   ring roots, and verifies ring-VRF proofs against them. Every "prove you are a member of set X
//!   without saying which member" flow goes through it.
//! * [`indiv_pallet_members_notifier`] publishes those ring roots to subscribing parachains (Asset
//!   Hub) over XCM so that they can verify the same proofs locally.
//! * [`indiv_pallet_people`] is the personhood registry proper: one ring per generation of proven
//!   people, plus context-scoped aliases (`PersonalAlias`) and the `PersonalIdentity` origin.
//! * [`indiv_pallet_people_lite`] is the weaker, device-attestation based flavour of personhood.
//! * [`indiv_pallet_resources`] rations the off-chain resources (statement store, notifications,
//!   long-term storage) a person may consume.
//! * [`indiv_pallet_coinage`] implements bearer-instrument "coins" backed by a stablecoin, held by
//!   ring aliases rather than accounts.
//! * [`indiv_pallet_dummy_dim`] is the governance-driven DIM: it lets the root origin recognise
//!   personhood directly.
//! * [`indiv_pallet_origin_restriction`] rate-limits the anonymous origins the extensions above
//!   produce, since those origins pay no fee from an account.
//! * [`indiv_pallet_relay_randomness`] surfaces relay chain randomness.

use super::*;

use codec::{Decode, DecodeWithMemTracking, Encode, MaxEncodedLen};
use cumulus_primitives_core::ParaId;
use frame_support::{
	parameter_types,
	traits::{
		fungible::{HoldConsideration, ItemOf},
		ConstBool, ConstUint, ConstantStoragePrice, ContainsPair, Get, PalletInfoAccess,
	},
	BoundedVec,
};
use indiv_pallet_game::PhaseDurationValues;
use indiv_pallet_origin_restriction::Allowance;
#[cfg(feature = "runtime-benchmarks")]
use indiv_support::traits::{Identifier, RingIndex};
use indiv_support::{
	crypto::{BandersnatchVrfVerifiable, GenerateVerifiable},
	fungibles::CombineAssetsWithHolder,
	traits::{
		Alias, AllocateStorage, Context, RingExponent, PEOPLE_IDENTIFIER, PEOPLE_LITE_IDENTIFIER,
	},
	utils::TypedGetToGet,
};
use polkadot_runtime_constants::system_parachain::ASSET_HUB_ID;
use scale_info::TypeInfo;
#[cfg(feature = "runtime-benchmarks")]
use sp_runtime::MultiSignature;
use sp_runtime::{
	traits::{AccountIdConversion, ConstI8},
	DispatchError, DispatchResult,
};
use sp_statement_store::StatementAllowance;
use system_parachains_constants::polkadot::{
	consensus::elastic_scaling::{DAYS as PARA_DAYS, MINUTES as PARA_MINUTES},
	INDIVIDUALITY_NETWORK_SUFFIX,
};
// NOTE: deliberately not `xcm::latest::prelude::*` — its `Assets` would shadow the `Assets` pallet
// this module configures.
#[cfg(feature = "runtime-benchmarks")]
use xcm::latest::Junction::GeneralIndex;
#[cfg(feature = "runtime-benchmarks")]
use xcm::latest::Junction::Parachain;
use xcm::latest::{
	send_xcm,
	Instruction::{Transact, UnpaidExecution},
	Junction,
	Junction::PalletInstance,
	Location, OriginKind, WeightLimit, Xcm,
};

#[cfg(feature = "runtime-benchmarks")]
use crate::assets::hollar::{HollarLocation, HOLLAR_UNITS};
use crate::parameters::dynamic_params;

/// The full-featured fungibles implementation, combining `pallet-assets` balances with the hold
/// functionality supplied by `pallet-assets-holder`.
pub type AssetsWithHolder = CombineAssetsWithHolder<Assets, AssetsHolder>;

/// The asset that score payouts are denominated in: DOT, by its location as a `pallet-assets` id.
///
/// The score pot is not funded, so Root cannot schedule payouts and they stay disabled.
pub type ScoreAssetLocation = xcm_config::RelayLocation;

/// The score payout asset as a single fungible.
pub type ScoreFungibleAsset = ItemOf<AssetsWithHolder, ScoreAssetLocation, AccountId>;

/// Wall-clock source used by the pallet `Config`s in this module.
#[cfg(not(feature = "runtime-benchmarks"))]
pub type RuntimeClock = Timestamp;
#[cfg(feature = "runtime-benchmarks")]
pub type RuntimeClock = benchmark_utils::BenchmarkClock;

parameter_types! {
	pub DefaultNetworkSuffix: indiv_support::context::ProductContextNetworkSuffix =
		INDIVIDUALITY_NETWORK_SUFFIX.to_vec().try_into().expect("default network suffix fits");

	/// Largest ring exponent usable by `Flexible` collections in `pallet-members`.
	pub const MembersFlexibleRingExponent: RingExponent = RingExponent::R2e9;

	/// Ring exponent for the lite people collection.
	pub const LitePeopleRingExponent: RingExponent = RingExponent::R2e9;

	/// Number of queued lite people onboarded into a ring at a time.
	pub const LitePeopleOnboardingSize: u32 = 3;

	/// Ring exponent for coinage's recycler collections.
	///
	/// NOTE: changing this on a live chain requires substantial migration work.
	pub const RecyclerRingExponent: RingExponent = RingExponent::R2e10;

	/// Ring exponent for coinage's paid unload token collections.
	pub const PaidUnloadTokenRingExponent: RingExponent = RingExponent::R2e10;

	/// How long a person must wait before they may include themselves in the people ring collection,
	/// in seconds. This bypasses the normal onboarding queue mechanism, potentially reducing privacy.
	/// Without the delay, the act of joining would narrow the anonymity set down to the newest member
	/// in certain contexts.
	pub const SelfInclusionDelayValue: u64 = 300;

	/// Owner of the people collection in `pallet-members`. Set to the pallet's own location so
	/// that no other origin can manage it.
	///
	/// The index is read from the pallet itself rather than written out: this value identifies the
	/// owner of an existing ring collection, so if it ever drifted from the pallet's real index
	/// the collection would be silently orphaned.
	pub PeopleCollectionOwner: Location =
		Location::new(0, [PalletInstance(<People as PalletInfoAccess>::index() as u8)]);

	/// Owner of the lite people collection. See [`PeopleCollectionOwner`].
	pub LitePeopleCollectionOwner: Location =
		Location::new(0, [PalletInstance(<PeopleLite as PalletInfoAccess>::index() as u8)]);
}

impl indiv_pallet_network_suffix::Config for Runtime {
	type UpdateOrigin = EnsureRoot<Self::AccountId>;
	type DefaultSuffix = DefaultNetworkSuffix;
	type WeightInfo = weights::indiv_pallet_network_suffix::WeightInfo<Runtime>;
}

impl indiv_pallet_relay_randomness::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_relay_randomness::WeightInfo<Runtime>;
}

impl indiv_pallet_chunks_manager::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_chunks_manager::WeightInfo<Runtime>;
	type Chunk = <BandersnatchVrfVerifiable as GenerateVerifiable>::StaticChunk;
	type PageSize = ConstU32<255>;
	type ManagerOrigin = EnsureRoot<Self::AccountId>;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = benchmark_utils::ChunksManagerBenchHelper;
}

impl indiv_pallet_members::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_members::WeightInfo<Runtime>;
	type Crypto = BandersnatchVrfVerifiable;
	type Location = Location;
	type ChunksManager = ChunksManager;
	type Clock = RuntimeClock;
	type MaxCollections = ConstU32<100>;
	type OnboardingQueuePageSize = ConstU32<255>;
	type MaxFlexibleRingExponent = MembersFlexibleRingExponent;
	type RingBuildingMemberLimit = ConstU32<60>;
	/// 10 minutes, so proofs against a superseded root stay valid for a grace period.
	type OldRootRetentionDuration = ConstU64<600>;
	type OnRingRootChange = MembersNotifier;
	type OffchainWorkerInterval = ConstU32<1>;
	type ManagerOrigin = RootOrTechnicalMaintenance;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = benchmark_utils::MembersBenchHelper;
}

/// The alias contexts this runtime supports, i.e. the ones for which a person may derive a
/// `PersonalAlias`. Each corresponds to a pallet that keys state by alias.
///
/// The score context is the one the Score and Game pallets check a person's origin against, so
/// without it no person can play or register by alias.
pub struct AccountContexts;
impl frame_support::traits::Contains<Context> for AccountContexts {
	fn contains(context: &Context) -> bool {
		context == &indiv_pallet_score::Pallet::<Runtime>::score_context() ||
			context ==
				&indiv_pallet_people_airdrops::Pallet::<Runtime>::people_airdrops_context() ||
			context == &indiv_pallet_resources::Pallet::<Runtime>::resources_context()
	}
}

/// The alias contexts that lite people can authenticate against: their own authentication
/// context, and the score context, in which a lite person designates the account they play the
/// game with.
pub struct LiteAccountContexts;
impl frame_support::traits::Contains<Context> for LiteAccountContexts {
	fn contains(context: &Context) -> bool {
		context == &indiv_pallet_people_lite::Pallet::<Runtime>::auth_context() ||
			context == &indiv_pallet_score::Pallet::<Runtime>::score_context()
	}
}

impl indiv_pallet_people::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_people::WeightInfo<Runtime>;
	type MemberService = Members;
	type RingExponent = MembersFlexibleRingExponent;
	type CollectionOwner = PeopleCollectionOwner;
	type AccountContexts = AccountContexts;
	type OnboardingQueuePageSize = ConstU32<30>;
	type StaleAliasCleanupInterval = ConstU32<{ 5 * PARA_MINUTES }>;
	type SelfInclusionDelay = SelfInclusionDelayValue;
	type ManagerOrigin = EnsureRoot<AccountId>;
	type Clock = RuntimeClock;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = benchmark_utils::PeopleBenchHelper;
}

impl indiv_pallet_people_lite::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_people_lite::WeightInfo<Runtime>;
	type Currency = Balances;
	type PotId = LitePeoplePotId;
	type RegistrationFee = crate::parameters::LitePersonRegistrationFee;
	type MaxLitePeople = crate::parameters::MaxLitePeople;
	type Clock = RuntimeClock;
	type PaidRegistrationThreshold = crate::parameters::LitePaidRegistrationThreshold;
	type PaidRegistrationPeriod = crate::parameters::LitePaidRegistrationPeriod;
	type PaidRegistrationsPerPeriod = crate::parameters::LitePaidRegistrationsPerPeriod;
	type Suffix = NetworkSuffix;
	type AttestationAllowanceManager = EnsureRoot<AccountId>;
	type MemberService = Members;
	type CollectionOwner = LitePeopleCollectionOwner;
	type LiteRingExponent = LitePeopleRingExponent;
	type LiteOnboardingSize = LitePeopleOnboardingSize;
	type AttestationSignature = Signature;
	type LiteConsumerRegistrar = Resources;
	type AccountContexts = LiteAccountContexts;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = benchmark_utils::PeopleLiteBenchmarkHelper;
}

impl indiv_pallet_dummy_dim::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_dummy_dim::WeightInfo<Runtime>;
	type UpdateOrigin = EnsureRoot<AccountId>;
	type MaxPersonBatchSize = ConstU32<100>;
	type People = People;
}

parameter_types! {
	pub const LitePeoplePotId: PalletId = PalletId(*b"plitefee");
}

parameter_types! {
	pub const MinUsernameLength: u32 = 6;
	pub const PersonAuthDuration: u32 = 2 * 24 * 60 * 60; // 2 days
	pub const MinPersonAuthUpdateInterval: u32 = 24 * 60 * 60; // 1 day
	pub const MaxReservationQueueLength: u32 = 10;
}

impl indiv_pallet_resources::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_resources::WeightInfo<Runtime>;
	type Suffix = NetworkSuffix;
	type MemberService = Members;
	type MinUsernameLength = MinUsernameLength;
	type PersonAuthDuration = PersonAuthDuration;
	type AccountsApiAllowance = crate::parameters::AccountsApiAllowance;
	type StmtStoreSlotsPerPeriod = crate::parameters::StmtStoreSlotsPerPeriod;
	type LiteStmtStoreSlotsPerPeriod = crate::parameters::LiteStmtStoreSlotsPerPeriod;
	type StmtStoreCleanupLimit = crate::parameters::StmtStoreCleanupLimit;
	type StmtStoreGraceWindow = crate::parameters::StmtStoreGraceWindow;
	type NotificationAllowance = crate::parameters::NotificationAllowance;
	type NotificationSlotsPerPeriod = crate::parameters::NotificationSlotsPerPeriod;
	type LiteNotificationSlotsPerPeriod = crate::parameters::LiteNotificationSlotsPerPeriod;
	type NotificationPeriodDuration = ConstU32<{ 24 * 60 * 60 }>;
	type OffchainWorkerInterval = ConstU32<1>;
	type MinPersonAuthUpdateInterval = MinPersonAuthUpdateInterval;
	type EnsurePerson = indiv_pallet_people::EnsurePersonalAliasInContext<Runtime>;
	type EnsureLitePerson = indiv_pallet_people_lite::EnsureLitePerson<Runtime>;
	type Clock = RuntimeClock;
	type OffchainSignature = Signature;
	type OnStmtStoreSlotCleared = ClearStmtStoreHolderUsage;
	type LitePersonStatementLimit = crate::parameters::LitePersonStatementLimit;
	type PersonStatementLimit = crate::parameters::PersonStatementLimit;
	type MaxReservationQueueLength = MaxReservationQueueLength;
	type ManagerOrigin = RootOrTechnicalMaintenance;
	type LongTermStoragePeriodDuration = ConstU32<{ 14 * 24 * 60 * 60 }>; // 2 weeks
																	   // Long-term storage grace window, kept smaller than the storage period.
	type LongTermStorageGraceWindow = ConstU32<{ 60 * 60 }>; // 1 hour
	type LongTermStorageClaimsPerPeriod = crate::parameters::LongTermStorageClaimsPerPeriod;
	type LongTermStorageAllowanceForPeople = crate::parameters::LongTermStorageAllowanceForPeople;
	type LongTermStorageAllowanceForLitePeople =
		crate::parameters::LongTermStorageAllowanceForLitePeople;
	#[cfg(not(feature = "runtime-benchmarks"))]
	type LongTermStorageDataStore = BulletinDataStore;
	#[cfg(feature = "runtime-benchmarks")]
	type LongTermStorageDataStore = benchmark_utils::BenchmarkDataStore;
	type LongTermStorageCleanupLimit = crate::parameters::LongTermStorageCleanupLimit;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = benchmark_utils::ResourcesBenchHelper;
}

parameter_types! {
	/// Coinage's pallet id, used to derive the account holding the assets backing all coins.
	pub const CoinagePalletId: PalletId = PalletId(*b"coinage ");
	pub const CoinageInstanceCreationHoldReason: RuntimeHoldReason =
		RuntimeHoldReason::Coinage(indiv_pallet_coinage::HoldReason::InstanceCreationDeposit);
	/// The load deposit is held in DOT from a sponsored instance's pot, one per loaded recycler
	/// key. Governance sets the price through `pallet-parameters`
	/// (`dynamic_params::coinage::LoadDepositPrice`).
	pub CoinageLoadDeposit: (Location, Balance) =
		(xcm_config::RelayLocation::get(), parameters::CoinageLoadDepositPrice::get());
}

impl indiv_pallet_coinage::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_coinage::WeightInfo<Runtime>;
	type PalletId = CoinagePalletId;
	type UnixTime = RuntimeClock;
	type MemberService = Members;
	type RecyclerRingExponent = RecyclerRingExponent;
	type PaidUnloadTokenRingExponent = PaidUnloadTokenRingExponent;
	type NativeFungible = Balances;
	type Fungibles = NativeAndAssets;
	type AdminOrigin = EnsureRoot<AccountId>;
	type SponsorOrigin = frame_system::EnsureSigned<AccountId>;
	type EnablePermissionless = ConstBool<true>;
	type LoadDeposit = CoinageLoadDeposit;
	type InstanceCreationDeposit = HoldConsideration<
		AccountId,
		Balances,
		CoinageInstanceCreationHoldReason,
		ConstantStoragePrice<parameters::CoinageInstanceCreationDeposit, Balance>,
	>;
	type MinimumExponent = ConstI8<0>;
	type MaximumExponent = ConstI8<14>;
	type MinimumExponentForOutputUnloadFee = ConstI8<0>;
	type MaximumAge = parameters::CoinageMaximumAge;
	type MaxSplitOutputs = ConstU32<32>;
	type MaxConsolidation = ConstU32<64>;
	type MaxBatchUnpaidLoad = ConstU32<10>;

	type RecyclerExpirationTime = ConstU32<{ 365 * 24 * 60 * 60 }>; // ~ 1 year
	type PaidUnloadTokenTimePeriod = ConstU32<{ 7 * 24 * 60 * 60 }>;
	type PaidUnloadTokenRingExpirationTime = ConstU32<{ 7 * 24 * 60 * 60 }>;

	type MembershipProof = People;
	type UnloadTokenTimePeriodPeopleLitePeople = ConstU32<{ 24 * 60 * 60 }>; // 1 day
	type UnloadTokenAllowancePerTimePeriodForPeople =
		parameters::CoinageUnloadTokenAllowancePerTimePeriodForPeople;
	type UnloadTokenAllowancePerTimePeriodForLitePeople =
		parameters::CoinageUnloadTokenAllowancePerTimePeriodForLitePeople;
	type MaxFreeUnloadTokensPerTimePeriod = parameters::CoinageMaxFreeUnloadTokensPerTimePeriod;

	type FeeConversion = AssetConversion;
	type NativeAssetKind = xcm_config::RelayLocation;
	type FeeDestination = TypedGetToGet<pallet_collator_selection::StakingPotAccountId<Runtime>>;
	type WeightToFee = TransactionPayment;
	type OffchainWorkerInterval = ConstU32<4>;
	/// Base lock applied to a coin after a failed `AsCoin` dispatch; grows as `2^retries * base`.
	type CoinFailureLockPeriod = ConstU64<3600>;

	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = benchmark_utils::CoinageBenchHelper;
}

/// Origin check that validates the caller is a sibling parachain and extracts its `ParaId`.
pub struct EnsureSiblingParachain;
impl frame_support::traits::EnsureOrigin<RuntimeOrigin> for EnsureSiblingParachain {
	type Success = ParaId;

	fn try_origin(o: RuntimeOrigin) -> Result<Self::Success, RuntimeOrigin> {
		match o.clone().into() {
			Ok(cumulus_pallet_xcm::Origin::SiblingParachain(id)) => Ok(id),
			_ => Err(o),
		}
	}

	#[cfg(feature = "runtime-benchmarks")]
	fn try_successful_origin() -> Result<RuntimeOrigin, ()> {
		Ok(cumulus_pallet_xcm::Origin::SiblingParachain(ASSET_HUB_ID.into()).into())
	}
}

parameter_types! {
	/// Cost of one ring root in a `process_ring_updates` batch on Asset Hub Polkadot, which
	/// `request_replay` charges per requested index. Re-derive it when the weights of
	/// `indiv_pallet_members_subscriber` on Asset Hub Polkadot change.
	pub MembersReplayRemoteWeight: Weight = Weight::from_parts(1_200_000_000, 3_500);
}

/// Pallet index of `MembersSubscriber` in Asset Hub Polkadot's `construct_runtime!`.
pub const ASSET_HUB_MEMBERS_SUBSCRIBER_INDEX: u8 = 97;

/// One-shot subscriptions any signed account may activate with
/// `MembersNotifier::subscribe_whitelisted`.
///
/// Seeded into storage by the single-use `SeedSubscriptionWhitelist` migration that shipped in
/// 2.5.0 and has since been removed. This as well as the coresponding
/// `tests::asset_hub_subscription_whitelist_matches_asset_hub` can stay as temporary record of what
/// was seeded.
///
/// This is what lets Asset Hub Polkadot subscribe without a governance call: the collections,
/// their exponents and the subscriber pallet index are fixed here, so the permissionless call can
/// only consume the entry exactly as written. Once consumed, only `ManageOrigin` can re-subscribe.
///
/// Identifiers must be strictly ascending, or the entry is rejected as malformed.
pub fn asset_hub_subscription_whitelist(
) -> alloc::vec::Vec<indiv_pallet_members_notifier::GenesisWhitelistEntry> {
	alloc::vec![indiv_pallet_members_notifier::GenesisWhitelistEntry {
		para_id: ParaId::from(ASSET_HUB_ID),
		collections: alloc::vec![
			(*PEOPLE_IDENTIFIER, MembersFlexibleRingExponent::get().exponent()),
			(*PEOPLE_LITE_IDENTIFIER, LitePeopleRingExponent::get().exponent()),
		],
		pallet_index: ASSET_HUB_MEMBERS_SUBSCRIBER_INDEX,
	}]
}

impl indiv_pallet_members_notifier::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_members_notifier::WeightInfo<Runtime>;
	type XcmRouter = xcm_config::XcmRouter;
	type ChannelInfo = ParachainSystem;
	type ManageOrigin = EnsureRoot<AccountId>;
	type EnsureSubscriberOrigin = EnsureSiblingParachain;
	type Crypto = BandersnatchVrfVerifiable;
	type RingRootsProvider = Members;
	type Clock = RuntimeClock;
	type MaxSubscribers = ConstU32<10>;
	type MaxUpdatesPerBatch = ConstU32<10>;
	type MaxCollectionsPerSubscriber = ConstU32<10>;
	type MaxCollections = ConstU32<100>;
	type UpdateTriggerBlocks = ConstU32<1>;
	type UpdateTriggerThreshold = ConstU32<1>;
	type RequestReplayRemoteWeight = MembersReplayRemoteWeight;
	type OffchainWorkerInterval = ConstU32<1>;
	type StuckBatchTimeout = ConstU32<100>;
	type ReplayCooldownSeconds = ConstU64<60>;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = benchmark_utils::MembersNotifierBenchHelper;
}

/// The anonymous origins this runtime rate-limits, and the key their allowance is tracked under.
#[derive(
	Clone, Encode, Decode, Debug, MaxEncodedLen, TypeInfo, Eq, PartialEq, DecodeWithMemTracking,
)]
pub enum RestrictedEntity {
	PersonalAlias(Alias),
	PersonalIdentity(u64),
	LitePerson(AccountId),
	LiteAlias(Alias),
	/// The holder of the statement store slot of an alias. Usage is tracked per alias, so it
	/// follows the slot across replacements.
	StmtStoreHolder(Alias),
	/// An account playing the game through `ScoreAsParticipant`.
	AccountParticipant(AccountId),
}

/// Drops the usage record of a statement store slot holder once the slot entry is removed.
pub struct ClearStmtStoreHolderUsage;
impl indiv_pallet_resources::OnStmtStoreSlotCleared for ClearStmtStoreHolderUsage {
	fn on_cleared(alias: &Alias) {
		indiv_pallet_origin_restriction::Usages::<Runtime>::remove(
			RestrictedEntity::StmtStoreHolder(*alias),
		);
	}
}

/// Relay chain blocks over which a statement store slot holder recovers the fee of one
/// replacement (15 minutes).
const STMT_STORE_HOLDER_RECOVERY_RELAY_BLOCKS: u32 = 150;

/// The fee the origin restriction charges for one statement store slot replacement.
///
/// `replace_statement_store_account` pays no transaction fee, so the origin restriction charges
/// its weight and length fee against the slot holder's allowance instead. The estimate uses an
/// ECDSA signature, as it has a slightly higher cost than sr/ed25519, a mortal era, and the
/// latest extension pipeline (version 2), which clients build against.
fn stmt_store_replacement_fee() -> Balance {
	use frame_support::{dispatch::GetDispatchInfo, weights::WeightToFee as _};
	use sp_runtime::traits::ExtensionVariant;

	let call =
		RuntimeCall::Resources(indiv_pallet_resources::Call::replace_statement_store_account {
			period: 0,
			alias: [0u8; 32],
			new_account: AccountId::new([0u8; 32]),
			since: 0,
		});
	let signature =
		sp_runtime::MultiSignature::Ecdsa(sp_core::ecdsa::Signature::from_raw([0u8; 65]));
	let tx_ext: TxExtensionV2 = (
		(
			pallet_verify_signature::VerifySignature::<Runtime>::Disabled,
			indiv_pallet_people::extension::AsPerson::<Runtime>::new(None),
			indiv_pallet_score::ScoreAsParticipant::<Runtime>::new(None),
			indiv_pallet_people_lite::extension::PeopleLiteAuth::<Runtime>::new(None),
			indiv_pallet_members::extension::AsMember::<Runtime>::new(None),
			indiv_pallet_coinage::extension::AsCoinage::<Runtime>::new(None),
			indiv_pallet_resources::extension::AsResources::<Runtime>::new(Some(
				indiv_pallet_resources::extension::AsResourcesInfo::ReplaceStatementStoreAccount(
					signature,
				),
			)),
			indiv_pallet_honour::extension::VoterAuth::<Runtime>::new(None),
			frame_system::AuthorizeCall::<Runtime>::new(),
		),
		indiv_pallet_origin_restriction::RestrictOrigin::<Runtime>::new(true),
		frame_system::CheckNonZeroSender::<Runtime>::new(),
		frame_system::CheckSpecVersion::<Runtime>::new(),
		frame_system::CheckTxVersion::<Runtime>::new(),
		frame_system::CheckGenesis::<Runtime>::new(),
		frame_system::CheckEra::<Runtime>::from(generic::Era::mortal(64, 0)),
		frame_system::CheckNonce::<Runtime>::from(0),
		frame_system::CheckWeight::<Runtime>::new(),
		pallet_asset_tx_payment::ChargeAssetTxPayment::<Runtime>::from(0, None),
		frame_metadata_hash_extension::CheckMetadataHash::<Runtime>::new(false),
	)
		.into();
	let extrinsic = UncheckedExtrinsic::from_parts(
		call,
		generic::Preamble::General(ExtensionVariant::Other(TxExtensionOtherVersions::B(
			sp_runtime::traits::PipelineAtVers::new(tx_ext),
		))),
	);
	let weight_fee = <Runtime as pallet_transaction_payment::Config>::WeightToFee::weight_to_fee(
		&extrinsic.get_dispatch_info().total_weight(),
	);
	let length_fee = <Runtime as pallet_transaction_payment::Config>::LengthToFee::weight_to_fee(
		&Weight::from_parts(extrinsic.encoded_size() as u64, 0),
	);
	weight_fee.saturating_add(length_fee)
}

impl indiv_pallet_origin_restriction::RestrictedEntity<OriginCaller, Balance> for RestrictedEntity {
	fn allowance(&self) -> Allowance<Balance> {
		match self {
			RestrictedEntity::PersonalAlias(_) | RestrictedEntity::PersonalIdentity(_) =>
				Allowance {
					max: crate::parameters::PeopleIdentityAndAliasAllowanceMax::get(),
					recovery_per_block:
						crate::parameters::PeopleIdentityAndAliasAllowanceRecovery::get(),
				},
			RestrictedEntity::LitePerson(_) | RestrictedEntity::LiteAlias(_) => Allowance {
				max: crate::parameters::LitePeopleAllowanceMax::get(),
				recovery_per_block: crate::parameters::LitePeopleAllowanceRecovery::get(),
			},
			// With `max: 0`, a replacement runs only as a one-time excess at zero usage, so at most
			// once per recovery of its fee.
			RestrictedEntity::StmtStoreHolder(_) => Allowance {
				max: 0,
				recovery_per_block: stmt_store_replacement_fee()
					.div_ceil(Balance::from(STMT_STORE_HOLDER_RECOVERY_RELAY_BLOCKS))
					.max(1),
			},
			RestrictedEntity::AccountParticipant(_) => Allowance {
				max: 0,
				recovery_per_block: crate::parameters::AccountParticipantAllowanceRecovery::get(),
			},
		}
	}

	fn restricted_entity(origin_caller: &OriginCaller) -> Option<Self> {
		use indiv_pallet_people::Origin::*;
		use indiv_pallet_people_lite::Origin::*;
		use indiv_pallet_score::Origin::*;
		match origin_caller {
			OriginCaller::People(PersonalIdentity(id)) =>
				Some(RestrictedEntity::PersonalIdentity(*id)),
			OriginCaller::People(PersonalAlias(rev_ca)) =>
				Some(RestrictedEntity::PersonalAlias(rev_ca.ca.alias)),
			OriginCaller::PeopleLite(LitePerson(account_id)) =>
				Some(RestrictedEntity::LitePerson(account_id.clone())),
			OriginCaller::PeopleLite(LiteAlias(rev_ca)) =>
				Some(RestrictedEntity::LiteAlias(rev_ca.ca.alias)),
			OriginCaller::Score(AccountParticipant(account_id)) =>
				Some(RestrictedEntity::AccountParticipant(account_id.clone())),
			OriginCaller::Resources(indiv_pallet_resources::Origin::StmtStoreHolder(alias)) =>
				Some(RestrictedEntity::StmtStoreHolder(*alias)),
			_ => None,
		}
	}
}

/// Calls that an entity with a zero allowance may still dispatch once, going into debt.
pub struct OperationAllowedOneTimeExcess;
impl ContainsPair<RestrictedEntity, RuntimeCall> for OperationAllowedOneTimeExcess {
	fn contains(entity: &RestrictedEntity, call: &RuntimeCall) -> bool {
		use indiv_pallet_game::Call::*;
		use indiv_pallet_score::Call::*;
		match entity {
			// The calls that accept the `AccountParticipant` origin. Any other call fails
			// with `BadOrigin`, but still takes block space without paying, so reject it here.
			RestrictedEntity::AccountParticipant(_) => matches!(
				call,
				RuntimeCall::Score(cash_out { .. }) |
					RuntimeCall::Score(redeem_credit { .. }) |
					RuntimeCall::Score(register { .. }) |
					RuntimeCall::Game(sign_up_with_account { .. }) |
					RuntimeCall::Game(report { .. }) |
					RuntimeCall::Game(claim_tenure_credits { .. }) |
					RuntimeCall::Game(unregister { .. }) |
					RuntimeCall::Game(offboard { .. }) |
					RuntimeCall::Game(claim_airdrop { .. })
			),
			// The `excess_pair` of `OriginRestrictionBenchmarkHelper`.
			RestrictedEntity::StmtStoreHolder(_) => matches!(
				call,
				RuntimeCall::Resources(
					indiv_pallet_resources::Call::replace_statement_store_account { .. }
				)
			),
			RestrictedEntity::LiteAlias(_) =>
				matches!(call, RuntimeCall::Game(sign_up_with_account_lite_invite { .. })),
			RestrictedEntity::PersonalAlias(_) |
			RestrictedEntity::PersonalIdentity(_) |
			RestrictedEntity::LitePerson(_) => false,
		}
	}
}

impl indiv_pallet_origin_restriction::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_origin_restriction::WeightInfo<Runtime>;
	type BlockNumberProvider = RelaychainDataProvider<Runtime>;
	type RestrictedEntity = RestrictedEntity;
	type OperationAllowedOneTimeExcess = OperationAllowedOneTimeExcess;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = benchmark_utils::OriginRestrictionBenchmarkHelper;
}

/// Call encoding for the Bulletin Chain `TransactionStorage` calls invoked over XCM.
#[derive(Encode, Decode)]
enum TransactionStorageCalls<AccountId: Encode> {
	/// `authorize_account(who, transactions, bytes)`
	#[codec(index = 3)]
	AuthorizeAccount(AccountId, u32, u64),
	/// `refresh_account_authorization(who)`
	#[codec(index = 7)]
	RefreshAccountAuthorization(AccountId),
}

parameter_types! {
	pub const ScorePotId: PalletId = PalletId(*b"scorepot");
}

#[cfg(feature = "runtime-benchmarks")]
pub struct ScoreBenchmarkHelper;

#[cfg(feature = "runtime-benchmarks")]
impl indiv_pallet_score::benchmarking::BenchmarkHelper<Runtime> for ScoreBenchmarkHelper {
	fn create_member(seed: u64) -> indiv_pallet_score::MemberOf<Runtime> {
		benchmark_utils::member_from_seed(seed)
	}
	fn setup_currency() {
		benchmark_utils::ensure_score_asset_exists();
	}
}

impl indiv_pallet_score::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_score::WeightInfo<Runtime>;
	type Suffix = NetworkSuffix;
	type EnsurePerson = indiv_pallet_people::EnsurePersonalAliasInContext<Runtime>;
	type ScorePotId = ScorePotId;
	type Currency = ScoreFungibleAsset;
	type CurrencyLocationInfo = ScoreAssetLocation;
	type ManagerOrigin = EnsureRoot<Self::AccountId>;
	type MaxPayoutRoundSchedules = ConstU32<10>;
	type OffchainWorkInterval = ConstU32<2>;
	type People = People;
	type Crypto = BandersnatchVrfVerifiable;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = ScoreBenchmarkHelper;
}

parameter_types! {
	// The game clients signal WebRTC over one session per peer, with a request and a response
	// channel. Android caps a statement at 1 KiB. iOS uses the 500 KiB chat cap, but sends a
	// compact SDP without candidates and at most 12 candidates per batch, which fit in 1 KiB. A
	// player connects to up to 10 peers at once (its group and the next round's), so 20
	// statements and 20 KiB, plus a margin of 4.
	//
	// Android:
	// * Statement size: https://github.com/paritytech/polkadot-android-community/blob/31990f50c9a8abad8cc8fc57f9eb3dcdd8bb0de7/feature/videogame/impl/src/main/java/io/paritytech/polkadotapp/feature_videogame_impl/service/VideoGamePeerChannel.kt#L43
	// * Connected peers: https://github.com/paritytech/polkadot-android-community/blob/31990f50c9a8abad8cc8fc57f9eb3dcdd8bb0de7/feature/videogame/impl/src/main/java/io/paritytech/polkadotapp/feature_videogame_impl/service/VideoGameSessionManager.kt#L152
	// * Channels: https://github.com/paritytech/polkadot-android-community/blob/31990f50c9a8abad8cc8fc57f9eb3dcdd8bb0de7/feature/statement-store/impl/src/main/kotlin/io/paritytech/polkadotapp/feature_statement_store_impl/domain/sessions/codec/StatementChannels.kt#L12-L14
	//
	// iOS:
	// * Statement size: https://github.com/paritytech/polkadot-ios-community/blob/78e12f8af0b2cc3a41d683014b00847d78104fc4/polkadot-app/Modules/DIMs/DIM2/Game/GameVideo/GameVideoViewFactory.swift#L117
	// * Signal batches: https://github.com/paritytech/polkadot-ios-community/blob/78e12f8af0b2cc3a41d683014b00847d78104fc4/polkadot-app/Modules/ChatCall/Connection/PeerConnectionSignalBatcher.swift#L13-L39
	// * Connected peers: https://github.com/paritytech/polkadot-ios-community/blob/78e12f8af0b2cc3a41d683014b00847d78104fc4/polkadot-app/Modules/DIMs/DIM2/Game/Services/GameVideo/GameVideoService.swift#L244
	// * Channels: https://github.com/paritytech/polkadot-ios-community/blob/78e12f8af0b2cc3a41d683014b00847d78104fc4/Packages/MessageExchangeKit/Sources/Models/StatementChannelFactory.swift#L15-L23
	pub PlayerStatementLimit: StatementAllowance = StatementAllowance {
		max_size: 24 * 1024,
		max_count: 24,
	};
	/// The tenure credits a player earns in one game at most. Each takes a credit slot after the
	/// game's 18 report slots, out of the 128 a claimant has per game.
	pub const MaxTenureThresholds: u32 = 8;
	/// Thresholds at 0, 1, 2, 4, 8 and 13 games attended while recognised. A player earns one
	/// tenure credit per game for each threshold their tenure reaches. Every player reaches the
	/// first, and a person earns 6 credits a game from 13 games on.
	pub DefaultTenureThresholds: BoundedVec<indiv_pallet_game::GamesAttended, MaxTenureThresholds> =
		BoundedVec::truncate_from(vec![0, 1, 2, 4, 8, 13]);
	pub GameAirdropSource: AccountId = PalletId(*b"pop/gads").into_account_truncating();
}

impl indiv_pallet_game::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_game::WeightInfo<Runtime>;
	// The game benchmarks sweep `1..=MaxGroupSize` and `1..=MaxRounds` for their linear
	// regressions. The production bounds (6/3) are too small to fit accurate per-player and
	// per-round slopes, so the benchmarking build widens them to 10. The fitted weight
	// formulas stay valid at the production bounds, which only interpolate within the measured
	// range.
	#[cfg(not(feature = "runtime-benchmarks"))]
	type MaxGroupSize = ConstU32<6>;
	#[cfg(feature = "runtime-benchmarks")]
	type MaxGroupSize = ConstU32<10>;
	type UnixTime = RuntimeClock;
	#[cfg(not(feature = "runtime-benchmarks"))]
	type MaxRounds = ConstU32<3>;
	#[cfg(feature = "runtime-benchmarks")]
	type MaxRounds = ConstU32<10>;
	type ManagerOrigin = EnsureRoot<Self::AccountId>;
	type EnsureLiteAlias = indiv_pallet_people_lite::EnsureLiteAliasInContext<Runtime>;
	type NonPlayingKickoutTime = ConstU32<{ 90 * PARA_DAYS }>;
	type MaxGameSchedules = ConstU32<12>;
	type MaxAttendanceHistoryDepth = ConstU32<12>;
	type NftClaimCredits = NftCredits;
	type MaxTenureThresholds = MaxTenureThresholds;
	type DefaultTenureThresholds = DefaultTenureThresholds;
	type DefaultPhaseDurations = GamePhaseDurations;
	type MinStepPhaseDuration = ConstU32<{ 2 * (crate::SLOT_DURATION / 1_000) as u32 }>;
	type AccountSignature = Signature;
	type PlayerStatementLimit = PlayerStatementLimit;
	type PeopleVoteWeight = ConstUint<2>;
	type CandidateVoteWeight = ConstUint<1>;
	// Groups have at least three players, so a game's `max_group_size` is 4 to `MaxGroupSize`.
	// Some game benchmarks schedule games with `max_group_size = 2`, so the benchmarking build
	// keeps the pallet minimum of 2. The weights do not depend on this value.
	#[cfg(not(feature = "runtime-benchmarks"))]
	type MinGroupSize = ConstUint<3>;
	#[cfg(feature = "runtime-benchmarks")]
	type MinGroupSize = ConstUint<2>;
	type AirdropAssetId = <Runtime as pallet_assets::Config>::AssetId;
	type AirdropAssetBalance = Balance;
	type Airdrop = Airdrop;
	type AirdropSource = GameAirdropSource;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = benchmark_utils::GamePalletBenchmarkHelper;
}

impl indiv_pallet_nft_credits::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_nft_credits::WeightInfo<Runtime>;
	type XcmRouter = xcm_config::XcmRouter;
	type NftClaimsParaId = polkadot_runtime_constants::system_parachain::AssetHubParaId;
	// Matches the `NftClaims` index in Asset Hub Polkadot's `construct_runtime!`.
	type NftClaimsPalletIndex = ConstU8<96>;
	type ChannelInfo = ParachainSystem;
	// One tree per block at most, and the offchain worker ships them every block, so the queue
	// only fills while delivery to Asset Hub is down. Far fewer blocks than `AwardRetentionTtl`
	// retains, so the oldest queued tree is one whose awards are still in state and a delivery that
	// outlasts an outage needs no proof rebuilt from events. Eight full messages drain it. A
	// `replay_credit_trees` during the outage breaks that: its tree is claimable on Asset Hub while
	// the delivery is still queued here, so the last claim there asks for a deletion this entry
	// then cannot deliver.
	//
	// An entry is 12 bytes, read at the value's `MaxEncodedLen`, so
	// `authorize_send_credit_trees` pays about 3 KB of the `Normal` proof budget.
	type MaxQueuedCreditTrees = ConstU32<256>;
	// At most Asset Hub's `MaxTreesPerMessage`, otherwise the batches sent there fail to decode.
	type MaxCreditTreesPerMessage = ConstU32<32>;
	type ReplayCooldownSeconds = ConstU64<60>;
	type NftClaimsRemoteWeight = NftClaimsRemoteWeight;
	// Entries are the tree blocks that hold a claimant's credits, so the bound counts games rather
	// than time. A game puts a claimant's credits in at most 19 blocks: 15 for reports and up to
	// two each for the attendance backfill and the tenure claim, whose credits can spill into the
	// next block's buffer. At one game a week `AwardRetentionTtl` spans about 13 games, so the
	// worst case is 247 blocks. The list costs 1 KB at this bound.
	//
	// Being a count, the window shortens as games run more often. Governance sets the schedule and
	// `new_game` only refuses a concurrent game, so back-to-back games would fill this in a day.
	type MaxCreditBlocksPerClaimant = ConstU32<256>;
	// The claims chain's own deadline, which is what the two have to agree on. What it costs this
	// chain follows participation rather than a constant: a player earns at most
	// `(MaxGroupSize - 1) * MaxRounds = 15` report credits and one tenure credit per
	// `MaxTenureThresholds` entry a game, so at one game a week 90 days is about 299 credits,
	// or 19 KB at 65 bytes an award. Retaining personhood needs one game per
	// `NonPlayingKickoutTime` and costs a fraction of that.
	type AwardRetentionTtl = ClaimsChainTreeTtl;
	type EnsureClaimsChainOrigin = EnsureClaimsChainSibling;
	// At least Asset Hub's `MaxTreeDeletionsPerMessage`. A larger message fails to decode here,
	// and the root TTL then removes the roots its deletions named.
	type MaxTreeDeletionsPerMessage = ConstU32<64>;
	type ClaimsChainTreeTtl = ClaimsChainTreeTtl;
	// One block records at most one root, so a day holds 43200 at 2 seconds a block, which 64 per
	// block clears in about 20 minutes. The root TTL is the longer of the two, so a sweep only
	// removes roots the claims chain has given up on, with a month of slack for a backlog.
	type MaxRootsPerSweep = ConstU32<64>;
	// A tree block's awards are `CHUNKS_PER_TREE` keys, each charged at a full chunk, so one block
	// costs about 290 KB of the proof budget and eight of them about half of it. The
	// `integrity_test` is what holds this to the budget. A block records at most one tree block, so
	// a call per block removes them eight times faster than they are made.
	type MaxAwardBlocksPerSweep = ConstU32<8>;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = benchmark_utils::NftCreditsBenchmarkHelper;
}

parameter_types! {
	/// The claims chain's `TreeTtl`, duplicated here. The root TTL this chain sweeps by is
	/// `ROOT_TTL_GRACE` past it, so a root outlives the tree built from it.
	///
	/// Keep it in step with `CreditTreeTtl` in Asset Hub Polkadot. A value below the real one keeps
	/// roots for less time than the claims chain gives a claimant, which strands credits inside
	/// their deadline. A value above it keeps roots after the last credit has expired.
	pub const ClaimsChainTreeTtl: u64 = 90 * 24 * 60 * 60;

	/// Upper bound on what one credit tree of a `receive_credit_trees` batch costs to execute on
	/// the NFT claims chain. Charged to the caller of `replay_credit_trees`, so a repair pays for
	/// the remote work it causes. What bounds replay traffic is `ReplayCooldownSeconds`; this
	/// prices the work the replays that pass it cause.
	///
	/// Derived from the marginal per-tree cost of `receive_credit_trees` on Asset Hub: one
	/// `CreditTrees` read and write, the per-tree execution term, and the `max_size` of a
	/// `CreditTrees` entry in proof. Rounded up, and both dimensions carried, since a batch that
	/// only paid `ref_time` would push a proof no one was charged for. Re-derive it whenever the
	/// claims chain's `indiv_pallet_nft_claims` weights are regenerated; `integrity_test` holds
	/// the whole `replay_credit_trees` charge, surcharge included, to the block's budget.
	pub NftClaimsRemoteWeight: Weight = Weight::from_parts(150_000_000, 2_600);
}

/// Origin check for the parachain the credit trees are delivered to. Only that chain may name the
/// roots this chain deletes.
///
/// Any origin that passes this check can strand a credit, so it accepts that one chain, not
/// siblings in general.
pub struct EnsureClaimsChainSibling;
impl frame_support::traits::EnsureOrigin<RuntimeOrigin> for EnsureClaimsChainSibling {
	type Success = ();

	fn try_origin(o: RuntimeOrigin) -> Result<Self::Success, RuntimeOrigin> {
		let claims_chain = <Runtime as indiv_pallet_nft_credits::Config>::NftClaimsParaId::get();
		match o.clone().into() {
			Ok(cumulus_pallet_xcm::Origin::SiblingParachain(id)) if id == claims_chain => Ok(()),
			_ => Err(o),
		}
	}

	#[cfg(feature = "runtime-benchmarks")]
	fn try_successful_origin() -> Result<RuntimeOrigin, ()> {
		let claims_chain = <Runtime as indiv_pallet_nft_credits::Config>::NftClaimsParaId::get();
		Ok(cumulus_pallet_xcm::Origin::SiblingParachain(claims_chain).into())
	}
}

/// The default game phase durations for 10 000 players, from the estimate in
/// <https://github.com/paritytech/individuality-community/pull/220>.
///
/// `shuffle` is 3x its estimate, as an overrun cancels the game. `player_process` is 2x.
pub struct GamePhaseDurations;
impl Get<PhaseDurationValues> for GamePhaseDurations {
	fn get() -> PhaseDurationValues {
		PhaseDurationValues {
			registration: 20 * 60,
			shuffle: 15 * 60,
			post_shuffle_margin: 30,
			reporting: 120 * 60,
			player_process: 25 * 60,
		}
	}
}

parameter_types! {
	pub const AirdropPalletId: PalletId = PalletId(*b"pop/adrp");
}

/// Reinterprets the bytes of an `AccountId32` as an sr25519 public key.
///
/// An `AccountId32` does not record which scheme its key belongs to, so the conversion cannot
/// tell an sr25519 account from another kind and never fails. An account that is not an sr25519
/// key still cannot take part: the airdrop pallet verifies a VRF signature against these bytes,
/// which fails when they are not a valid sr25519 public key or when the owner holds no sr25519
/// secret for them.
pub struct AccountIdToSr25519Public;
impl sp_runtime::traits::TryConvert<AccountId, sp_core::sr25519::Public>
	for AccountIdToSr25519Public
{
	fn try_convert(account: AccountId) -> Result<sp_core::sr25519::Public, AccountId> {
		let raw: [u8; 32] = account.into();
		Ok(sp_core::sr25519::Public::from_raw(raw))
	}
}

impl indiv_pallet_airdrop::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_airdrop::WeightInfo<Runtime>;
	type MemberService = Members;
	type Suffix = NetworkSuffix;
	type Fungibles = AssetsWithHolder;
	type ManagerOrigin = EnsureRoot<Self::AccountId>;
	type PalletId = AirdropPalletId;
	type UnixTime = RuntimeClock;
	// The relay block randomness is known to the validator producing it as soon as the previous
	// epoch ends, so a player who learns it early could register with keys chosen against it.
	// Winning that way needs the new key to reach personhood within the same game, which is
	// only possible at small player counts. At larger counts such a key cannot win, though it
	// can still keep others from winning. The alternative, using the randomness of one epoch
	// ago, would force a full epoch of waiting between closing registration and drawing winners.
	type Randomness = indiv_pallet_relay_randomness::RelayBlockRandomness<Runtime>;
	type AccountIdToPublic = AccountIdToSr25519Public;
	type ClearLimit = ConstU32<100>;
	type DrawLimit = ConstU32<100>;
	type OffchainWorkerInterval = ConstU32<1>;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = benchmark_utils::AirdropBenchmarkHelper;
}

parameter_types! {
	pub PeopleAirdropsPrizeSource: AccountId = PalletId(*b"pop/pads").into_account_truncating();
}

impl indiv_pallet_people_airdrops::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_people_airdrops::WeightInfo<Runtime>;
	type Suffix = NetworkSuffix;
	type EnsurePerson = indiv_pallet_people::EnsurePersonalAliasInContext<Runtime>;
	type AirdropAssetId = <Runtime as pallet_assets::Config>::AssetId;
	type AirdropAssetBalance = Balance;
	type Airdrop = Airdrop;
	type ManagerOrigin = EnsureRoot<Self::AccountId>;
	type PrizeSource = PeopleAirdropsPrizeSource;
	type Randomness = indiv_pallet_relay_randomness::RelayBlockRandomness<Runtime>;
	type UnixTime = RuntimeClock;
	type MaxScheduleBatch = ConstU32<16>;
	type MaxRegisterBatch = ConstU32<16>;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = benchmark_utils::PeopleAirdropsBenchmarkHelper;
}

parameter_types! {
	/// Time a point stays frozen after its voter bestows or clears it.
	pub const HonourPointFreezeDuration: indiv_pallet_honour::Seconds = 48 * 60 * 60;
	/// Time an honour transaction stays valid after its `call_valid_from`. The pallet requires it
	/// to be at most [`HonourPointFreezeDuration`].
	pub const HonourCallMortality: indiv_pallet_honour::Seconds = 5 * 60;
}

impl indiv_pallet_honour::Config for Runtime {
	type WeightInfo = weights::indiv_pallet_honour::WeightInfo<Runtime>;
	type MemberService = Members;
	type Clock = RuntimeClock;
	type PointFreezeDuration = HonourPointFreezeDuration;
	type CallMortality = HonourCallMortality;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = benchmark_utils::HonourBenchmarkHelper;
}

/// Grants an account a data allowance on the Bulletin Chain, which is where long-term person data
/// lives.
pub struct BulletinDataStore;
impl AllocateStorage<AccountId> for BulletinDataStore {
	fn allocate_storage(who: &AccountId, len: u64, count: u32) -> DispatchResult {
		let call = Self::encode_transaction_storage_call(
			TransactionStorageCalls::AuthorizeAccount(who.clone(), count, len),
		);
		Self::send(call)
	}

	fn refresh_allocation(who: &AccountId) -> DispatchResult {
		let call = Self::encode_transaction_storage_call(
			TransactionStorageCalls::RefreshAccountAuthorization(who.clone()),
		);
		Self::send(call)
	}
}

impl BulletinDataStore {
	/// The long-term storage protocol is a sibling-parachain protocol. Governance may correct the
	/// Bulletin para-id, but may not redirect allocations to the relay chain or an arbitrary XCM
	/// interior, where a successful local send would otherwise remain a silent remote no-op.
	pub(crate) fn bulletin_chain_location() -> Result<Location, DispatchError> {
		let destination = dynamic_params::bulletin_storage::BulletinChainLocation::get();
		if destination.parents == 1 &&
			matches!(destination.interior.as_slice(), [Junction::Parachain(_)])
		{
			Ok(destination)
		} else {
			Err(DispatchError::Other("Bulletin destination must be a sibling parachain"))
		}
	}

	fn encode_transaction_storage_call(
		call: TransactionStorageCalls<AccountId>,
	) -> alloc::vec::Vec<u8> {
		let mut encoded = alloc::vec![
			dynamic_params::bulletin_storage::BulletinTransactionStoragePalletIndex::get(),
		];
		encoded.extend(call.encode());
		encoded
	}

	fn send(call: alloc::vec::Vec<u8>) -> DispatchResult {
		let program = Xcm(alloc::vec![
			UnpaidExecution { weight_limit: WeightLimit::Unlimited, check_origin: None },
			Transact { origin_kind: OriginKind::Xcm, fallback_max_weight: None, call: call.into() },
		]);

		send_xcm::<xcm_config::XcmRouter>(Self::bulletin_chain_location()?, program)
			.map(|_| ())
			.map_err(|_| pallet_xcm::Error::<Runtime>::SendFailure)?;
		Ok(())
	}
}

#[cfg(feature = "runtime-benchmarks")]
pub mod benchmark_utils {
	use super::*;
	use alloc::{vec, vec::Vec};
	use frame_support::{
		dispatch::RawOrigin,
		traits::{
			fungibles::{Create, Inspect, Mutate},
			UnixTime,
		},
	};
	use indiv_support::{
		genesis::ring_verifier_builder_params,
		traits::{AddOnlyPeopleTrait, AppendOnlyMembers, RingMode},
	};
	use sp_runtime::traits::{AccountIdConversion, IdentifyAccount};
	use verifiable::ring::RingDomainSize;

	/// Reads `pallet_timestamp::Now` directly, deliberately skipping `pallet_timestamp::Pallet`'s
	/// `UnixTime` impl so that the `log::error!` it emits for a zero timestamp does not fire on
	/// every call during benchmarking. Behaviour is otherwise identical.
	pub struct BenchmarkClock;
	impl UnixTime for BenchmarkClock {
		fn now() -> core::time::Duration {
			core::time::Duration::from_millis(pallet_timestamp::Now::<Runtime>::get())
		}
	}

	pub struct PeopleLiteBenchmarkHelper;
	impl indiv_pallet_people_lite::BenchmarkHelper<AccountId, Signature> for PeopleLiteBenchmarkHelper {
		fn sign_message(message: &[u8]) -> (AccountId, Signature) {
			<() as indiv_pallet_people_lite::BenchmarkHelper<AccountId, Signature>>::sign_message(
				message,
			)
		}

		/// The last context [`LiteAccountContexts`] compares against.
		fn worst_case_account_context(_default: Context) -> Context {
			indiv_pallet_score::Pallet::<Runtime>::score_context()
		}
	}

	/// Stands in for [`BulletinDataStore`] so that benchmarks do not drive the XCMP queue for a
	/// destination the benchmark state has no channel to.
	pub struct BenchmarkDataStore;
	impl AllocateStorage<AccountId> for BenchmarkDataStore {
		fn allocate_storage(_who: &AccountId, _len: u64, _count: u32) -> DispatchResult {
			Ok(())
		}

		fn refresh_allocation(_who: &AccountId) -> DispatchResult {
			Ok(())
		}
	}

	/// Idempotently creates the stable asset so the value-carrying flows have something to move.
	pub fn ensure_stable_asset_exists() {
		let asset = HollarLocation::get();
		if !<Assets as Inspect<AccountId>>::asset_exists(asset.clone()) {
			<Assets as Create<AccountId>>::create(
				asset,
				CoinagePalletId::get().into_account_truncating(),
				true,
				1u128,
			)
			.expect("benchmark: stable asset must be creatable");
		}
	}

	pub fn ensure_score_asset_exists() {
		let asset = ScoreAssetLocation::get();
		if !<Assets as Inspect<AccountId>>::asset_exists(asset.clone()) {
			<Assets as Create<AccountId>>::create(
				asset,
				AirdropPalletId::get().into_account_truncating(),
				true,
				1u128,
			)
			.expect("benchmark: external asset must be creatable");
		}
	}

	/// A deterministic ring member derived from `seed`.
	pub fn member_from_seed(
		seed: u64,
	) -> <BandersnatchVrfVerifiable as GenerateVerifiable>::Member {
		let mut entropy = [0u8; 32];
		entropy[..8].copy_from_slice(&seed.to_le_bytes()[..]);
		let secret = BandersnatchVrfVerifiable::new_secret(entropy);
		BandersnatchVrfVerifiable::member_from_secret(&secret)
	}

	pub struct AirdropBenchmarkHelper;
	impl indiv_pallet_airdrop::benchmarking::BenchmarkHelper<Runtime> for AirdropBenchmarkHelper {
		fn set_unix_time(now: core::time::Duration) {
			pallet_timestamp::Now::<Runtime>::put(now.as_millis() as u64);
		}

		fn create_asset_id_parameter(id: u32) -> <Runtime as pallet_assets::Config>::AssetId {
			// The airdrop pot holds and transfers the prize asset, so it has to exist.
			let location = Location::new(
				1,
				[Parachain(ASSET_HUB_ID), PalletInstance(50), GeneralIndex(id as u128)],
			);
			if !<Assets as Inspect<AccountId>>::asset_exists(location.clone()) {
				<Assets as Create<AccountId>>::create(
					location.clone(),
					AirdropPalletId::get().into_account_truncating(),
					true,
					1u128,
				)
				.expect("benchmark: airdrop prize asset must be creatable");
			}
			location
		}

		fn build_membership_proof(
			context: &indiv_support::traits::Context,
			message: &[u8],
			member_seed: u32,
		) -> (indiv_pallet_airdrop::ProofOf<Runtime>, indiv_support::traits::Alias) {
			use indiv_support::{
				crypto::BandersnatchSuite,
				genesis::ring_verifier_builder_params,
				traits::{RingMode, PEOPLE_IDENTIFIER},
			};
			use verifiable::ring::RingDomainSize;

			type Crypto = BandersnatchVrfVerifiable;

			let ring_exponent = MembersFlexibleRingExponent::get();
			let domain: RingDomainSize =
				ring_exponent.try_into().expect("RingExponent → RingDomainSize");
			let chunks = ring_verifier_builder_params::<BandersnatchSuite>(domain);

			let mut entropy = [0u8; 32];
			entropy[..4].copy_from_slice(&member_seed.to_le_bytes());
			let secret = Crypto::new_secret(entropy);
			let member = Crypto::member_from_secret(&secret);

			// Build a single-member ring with `member`. The resulting `members` value is the
			// on-chain ring root we seed below so verification at `(PEOPLE_IDENTIFIER, ring=0,
			// rev=0)` succeeds.
			let mut intermediate = Crypto::start_members(domain);
			Crypto::push_members(&mut intermediate, core::iter::once(member), |range| {
				Ok(chunks[range].to_vec())
			})
			.expect("push_members for single bench member");
			let members = Crypto::finish_members(intermediate.clone());

			// Seed the Members pallet so `verify_membership(PEOPLE_IDENTIFIER, 0, 0, ...)`
			// works.
			if indiv_pallet_members::Collections::<Runtime>::get(PEOPLE_IDENTIFIER).is_none() {
				indiv_pallet_members::Collections::<Runtime>::insert(
					PEOPLE_IDENTIFIER,
					indiv_pallet_members::types::CollectionInfo {
						owner: indiv_pallet_members::types::CollectionOwner::External(
							PeopleCollectionOwner::get(),
						),
						mode: RingMode::Flexible,
						ring_size: ring_exponent,
						self_inclusion_delay: Some(SelfInclusionDelayValue::get()),
					},
				);
			}
			indiv_pallet_members::Root::<Runtime>::insert(
				PEOPLE_IDENTIFIER,
				0u32,
				indiv_pallet_members::types::RingRoot {
					root: members.clone(),
					revision: 0,
					intermediate,
				},
			);

			let commitment =
				Crypto::open(domain, &member, core::iter::once(member)).expect("open commitment");
			let (proof, _aliases) =
				Crypto::create_multi_context(commitment, &secret, &[&context[..]], message)
					.expect("create membership proof");
			let alias = Crypto::alias_in_context(&secret, &context[..]).expect("alias_in_context");
			(proof, alias)
		}

		fn account_keypair_for(seed: u32) -> (AccountId, sp_core::sr25519::Pair) {
			use sp_core::Pair as _;
			let mut entropy = [0u8; 32];
			entropy[..4].copy_from_slice(&seed.to_le_bytes());
			let pair = sp_core::sr25519::Pair::from_seed(&entropy);
			let account_id: AccountId =
				sp_runtime::MultiSigner::Sr25519(pair.public()).into_account();
			(account_id, pair)
		}
	}

	/// Benchmark hooks for the people-airdrops pallet: places draws into lifecycle phases by
	/// writing the airdrop pallet's storage directly, since the `Airdrop` trait deliberately
	/// cannot.
	pub struct PeopleAirdropsBenchmarkHelper;

	impl indiv_pallet_people_airdrops::benchmarking::BenchmarkHelper<Runtime>
		for PeopleAirdropsBenchmarkHelper
	{
		fn fund_prize_source(
			source: &AccountId,
			draws: u32,
		) -> alloc::vec::Vec<indiv_pallet_people_airdrops::AirdropEventInfoOf<Runtime>> {
			use indiv_pallet_airdrop::{
				benchmarking::BenchmarkHelper as _, pallet::SupportedAssets,
			};
			const BENCH_ASSET_BASE: u32 = 42;
			const BENCH_PRIZE: Balance = 1_000;
			// `UnixTime::now` is read on the claim path; make sure it is past genesis.
			if pallet_timestamp::Now::<Runtime>::get() == 0 {
				Self::set_unix_time(1);
			}
			let pot = indiv_pallet_airdrop::Pallet::<Runtime>::airdrop_pot_id();
			// One distinct asset per draw so a batch schedule touches distinct asset storage per
			// draw (see the `BenchmarkHelper` trait doc).
			(0..draws)
				.map(|i| {
					let asset_id =
						AirdropBenchmarkHelper::create_asset_id_parameter(BENCH_ASSET_BASE + i);
					// Mirror `enable_asset`: mark the asset supported and keep the pot's asset
					// account alive.
					if !SupportedAssets::<Runtime>::contains_key(&asset_id) {
						Assets::mint_into(asset_id.clone(), &pot, 1).expect("fund pot ed");
						SupportedAssets::<Runtime>::insert(&asset_id, 1u128);
					}
					Assets::mint_into(asset_id.clone(), source, BENCH_PRIZE)
						.expect("fund prize source");
					indiv_pallet_people_airdrops::AirdropEventInfoOf::<Runtime> {
						product_name: Default::default(),
						prize: indiv_pallet_airdrop::types::AirdropPrize {
							asset_id,
							asset_amount: BENCH_PRIZE,
							max_winners: 1,
							winner_cap: sp_runtime::Permill::one(),
						},
						registration_starts: 100,
						draw_time: 200,
						end_time: 300,
					}
				})
				.collect()
		}

		fn open_registration(event_id: &indiv_pallet_airdrop::types::EventId) {
			indiv_pallet_airdrop::pallet::Events::<Runtime>::mutate(event_id, |event| {
				if let Some(event) = event {
					event.status =
						indiv_pallet_airdrop::types::Status::Registering { total_participants: 0 };
				}
			});
		}

		fn start_claiming(event_id: &indiv_pallet_airdrop::types::EventId) {
			use indiv_pallet_airdrop::pallet::{Registrations, Winners};
			let registrations =
				Registrations::<Runtime>::iter_prefix(event_id).collect::<alloc::vec::Vec<_>>();
			for (slot, entry) in &registrations {
				Winners::<Runtime>::insert(event_id, entry.clone(), *slot);
			}
			indiv_pallet_airdrop::pallet::Events::<Runtime>::mutate(event_id, |event| {
				if let Some(event) = event {
					event.status = indiv_pallet_airdrop::types::Status::Claiming {
						total_participants: registrations.len() as u32,
						effective_winners: registrations.len() as u32,
						claimed: 0,
					};
				}
			});
		}

		fn count_registrations(event_id: &indiv_pallet_airdrop::types::EventId) -> u32 {
			indiv_pallet_airdrop::pallet::Registrations::<Runtime>::iter_prefix(event_id).count()
				as u32
		}

		fn count_winners(event_id: &indiv_pallet_airdrop::types::EventId) -> u32 {
			indiv_pallet_airdrop::pallet::Winners::<Runtime>::iter_prefix(event_id).count() as u32
		}

		fn set_unix_time(now_secs: u64) {
			pallet_timestamp::Now::<Runtime>::put(now_secs * 1_000);
		}
	}

	pub struct ChunksManagerBenchHelper;
	impl
		indiv_pallet_chunks_manager::BenchmarkHelper<
			<BandersnatchVrfVerifiable as GenerateVerifiable>::StaticChunk,
		> for ChunksManagerBenchHelper
	{
		fn chunk_page() -> Vec<<BandersnatchVrfVerifiable as GenerateVerifiable>::StaticChunk> {
			// This fixed maximum domain is intentional: it selects the chunk-page-size fixture.
			ring_verifier_builder_params(RingDomainSize::Domain16)
				.into_iter()
				.take(255)
				.collect()
		}
	}

	pub struct MembersBenchHelper;
	impl
		indiv_pallet_members::BenchmarkHelper<
			<BandersnatchVrfVerifiable as GenerateVerifiable>::StaticChunk,
		> for MembersBenchHelper
	{
		fn initialize_chunks(
			ring_size: RingExponent,
		) -> Vec<<BandersnatchVrfVerifiable as GenerateVerifiable>::StaticChunk> {
			let domain_size: RingDomainSize =
				ring_size.try_into().expect("ring exponent maps to a ring domain size; qed");
			ring_verifier_builder_params(domain_size)
		}

		fn set_time(now: core::time::Duration) {
			pallet_timestamp::Now::<Runtime>::put(now.as_millis() as u64);
		}

		fn set_valid_time() {
			pallet_timestamp::Now::<Runtime>::put(
				core::time::Duration::from_secs(5).as_millis() as u64
			);
		}
	}

	pub struct PeopleBenchHelper;
	impl
		indiv_pallet_people::BenchmarkHelper<
			<BandersnatchVrfVerifiable as GenerateVerifiable>::StaticChunk,
		> for PeopleBenchHelper
	{
		/// The benchmarks use this as their `worst_case_account_context` too, so return the last
		/// context [`AccountContexts`] checks: it is the one that makes `contains` evaluate every
		/// comparison before matching.
		fn valid_account_context() -> Context {
			indiv_pallet_resources::Pallet::<Runtime>::resources_context()
		}

		fn initialize_chunks() -> Vec<<BandersnatchVrfVerifiable as GenerateVerifiable>::StaticChunk>
		{
			let domain: RingDomainSize = MembersFlexibleRingExponent::get()
				.try_into()
				.expect("people ring exponent maps to a ring domain size");
			ring_verifier_builder_params(domain)
		}
	}

	pub struct ResourcesBenchHelper;
	impl indiv_pallet_resources::benchmarking::BenchmarkHelper<Runtime> for ResourcesBenchHelper {
		fn set_time(now: core::time::Duration) {
			pallet_timestamp::Now::<Runtime>::put(now.as_millis() as u64);
		}

		fn sign_message(message: &[u8]) -> (AccountId, MultiSignature) {
			use sp_core::Pair;
			let entropy = [1u8; 32];
			let pair = sp_core::ed25519::Pair::from_seed(&entropy);
			let account: AccountId = pair.public().into_account().into();
			let secret = ed25519_zebra::SigningKey::from(entropy);
			let signature = sp_core::ed25519::Signature::from_raw(secret.sign(message).into());
			(account, signature.into())
		}
	}

	pub struct MembersNotifierBenchHelper;
	impl indiv_pallet_members_notifier::benchmarking::BenchmarkHelper<Runtime>
		for MembersNotifierBenchHelper
	{
		fn init() {
			use cumulus_pallet_parachain_system::RelevantMessagingState;
			use cumulus_primitives_core::relay_chain::AbridgedHrmpChannel;

			// The timestamp must exceed `ReplayCooldownSeconds` (60s) so that the `request_replay`
			// benchmark passes the cooldown check.
			pallet_timestamp::Now::<Runtime>::put(120_000u64);

			// Fake HRMP egress channels so benchmarks that send XCM succeed. They use para ids
			// `0..MaxSubscribers` and `1000..1000 + MaxSubscribers`.
			let max_subscribers =
				<Runtime as indiv_pallet_members_notifier::Config>::MaxSubscribers::get();
			let channel = AbridgedHrmpChannel {
				max_capacity: 1000,
				max_total_size: 1_000_000,
				max_message_size: 100_000,
				msg_count: 0,
				total_size: 0,
				mqc_head: None,
			};
			let mut egress_channels: Vec<(ParaId, AbridgedHrmpChannel)> = (0..max_subscribers)
				.chain(1000..1000 + max_subscribers)
				.map(|i| (ParaId::from(i), channel.clone()))
				.collect();
			egress_channels.sort_by_key(|(id, _)| *id);
			egress_channels.dedup_by_key(|(id, _)| *id);

			let messaging_state =
				cumulus_pallet_parachain_system::relay_state_snapshot::MessagingStateSnapshot {
					dmq_mqc_head: Default::default(),
					relay_dispatch_queue_remaining_capacity: Default::default(),
					ingress_channels: Vec::new(),
					egress_channels,
				};
			RelevantMessagingState::<Runtime>::put(messaging_state);
		}

		fn setup_ring_roots(count: u32) {
			// This fixed smallest domain is intentional: this transport fixture never proves
			// membership.
			let intermediate = BandersnatchVrfVerifiable::start_members(RingDomainSize::Domain11);
			let root = BandersnatchVrfVerifiable::finish_members(intermediate.clone());

			// Matches the `test_identifier` helper in the notifier benchmarking module.
			fn test_identifier(index: u32) -> Identifier {
				let mut id = [0u8; 32];
				id[..4].copy_from_slice(&index.to_be_bytes());
				id
			}
			assert_eq!(
				test_identifier(0xDEADBEEF),
				hex_literal::hex!(
					"deadbeef00000000000000000000000000000000000000000000000000000000"
				),
				"test_identifier drifted — sync with pallets/members-notifier/src/benchmarking.rs",
			);

			// Populate ring roots for every identifier the benchmarks may reference: they spread
			// pending updates across `MaxCollections` identifiers.
			let max_collections =
				<Runtime as indiv_pallet_members_notifier::Config>::MaxCollections::get();
			for coll in 0..max_collections {
				let identifier = test_identifier(coll);
				for i in 0..count {
					let ring_root = indiv_pallet_members::RingRoot::<Runtime> {
						root: root.clone(),
						revision: 0,
						intermediate: intermediate.clone(),
					};
					indiv_pallet_members::Root::<Runtime>::insert(identifier, i, ring_root);
				}
				indiv_pallet_members::CurrentRingIndex::<Runtime>::insert(identifier, count - 1);
			}
		}

		fn set_max_message_size(size: u32) {
			use cumulus_pallet_parachain_system::RelevantMessagingState;

			// Shrinking each egress channel's `max_message_size` triggers the worst-case chunking
			// path in `send_batch`. `init` must have run before this.
			let mut state = RelevantMessagingState::<Runtime>::get()
				.expect("BenchmarkHelper::init must run before set_max_message_size");
			for (_, channel) in state.egress_channels.iter_mut() {
				channel.max_message_size = size;
			}
			RelevantMessagingState::<Runtime>::put(state);
		}
	}

	pub struct CoinageBenchHelper;
	impl indiv_pallet_coinage::BenchmarkHelper<Runtime> for CoinageBenchHelper {
		fn setup_assets() {
			use frame_support::traits::fungibles::{Inspect, Mutate};

			ensure_stable_asset_exists();
			if indiv_pallet_coinage::AssetToInstance::<Runtime>::iter_key_prefix(
				HollarLocation::get(),
			)
			.next()
			.is_none()
			{
				let asset = HollarLocation::get();
				<AssetsWithHolder as Mutate<_>>::mint_into(
					asset.clone(),
					&Coinage::pallet_account(),
					<AssetsWithHolder as Inspect<_>>::minimum_balance(asset.clone()),
				)
				.expect("benchmark: coinage pallet account must be fundable");
				Coinage::create_sufficient_instance(
					RuntimeOrigin::root(),
					asset,
					HOLLAR_UNITS / 100,
				)
				.expect("benchmark: sufficient coinage instance must be creatable");
			}
		}

		fn setup_asset_without_instance() -> Location {
			use frame_support::traits::fungibles::{Inspect, Mutate};

			ensure_stable_asset_exists();
			let asset = HollarLocation::get();
			<AssetsWithHolder as Mutate<_>>::mint_into(
				asset.clone(),
				&Coinage::pallet_account(),
				<AssetsWithHolder as Inspect<_>>::minimum_balance(asset.clone()),
			)
			.expect("benchmark: coinage pallet account must be fundable");
			asset
		}

		fn fund_account(who: &AccountId, amount: Balance) {
			<AssetsWithHolder as Mutate<_>>::mint_into(HollarLocation::get(), who, amount)
				.expect("benchmark: account must be fundable");
		}

		fn create_extra_asset(seed: u32, who: &AccountId) -> Location {
			use frame_support::traits::fungibles::{Create, Mutate};

			let asset = Self::extra_asset_id(seed);
			if !Assets::asset_exists(asset.clone()) {
				<Assets as Create<_>>::create(
					asset.clone(),
					CoinagePalletId::get().into_account_truncating(),
					true,
					1u128,
				)
				.expect("benchmark: extra asset must be creatable");
			}
			<AssetsWithHolder as Mutate<_>>::mint_into(asset.clone(), who, 1_000_000 * UNITS)
				.expect("benchmark: extra asset must be fundable");
			asset
		}

		fn extra_asset_id(seed: u32) -> Location {
			Location::new(
				1,
				[Parachain(1000), PalletInstance(50), GeneralIndex(1_000_000u128 + seed as u128)],
			)
		}

		fn set_time(now: core::time::Duration) {
			pallet_timestamp::Now::<Runtime>::put(now.as_millis() as u64);
		}

		fn setup_fee_conversion() {
			use alloc::boxed::Box;
			use frame_support::traits::fungible::Mutate as _;

			let native = xcm_config::RelayLocation::get();
			let asset = HollarLocation::get();
			if pallet_asset_conversion::Pools::<Runtime>::contains_key((
				native.clone(),
				asset.clone(),
			)) {
				return;
			}

			let native_liquidity = 1_000 * UNITS;
			let asset_liquidity = 1_000 * HOLLAR_UNITS;
			let provider: AccountId = [42u8; 32].into();

			Balances::mint_into(&provider, native_liquidity.saturating_mul(2))
				.expect("benchmark: liquidity provider must be fundable with DOT");
			Self::fund_account(&provider, asset_liquidity.saturating_mul(2));

			let origin = RuntimeOrigin::signed(provider.clone());
			AssetConversion::create_pool(
				origin.clone(),
				Box::new(native.clone()),
				Box::new(asset.clone()),
			)
			.expect("benchmark: fee conversion pool must be creatable");
			AssetConversion::add_liquidity(
				origin,
				Box::new(native),
				Box::new(asset),
				native_liquidity,
				asset_liquidity,
				1,
				1,
				provider,
			)
			.expect("benchmark: fee conversion pool must accept liquidity");

			// Top up the unload caller; fee-failure benchmarks need exact funding.
			let caller: AccountId = frame_benchmarking::account("caller", 0, 0);
			let fee_reserve = Coinage::get_paid_unload_token_fee_quote_in_asset(0, 1)
				.expect("benchmark: fee conversion pool must provide a quote");
			Self::fund_account(&caller, fee_reserve);
		}

		fn create_people_proof(
			context: &[u8],
			msg: &[u8],
			_alias: Alias,
		) -> indiv_pallet_people::MembershipProof<Runtime> {
			// Initialize the people collection and chunks if not already created.
			indiv_pallet_people::Pallet::<Runtime>::initialize_people_collection();
			let ring_exponent = <Runtime as indiv_pallet_people::Config>::RingExponent::get();
			indiv_pallet_members::Pallet::<Runtime>::initialize_chunks(ring_exponent);

			let secret = BandersnatchVrfVerifiable::new_secret(sp_crypto_hashing::twox_256(
				b"people_for_coinage:42",
			));
			let member = BandersnatchVrfVerifiable::member_from_secret(&secret);

			// Onboard members immediately.
			indiv_pallet_members::OnboardingSize::<Runtime>::insert(
				indiv_pallet_people::PEOPLE_MEMBER_IDENTIFIER,
				1,
			);
			indiv_pallet_people::Pallet::<Runtime>::force_recognize_personhood(
				RawOrigin::Root.into(),
				vec![member],
			)
			.expect("benchmark: personhood must be recognized");
			indiv_pallet_members::Pallet::<Runtime>::process_maintenance();

			let ring_index: RingIndex = 0;
			let domain: RingDomainSize = ring_exponent
				.try_into()
				.expect("people ring exponent maps to a ring domain size");
			let ring_keys = indiv_pallet_members::RingKeys::<Runtime>::get((
				indiv_pallet_people::PEOPLE_MEMBER_IDENTIFIER,
				ring_index,
				0u32,
			));
			let commitment =
				BandersnatchVrfVerifiable::open(domain, &member, ring_keys.into_iter())
					.expect("benchmark: commitment must open");
			let (proof, _alias) =
				BandersnatchVrfVerifiable::create(commitment, &secret, context, msg)
					.expect("benchmark: proof must be creatable");

			indiv_pallet_people::MembershipProof { proof, ring: ring_index, revision: 0 }
		}

		fn create_lite_people_proof(
			context: &[u8],
			msg: &[u8],
			_alias: Alias,
		) -> indiv_pallet_people::MembershipProof<Runtime> {
			use sp_core::Pair;

			let ring_exponent = LitePeopleRingExponent::get();
			indiv_pallet_members::Pallet::<Runtime>::initialize_chunks(ring_exponent);

			let pair = sp_core::ed25519::Pair::from_seed(&[77u8; 32]);
			let account: AccountId = pair.public().into_account().into();

			let ring_secret = BandersnatchVrfVerifiable::new_secret([88u8; 32]);
			let ring_member = BandersnatchVrfVerifiable::member_from_secret(&ring_secret);

			indiv_pallet_people_lite::LitePeople::<Runtime>::insert(
				&account,
				indiv_pallet_people_lite::types::LitePersonInfo {
					ring_vrf_key: ring_member,
					method: indiv_pallet_people_lite::types::RecognitionMethod::UniqueDevice(
						account.clone(),
					),
				},
			);
			frame_system::Pallet::<Runtime>::inc_sufficients(&account);
			Members::create_collection(
				LitePeopleCollectionOwner::get(),
				indiv_pallet_people_lite::LITE_PEOPLE_MEMBER_IDENTIFIER,
				LitePeopleOnboardingSize::get(),
				RingMode::AppendOnly,
				ring_exponent,
				None,
			)
			.expect("benchmark: lite people collection must be created");
			Members::add_members(
				indiv_pallet_people_lite::LITE_PEOPLE_MEMBER_IDENTIFIER,
				vec![ring_member],
			)
			.expect("benchmark: lite people member must be added");
			indiv_pallet_members::OnboardingSize::<Runtime>::insert(
				indiv_pallet_people_lite::LITE_PEOPLE_MEMBER_IDENTIFIER,
				1,
			);
			indiv_pallet_members::Pallet::<Runtime>::process_maintenance();

			let ring_index: RingIndex = 0;
			let domain: RingDomainSize = ring_exponent
				.try_into()
				.expect("lite people ring exponent maps to a ring domain size");
			let ring_keys = indiv_pallet_members::RingKeys::<Runtime>::get((
				indiv_pallet_people_lite::LITE_PEOPLE_MEMBER_IDENTIFIER,
				ring_index,
				0u32,
			));
			let commitment =
				BandersnatchVrfVerifiable::open(domain, &ring_member, ring_keys.into_iter())
					.expect("benchmark: commitment must open");
			let (proof, _) =
				BandersnatchVrfVerifiable::create(commitment, &ring_secret, context, msg)
					.expect("benchmark: lite proof must be creatable");

			indiv_pallet_people::MembershipProof { proof, ring: ring_index, revision: 0 }
		}
	}

	pub struct HonourBenchmarkHelper;
	impl indiv_pallet_honour::benchmarking::BenchmarkHelper<Runtime> for HonourBenchmarkHelper {
		fn set_time(now: indiv_pallet_honour::Seconds) {
			pallet_timestamp::Now::<Runtime>::put(now.saturating_mul(1_000));
		}

		fn seed_and_create_proof(
			contexts: &[Context],
			message: &[u8],
		) -> indiv_pallet_honour::RingProofOf<Runtime> {
			// Build a people ring with one member in the member service. This is the targeted
			// setup of the proof benchmarks of `indiv_pallet_people`, which costs less than the
			// full `process_maintenance` sweep on every benchmark repeat.
			indiv_pallet_people::Pallet::<Runtime>::initialize_people_collection();
			let ring_exponent = <Runtime as indiv_pallet_people::Config>::RingExponent::get();
			Members::initialize_chunks(ring_exponent);

			let secret = BandersnatchVrfVerifiable::new_secret(sp_crypto_hashing::twox_256(
				b"honour-bench-voter",
			));
			let member = BandersnatchVrfVerifiable::member_from_secret(&secret);

			// The people collection onboards in cohorts of `PEOPLE_ONBOARDING_SIZE`, so a lone
			// voter would stay queued and the ring would be built without it.
			indiv_pallet_members::OnboardingSize::<Runtime>::insert(
				indiv_pallet_people::PEOPLE_MEMBER_IDENTIFIER,
				1,
			);
			let ring_index: RingIndex = 0;
			Members::add_members(indiv_pallet_people::PEOPLE_MEMBER_IDENTIFIER, vec![member])
				.expect("benchmark: ring member must be added");
			Members::onboard_all_and_build_ring(
				indiv_pallet_people::PEOPLE_MEMBER_IDENTIFIER,
				ring_index,
			)
			.expect("benchmark: people ring must be built");

			// Open a commitment against the members of the ring that the member service built.
			let ring_members =
				Members::ring_members(indiv_pallet_people::PEOPLE_MEMBER_IDENTIFIER, ring_index);
			let domain: RingDomainSize = ring_exponent
				.try_into()
				.expect("people ring exponent maps to a ring domain size");
			let commitment =
				BandersnatchVrfVerifiable::open(domain, &member, ring_members.into_iter())
					.expect("benchmark: commitment must open");

			let contexts = contexts.iter().map(|context| &context[..]).collect::<Vec<_>>();
			let (proof, _) = BandersnatchVrfVerifiable::create_multi_context(
				commitment, &secret, &contexts, message,
			)
			.expect("benchmark: proof must be creatable");
			proof
		}
	}

	pub struct OriginRestrictionBenchmarkHelper;
	impl indiv_pallet_origin_restriction::BenchmarkHelper<OriginCaller, RuntimeCall>
		for OriginRestrictionBenchmarkHelper
	{
		/// The statement store holder pair, whose allowance computes the replacement fee estimate
		/// on every validation, so the extension weight covers that cost.
		fn excess_pair() -> (OriginCaller, RuntimeCall) {
			(
				OriginCaller::Resources(indiv_pallet_resources::Origin::StmtStoreHolder([0u8; 32])),
				RuntimeCall::Resources(
					indiv_pallet_resources::Call::replace_statement_store_account {
						period: 0,
						alias: [0u8; 32],
						new_account: AccountId::new([0u8; 32]),
						since: 0,
					},
				),
			)
		}
	}

	/// What the credits benchmarks cannot set up themselves: only the runtime knows how its HRMP
	/// channels are made.
	pub struct NftCreditsBenchmarkHelper;
	impl indiv_pallet_nft_credits::benchmarking::BenchmarkHelper for NftCreditsBenchmarkHelper {
		fn set_unix_time(secs: u64) {
			// `pallet_timestamp` holds the clock in milliseconds, and its `set` is an inherent, so
			// this writes the value straight to storage.
			pallet_timestamp::Now::<Runtime>::put(secs.saturating_mul(1_000));
		}

		fn open_nft_claims_channel(max_message_size: u32) {
			use cumulus_pallet_parachain_system::RelevantMessagingState;
			use cumulus_primitives_core::relay_chain::AbridgedHrmpChannel;

			let channel = AbridgedHrmpChannel {
				max_capacity: 1000,
				max_total_size: 1_000_000,
				max_message_size,
				msg_count: 0,
				total_size: 0,
				mqc_head: None,
			};
			let claims_chain =
				<Runtime as indiv_pallet_nft_credits::Config>::NftClaimsParaId::get();
			let mut messaging_state = RelevantMessagingState::<Runtime>::get().unwrap_or(
				cumulus_pallet_parachain_system::relay_state_snapshot::MessagingStateSnapshot {
					dmq_mqc_head: Default::default(),
					relay_dispatch_queue_remaining_capacity: Default::default(),
					ingress_channels: Vec::new(),
					egress_channels: Vec::new(),
				},
			);
			messaging_state.egress_channels.retain(|(id, _)| *id != claims_chain);
			messaging_state.egress_channels.push((claims_chain, channel));
			messaging_state.egress_channels.sort_by_key(|(id, _)| *id);
			RelevantMessagingState::<Runtime>::put(messaging_state);
		}
	}

	pub struct GamePalletBenchmarkHelper {}

	impl GamePalletBenchmarkHelper {
		fn sign(seed: u64, msg: &[u8]) -> Signature {
			let mut entropy = [0u8; 32];
			entropy[..8].copy_from_slice(&seed.to_le_bytes()[..]);
			// sp-core doesn't expose the signing for the runtime, so we use the underlying library
			let secret = ed25519_zebra::SigningKey::from(entropy);
			sp_core::ed25519::Signature::from_raw(secret.sign(msg).into()).into()
		}

		fn create_account_id(seed: u64) -> AccountId {
			use sp_core::Pair;
			use sp_runtime::traits::IdentifyAccount;
			let mut entropy = [0u8; 32];
			entropy[..8].copy_from_slice(&seed.to_le_bytes()[..]);
			let pair = sp_core::ed25519::Pair::from_seed(&entropy);
			pair.public().into_account().into()
		}
	}

	parameter_types! {
		/// The hold reason of [`V2PlayDeposit`].
		pub const PlayDepositReason: RuntimeHoldReason =
			RuntimeHoldReason::Game(indiv_pallet_game::HoldReason::PlayDeposit);
	}

	/// The play deposit of storage version 2 of the game. This chain starts the game at storage
	/// version 3, so only the benchmarks of the game's migration to version 3 use it.
	pub type V2PlayDeposit = HoldConsideration<
		AccountId,
		Balances,
		PlayDepositReason,
		sp_runtime::traits::Identity,
		Balance,
	>;

	impl
		indiv_pallet_game::BenchmarkHelper<
			Signature,
			AccountId,
			<Runtime as pallet_assets::Config>::AssetId,
		> for GamePalletBenchmarkHelper
	{
		type V2PlayDepositFootprint = Balance;
		type V2PlayDeposit = V2PlayDeposit;

		fn create_account(seed: u64) -> AccountId {
			Self::create_account_id(seed)
		}

		fn sign_account(seed: u64, msg: &[u8]) -> Signature {
			Self::sign(seed, msg)
		}

		fn set_valid_time() {
			Timestamp::set_timestamp(1u32.into());
		}

		fn set_time(now: core::time::Duration) {
			// We don't call `set_timestamp` directly because it triggers checks such as aura slot
			pallet_timestamp::Now::<Runtime>::put(now.as_millis() as u64);
		}

		fn airdrop_asset_id() -> <Runtime as pallet_assets::Config>::AssetId {
			ScoreAssetLocation::get()
		}
	}
}
