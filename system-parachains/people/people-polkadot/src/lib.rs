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

#![cfg_attr(not(feature = "std"), no_std)]
#![recursion_limit = "256"]
#[cfg(feature = "std")]
include!(concat!(env!("OUT_DIR"), "/wasm_binary.rs"));

extern crate alloc;

pub mod assets;
// Genesis preset configurations.
pub mod genesis_config_presets;
pub mod individuality;
pub mod parameters;
pub mod people;
#[cfg(test)]
mod tests;
mod weights;
pub mod xcm_config;

use alloc::{borrow::Cow, vec, vec::Vec};
use assets_common::local_and_foreign_assets::TargetFromLeft;
use authority_discovery_primitives::AuthorityId as AuthorityDiscoveryId;
use codec::{Decode, DecodeWithMemTracking, Encode, MaxEncodedLen};
use cumulus_pallet_parachain_system::{RelayNumberMonotonicallyIncreases, RelaychainDataProvider};
use cumulus_primitives_core::{AggregateMessageOrigin, ParaId};
#[cfg(not(feature = "runtime-benchmarks"))]
use frame_support::traits::NeverEnsureOrigin;
use frame_support::{
	construct_runtime, derive_impl,
	dispatch::DispatchClass,
	genesis_builder_helper::{build_state, get_preset},
	parameter_types,
	traits::{
		fungible,
		tokens::imbalance::{ResolveAssetTo, ResolveTo},
		AsEnsureOriginWithArg, ConstBool, ConstU128, ConstU32, ConstU64, ConstU8, EitherOf,
		EitherOfDiverse, Equals, Everything, InstanceFilter, TransformOrigin,
	},
	weights::{ConstantMultiplier, Weight},
	PalletId,
};
use frame_system::{
	limits::{BlockLength, BlockWeights},
	EnsureRoot,
};
use pallet_xcm::{EnsureXcm, IsVoiceOfBody};
use parachains_common::{
	message_queue::{NarrowOriginToSibling, ParaIdToSibling},
	AccountId, Balance, BlockNumber, Hash, Header, Nonce, Signature, HOURS,
};

use polkadot_runtime_common::{BlockHashCount, SlowAdjustingFeeUpdate};
use polkadot_runtime_constants::{
	fellowship::IsFellowshipVoice, xcm::body::TECHNICAL_MAINTENANCE_INDEX,
};
use sp_api::impl_runtime_apis;
pub use sp_consensus_aura::sr25519::AuthorityId as AuraId;
use sp_core::{crypto::KeyTypeId, OpaqueMetadata};
#[cfg(any(feature = "std", test))]
pub use sp_runtime::BuildStorage;
use sp_runtime::{
	generic, impl_opaque_keys,
	traits::{BlakeTwo256, Block as BlockT, MultiVersion, PipelineAtVers},
	transaction_validity::{TransactionSource, TransactionValidity},
	ApplyExtrinsicResult, Debug,
};
pub use sp_runtime::{MultiAddress, Perbill, Permill};
use sp_version::RuntimeVersion;
use system_parachains_constants::{
	async_backing::{
		AVERAGE_ON_INITIALIZE_RATIO, MAXIMUM_BLOCK_WEIGHT, MINUTES, NORMAL_DISPATCH_RATIO,
	},
	polkadot::{
		account::ACCUMULATE_FORWARD_PALLET_ID,
		consensus::{
			elastic_scaling::{
				BLOCK_PROCESSING_VELOCITY, RELAY_PARENT_OFFSET, UNINCLUDED_SEGMENT_CAPACITY,
			},
			MAX_AURA_AUTHORITIES, RELAY_CHAIN_SLOT_DURATION_MILLIS,
		},
		currency::*,
		fee::WeightToFee as DotWeightToFee,
		locations::DapStagingLocation,
		staking::{EXPECTED_ERA_DURATION_MILLIS, LEFT_AUTHORS_BUFFER, MAX_VALIDATOR_SET},
	},
};
use weights::{BlockExecutionWeight, ExtrinsicBaseWeight, RocksDbWeight};
use xcm::{
	latest::prelude::{AssetId, BodyId, Location},
	Version as XcmVersion, VersionedAsset, VersionedAssetId, VersionedAssets, VersionedLocation,
	VersionedXcm,
};
use xcm_config::{
	AssetHubLocation, FellowshipLocation, PriceForSiblingParachainDelivery, RelayChainLocation,
	StakingPot, XcmConfig, XcmOriginToTransactDispatchOrigin,
};
use xcm_runtime_apis::{
	dry_run::{CallDryRunEffects, Error as XcmDryRunApiError, XcmDryRunEffects},
	fees::Error as XcmPaymentApiError,
};

/// The address format for describing accounts.
pub type Address = MultiAddress<AccountId, ()>;

/// Block type as expected by this runtime.
pub type Block = generic::Block<Header, UncheckedExtrinsic>;

/// A Block signed with an [`sp_runtime::Justification`].
pub type SignedBlock = generic::SignedBlock<Block>;

/// BlockId type as expected by this runtime.
pub type BlockId = generic::BlockId<Block>;

/// The TransactionExtension pipeline version 0. **Frozen.**
pub type TxExtensionV0 = cumulus_pallet_weight_reclaim::StorageWeightReclaim<
	Runtime,
	(
		frame_system::AuthorizeCall<Runtime>,
		frame_system::CheckNonZeroSender<Runtime>,
		frame_system::CheckSpecVersion<Runtime>,
		frame_system::CheckTxVersion<Runtime>,
		frame_system::CheckGenesis<Runtime>,
		frame_system::CheckEra<Runtime>,
		frame_system::CheckNonce<Runtime>,
		frame_system::CheckWeight<Runtime>,
		pallet_asset_tx_payment::ChargeAssetTxPayment<Runtime>,
		frame_metadata_hash_extension::CheckMetadataHash<Runtime>,
	),
>;

/// The TransactionExtension pipeline version 1, carrying the Individuality origin modifiers.
/// **Frozen** — it shipped in 2.5.0, so signers already build against it.
pub type TxExtensionV1 = cumulus_pallet_weight_reclaim::StorageWeightReclaim<
	Runtime,
	(
		// Origin modifiers.
		(
			(),
			pallet_verify_signature::VerifySignature<Runtime>,
			indiv_pallet_people::extension::AsPerson<Runtime>,
			indiv_pallet_people_lite::extension::PeopleLiteAuth<Runtime>,
			indiv_pallet_members::extension::AsMember<Runtime>,
			indiv_pallet_coinage::extension::AsCoinage<Runtime>,
			indiv_pallet_resources::extension::AsResources<Runtime>,
			frame_system::AuthorizeCall<Runtime>,
		),
		// General checks and operations.
		indiv_pallet_origin_restriction::RestrictOrigin<Runtime>,
		frame_system::CheckNonZeroSender<Runtime>,
		frame_system::CheckSpecVersion<Runtime>,
		frame_system::CheckTxVersion<Runtime>,
		frame_system::CheckGenesis<Runtime>,
		frame_system::CheckEra<Runtime>,
		frame_system::CheckNonce<Runtime>,
		frame_system::CheckWeight<Runtime>,
		pallet_asset_tx_payment::ChargeAssetTxPayment<Runtime>,
		frame_metadata_hash_extension::CheckMetadataHash<Runtime>,
	),
>;

/// The TransactionExtension pipeline version 2. Latest.
///
/// Version 1 plus the Score and Honour origin modifiers. New pipelines are added as a new version
/// rather than by amending a released one, which would invalidate live signers.
pub type TxExtensionV2 = cumulus_pallet_weight_reclaim::StorageWeightReclaim<
	Runtime,
	(
		// Origin modifiers.
		(
			pallet_verify_signature::VerifySignature<Runtime>,
			indiv_pallet_people::extension::AsPerson<Runtime>,
			indiv_pallet_score::ScoreAsParticipant<Runtime>,
			indiv_pallet_people_lite::extension::PeopleLiteAuth<Runtime>,
			indiv_pallet_members::extension::AsMember<Runtime>,
			indiv_pallet_coinage::extension::AsCoinage<Runtime>,
			indiv_pallet_resources::extension::AsResources<Runtime>,
			indiv_pallet_honour::extension::VoterAuth<Runtime>,
			frame_system::AuthorizeCall<Runtime>,
		),
		// General checks and operations.
		indiv_pallet_origin_restriction::RestrictOrigin<Runtime>,
		frame_system::CheckNonZeroSender<Runtime>,
		frame_system::CheckSpecVersion<Runtime>,
		frame_system::CheckTxVersion<Runtime>,
		frame_system::CheckGenesis<Runtime>,
		frame_system::CheckEra<Runtime>,
		frame_system::CheckNonce<Runtime>,
		frame_system::CheckWeight<Runtime>,
		pallet_asset_tx_payment::ChargeAssetTxPayment<Runtime>,
		frame_metadata_hash_extension::CheckMetadataHash<Runtime>,
	),
>;

/// The transaction extension pipelines with versions other than 0.
pub type TxExtensionOtherVersions =
	MultiVersion<PipelineAtVers<1, TxExtensionV1>, PipelineAtVers<2, TxExtensionV2>>;

/// Unchecked extrinsic type as expected by this runtime.
pub type UncheckedExtrinsic = generic::UncheckedExtrinsic<
	Address,
	RuntimeCall,
	Signature,
	TxExtensionV0,
	TxExtensionOtherVersions,
>;
/// The runtime migrations per release.
#[allow(deprecated, missing_docs)]
pub mod migrations {
	use super::*;

	parameter_types! {
		/// The local `py/trsry` account.
		pub LegacyTreasuryAccount: AccountId =
			sp_runtime::traits::AccountIdConversion::into_account_truncating(&parachains_common::TREASURY_PALLET_ID);
		/// The Relay Chain treasury's account here, which collected XCM delivery fees before the
		/// DAP.
		pub LegacyRelayTreasuryAccount: AccountId =
			<xcm_config::LocationToAccountId as xcm_executor::traits::ConvertLocation<_>>::convert_location(
				&Location::new(1, xcm::latest::Junction::PalletInstance(polkadot_runtime_constants::TREASURY_PALLET_ID)),
			)
			.unwrap_or(LegacyTreasuryAccount::get());
	}

	/// Drains a legacy treasury account to the DAP, via the accumulation account.
	pub type DrainLegacyTreasury<Source> = system_parachains_common::migrations::DrainAccount<
		Runtime,
		Balances,
		Source,
		AccumulateForward,
	>;

	/// Unreleased migrations. Add new ones here:
	pub type Unreleased = (
		DrainLegacyTreasury<LegacyTreasuryAccount>,
		DrainLegacyTreasury<LegacyRelayTreasuryAccount>,
		// polkadot-sdk#12876: `LastProcessedHrmpMessage` gains the HRMP sender.
		cumulus_pallet_parachain_system::migration::MigrateV3ToV4<crate::Runtime>,
		// polkadot-sdk#12489: Appends a placeholder authority-discovery key to every collator's
		// session keys.
		crate::ad_migration::AppendAuthorityDiscoveryKeys<
			crate::Runtime,
			crate::AdMigrationVersion,
			crate::ad_migration::KeysTranslator,
		>,
		// Sets the initial cap of validator collators.
		system_parachains_common::validator_collators::SetMaxCollators<
			Runtime,
			ConstU32<{ system_parachains_common::validator_collators::INITIAL_MAX_COLLATORS }>,
			crate::ValidatorCollationMigrationVersion,
		>,
	);

	/// All migrations that will run on the next runtime upgrade.
	pub type SingleBlockMigrations = Unreleased;

	/// MBM migrations to apply on runtime upgrade.
	pub type MbmMigrations =
		(indiv_pallet_resources::migration::v2::RecordConsumerAllowances<Runtime>,);
}

/// Executive: handles dispatch to the various modules.
pub type Executive = frame_executive::Executive<
	Runtime,
	Block,
	frame_system::ChainContext<Runtime>,
	Runtime,
	AllPalletsWithSystem,
>;

impl_opaque_keys! {
	#[derive(MaxEncodedLen)]
	pub struct SessionKeys {
		pub aura: Aura,
		pub authority_discovery: AuthorityDiscovery,
	}
}

mod ad_migration {
	use super::*;
	pub use parachains_common::ad_migration::*;
	use parachains_common::impl_keys_translator;

	impl_keys_translator!(SessionKeys, AuraId, AuthorityDiscoveryId);
}

#[sp_version::runtime_version]
pub const VERSION: RuntimeVersion = RuntimeVersion {
	spec_name: Cow::Borrowed("people-polkadot"),
	impl_name: Cow::Borrowed("people-polkadot"),
	authoring_version: 1,
	spec_version: 2_007_002,
	impl_version: 0,
	apis: RUNTIME_API_VERSIONS,
	transaction_version: 0,
	system_version: 1,
};

/// People Polkadot uses a 24s Aura slot duration.
pub const SLOT_DURATION: u64 = 24_000;

parameter_types! {
	pub const Version: RuntimeVersion = VERSION;
	/// The one-off migrations that turn validator collation on run below this `spec_version`.
	pub const ValidatorCollationMigrationVersion: u32 = 2_008_000;
	pub const AdMigrationVersion: codec::Compact<u32> = codec::Compact::<u32>(2_007_001);
	pub RuntimeBlockLength: BlockLength =
		BlockLength::builder()
			.max_length(5 * 1024 * 1024)
			.modify_max_length_for_class(DispatchClass::Normal, |m| {
				*m = NORMAL_DISPATCH_RATIO * *m
			})
			.max_header_size(100 * 1024)
			.build();
	pub RuntimeBlockWeights: BlockWeights = BlockWeights::builder()
		.base_block(BlockExecutionWeight::get())
		.for_class(DispatchClass::all(), |weights| {
			weights.base_extrinsic = ExtrinsicBaseWeight::get();
		})
		.for_class(DispatchClass::Normal, |weights| {
			weights.max_total = Some(NORMAL_DISPATCH_RATIO * MAXIMUM_BLOCK_WEIGHT);
		})
		.for_class(DispatchClass::Operational, |weights| {
			weights.max_total = Some(MAXIMUM_BLOCK_WEIGHT);
			// Operational transactions have some extra reserved space, so that they
			// are included even if block reached `MAXIMUM_BLOCK_WEIGHT`.
			weights.reserved = Some(
				MAXIMUM_BLOCK_WEIGHT - NORMAL_DISPATCH_RATIO * MAXIMUM_BLOCK_WEIGHT
			);
		})
		.avg_block_initialization(AVERAGE_ON_INITIALIZE_RATIO)
		.build_or_panic();
	pub const SS58Prefix: u8 = 0;
}

#[derive_impl(frame_system::config_preludes::ParaChainDefaultConfig as frame_system::DefaultConfig)]
impl frame_system::Config for Runtime {
	type BaseCallFilter = Everything;
	type BlockWeights = RuntimeBlockWeights;
	type BlockLength = RuntimeBlockLength;
	type AccountId = AccountId;
	type Nonce = Nonce;
	type Hash = Hash;
	type Block = Block;
	type BlockHashCount = BlockHashCount;
	type DbWeight = RocksDbWeight;
	type Version = Version;
	type AccountData = pallet_balances::AccountData<Balance>;
	type SystemWeightInfo = weights::frame_system::WeightInfo<Runtime>;
	type ExtensionsWeightInfo = weights::frame_system_extensions::WeightInfo<Runtime>;
	type SS58Prefix = SS58Prefix;
	type OnSetCode = cumulus_pallet_parachain_system::ParachainSetCode<Self>;
	type MaxConsumers = ConstU32<16>;
	type SingleBlockMigrations = migrations::SingleBlockMigrations;
	type MultiBlockMigrator = MultiBlockMigrations;
}

impl pallet_timestamp::Config for Runtime {
	/// A timestamp: milliseconds since the unix epoch.
	type Moment = u64;
	type OnTimestampSet = Aura;
	type MinimumPeriod = ConstU64<0>;
	type WeightInfo = weights::pallet_timestamp::WeightInfo<Runtime>;
}

impl pallet_authorship::Config for Runtime {
	type FindAuthor = pallet_session::FindAccountFromAuthorIndex<Self, Aura>;
	type EventHandler = (CollatorSelection, ValidatorCollators);
}

parameter_types! {
	pub const ExistentialDeposit: Balance = SYSTEM_PARA_EXISTENTIAL_DEPOSIT;
}

parameter_types! {
	pub const AccumulateForwardPalletId: PalletId = ACCUMULATE_FORWARD_PALLET_ID;
	pub const ForwardPeriod: BlockNumber = polkadot_runtime_constants::time::HOURS;
	pub const MinForwardAmount: Balance = UNITS;
}

impl pallet_accumulate_and_forward::Config for Runtime {
	type Currency = Balances;
	type PalletId = AccumulateForwardPalletId;
	type Forwarder = xcm_builder::TeleportForwarderForAccountId32<
		xcm_config::XcmConfig,
		AssetHubLocation,
		xcm_config::RelayLocation,
		DapStagingLocation,
	>;
	type TransferPeriod = ForwardPeriod;
	type MinTransferAmount = MinForwardAmount;
	type BlockNumberProvider = cumulus_pallet_parachain_system::RelaychainDataProvider<Runtime>;
	type WeightInfo = weights::pallet_accumulate_and_forward::WeightInfo<Runtime>;
}

impl pallet_balances::Config for Runtime {
	type Balance = Balance;
	type DustRemoval = AccumulateForward;
	type RuntimeEvent = RuntimeEvent;
	type ExistentialDeposit = ExistentialDeposit;
	type AccountStore = System;
	type WeightInfo = weights::pallet_balances::WeightInfo<Runtime>;
	type MaxLocks = ConstU32<50>;
	type MaxReserves = ConstU32<50>;
	type ReserveIdentifier = [u8; 8];
	type RuntimeFreezeReason = RuntimeFreezeReason;
	type RuntimeHoldReason = RuntimeHoldReason;
	type DoneSlashHandler = ();
}

parameter_types! {
	/// Relay Chain `TransactionByteFee` / 10.
	pub const TransactionByteFee: Balance = system_parachains_constants::polkadot::fee::TRANSACTION_BYTE_FEE;
	/// Share of tx and XCM execution fees for the DAP; tips go to the collators.
	pub const AccumulateForwardFeePercent: sp_runtime::Percent = sp_runtime::Percent::from_percent(100);
}

/// Sends fees to the DAP, via the accumulation account, and tips to the collators.
pub type DealWithFeesAccumulate = pallet_accumulate_and_forward::DealWithFeesSplit<
	Runtime,
	AccumulateForwardFeePercent,
	ResolveTo<StakingPot, Balances>,
>;

impl pallet_transaction_payment::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type OnChargeTransaction =
		pallet_transaction_payment::FungibleAdapter<Balances, DealWithFeesAccumulate>;
	type OperationalFeeMultiplier = ConstU8<5>;
	type WeightToFee = DotWeightToFee<Self>;
	type LengthToFee = ConstantMultiplier<Balance, TransactionByteFee>;
	type FeeMultiplierUpdate = SlowAdjustingFeeUpdate<Self>;
	type WeightInfo = weights::pallet_transaction_payment::WeightInfo<Self>;
}

#[cfg(feature = "runtime-benchmarks")]
impl pallet_transaction_payment::BenchmarkConfig for Runtime {}

parameter_types! {
	pub const ReservedXcmpWeight: Weight = MAXIMUM_BLOCK_WEIGHT.saturating_div(4);
	pub const ReservedDmpWeight: Weight = MAXIMUM_BLOCK_WEIGHT.saturating_div(4);
	pub const RelayOrigin: AggregateMessageOrigin = AggregateMessageOrigin::Parent;
}

impl cumulus_pallet_parachain_system::Config for Runtime {
	type SchedulingSignatureVerifier = ();
	type RuntimeEvent = RuntimeEvent;
	type OnSystemEvent = (RelayRandomness, ValidatorCollators);
	type SelfParaId = parachain_info::Pallet<Runtime>;
	type OutboundXcmpMessageSource = XcmpQueue;
	type DmpQueue = frame_support::traits::EnqueueWithOrigin<MessageQueue, RelayOrigin>;
	type ReservedDmpWeight = ReservedDmpWeight;
	type XcmpMessageHandler = XcmpQueue;
	type ReservedXcmpWeight = ReservedXcmpWeight;
	type CheckAssociatedRelayNumber = RelayNumberMonotonicallyIncreases;
	type ConsensusHook = ConsensusHook;
	type WeightInfo = weights::cumulus_pallet_parachain_system::WeightInfo<Runtime>;
	type RelayParentOffset = ConstU32<RELAY_PARENT_OFFSET>;
}

type ConsensusHook = cumulus_pallet_aura_ext::FixedVelocityConsensusHook<
	Runtime,
	RELAY_CHAIN_SLOT_DURATION_MILLIS,
	BLOCK_PROCESSING_VELOCITY,
	UNINCLUDED_SEGMENT_CAPACITY,
>;

parameter_types! {
	pub MessageQueueServiceWeight: Weight = Perbill::from_percent(35) * RuntimeBlockWeights::get().max_block;
	pub MessageQueueIdleServiceWeight: Weight = Perbill::from_percent(20) * RuntimeBlockWeights::get().max_block;
}

impl pallet_message_queue::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	#[cfg(feature = "runtime-benchmarks")]
	type MessageProcessor = pallet_message_queue::mock_helpers::NoopMessageProcessor<
		cumulus_primitives_core::AggregateMessageOrigin,
	>;
	#[cfg(not(feature = "runtime-benchmarks"))]
	type MessageProcessor = xcm_builder::ProcessXcmMessage<
		AggregateMessageOrigin,
		xcm_executor::XcmExecutor<XcmConfig>,
		RuntimeCall,
	>;
	type Size = u32;
	// The XCMP queue pallet is only ever able to handle the `Sibling(ParaId)` origin:
	type QueueChangeHandler = NarrowOriginToSibling<XcmpQueue>;
	type QueuePausedQuery = NarrowOriginToSibling<XcmpQueue>;
	type HeapSize = sp_core::ConstU32<{ 64 * 1024 }>;
	type MaxStale = sp_core::ConstU32<8>;
	type ServiceWeight = MessageQueueServiceWeight;
	type IdleMaxServiceWeight = MessageQueueIdleServiceWeight;
	type WeightInfo = weights::pallet_message_queue::WeightInfo<Runtime>;
}

impl parachain_info::Config for Runtime {}

impl cumulus_pallet_aura_ext::Config for Runtime {}

parameter_types! {
	// TechnicalMaintenance pluralistic body.
	pub const TechnicalMaintenanceBodyId: BodyId = BodyId::Index(TECHNICAL_MAINTENANCE_INDEX);
}

/// Privileged origin that represents Root or Asset Hub's `TechnicalMaintenance` pluralistic body.
pub type RootOrTechnicalMaintenance = EitherOfDiverse<
	EnsureRoot<AccountId>,
	EnsureXcm<IsVoiceOfBody<AssetHubLocation, TechnicalMaintenanceBodyId>>,
>;

/// Privileged origin that represents Root or Fellows pluralistic body.
pub type RootOrFellows =
	EitherOfDiverse<EnsureRoot<AccountId>, EnsureXcm<IsFellowshipVoice<FellowshipLocation>>>;

impl cumulus_pallet_xcmp_queue::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type ChannelInfo = ParachainSystem;
	type VersionWrapper = PolkadotXcm;
	type XcmpQueue = TransformOrigin<MessageQueue, AggregateMessageOrigin, ParaId, ParaIdToSibling>;
	type MaxActiveOutboundChannels = ConstU32<128>;
	// Most on-chain HRMP channels are configured to use 102400 bytes of max message size, so we
	// need to set the page size larger than that until we reduce the channel size on-chain.
	type MaxPageSize = ConstU32<{ 103 * 1024 }>;
	type MaxInboundSuspended = sp_core::ConstU32<1_000>;
	type ControllerOrigin = RootOrFellows;
	type ControllerOriginConverter = XcmOriginToTransactDispatchOrigin;
	type PriceForSiblingDelivery = PriceForSiblingParachainDelivery;
	type WeightInfo = weights::cumulus_pallet_xcmp_queue::WeightInfo<Runtime>;
}

impl cumulus_pallet_xcmp_queue::migration::v5::V5Config for Runtime {
	// This must be the same as the `ChannelInfo` from the `Config`:
	type ChannelList = ParachainSystem;
}

pub const PERIOD: u32 = 6 * HOURS;
pub const OFFSET: u32 = 0;

parameter_types! {
	/// One `NextKeys` entry plus one `KeyOwner` entry per session key.
	pub SessionKeyDeposit: Balance = system_para_deposit(1, SessionKeys::max_encoded_len() as u32)
		.saturating_add(system_para_deposit(
			<SessionKeys as sp_runtime::traits::OpaqueKeys>::key_ids().len() as u32,
			<Runtime as pallet_session::Config>::ValidatorId::max_encoded_len() as u32,
		));
}

impl pallet_session::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type ValidatorId = <Self as frame_system::Config>::AccountId;
	// we don't have stash and controller, thus we don't need the convert as well.
	type ValidatorIdOf = pallet_collator_selection::IdentityCollator;
	type ShouldEndSession = ValidatorCollators;
	type NextSessionRotation = pallet_session::PeriodicSessions<ConstU32<PERIOD>, ConstU32<OFFSET>>;
	type SessionManager =
		system_parachains_common::validator_collators::InterleavedSessionManager<Runtime>;
	// Essentially just Aura, but let's be pedantic.
	type SessionHandler = <SessionKeys as sp_runtime::traits::OpaqueKeys>::KeyTypeIdProviders;
	type Keys = SessionKeys;
	type DisablingStrategy = ();
	type WeightInfo = weights::pallet_session::WeightInfo<Runtime>;
	type Currency = Balances;
	type KeyDeposit = SessionKeyDeposit;
}

impl pallet_aura::Config for Runtime {
	type AuthorityId = AuraId;
	type DisabledValidators = ();
	type MaxAuthorities = ConstU32<MAX_AURA_AUTHORITIES>;
	type AllowMultipleBlocksPerSlot = ConstBool<true>;
	type SlotDuration = ConstU64<SLOT_DURATION>;
}

impl pallet_authority_discovery::Config for Runtime {
	type MaxAuthorities = ConstU32<MAX_AURA_AUTHORITIES>;
}

parameter_types! {
	pub const PotId: PalletId = PalletId(*b"PotStake");
	pub const SessionLength: BlockNumber = 6 * HOURS;
	// StakingAdmin pluralistic body.
	pub const StakingAdminBodyId: BodyId = BodyId::Defense;
}

/// We allow Root and the `StakingAdmin` to execute privileged collator selection operations.
pub type CollatorSelectionUpdateOrigin = EitherOfDiverse<
	EnsureRoot<AccountId>,
	EitherOf<
		EnsureXcm<IsVoiceOfBody<RelayChainLocation, StakingAdminBodyId>>,
		EnsureXcm<IsVoiceOfBody<AssetHubLocation, StakingAdminBodyId>>,
	>,
>;

parameter_types! {
	pub const BlocksPerAuraSlot: u32 =
		(SLOT_DURATION / RELAY_CHAIN_SLOT_DURATION_MILLIS as u64) as u32 * BLOCK_PROCESSING_VELOCITY;
}

impl pallet_collator_selection::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type UpdateOrigin = CollatorSelectionUpdateOrigin;
	type PotId = PotId;
	type MaxCandidates = ConstU32<100>;
	type MinEligibleCollators = ConstU32<4>;
	type MaxInvulnerables = ConstU32<20>;
	// should be a multiple of session or things will get inconsistent
	type KickThreshold = system_parachains_common::validator_collators::KickThreshold<
		Runtime,
		BlocksPerAuraSlot,
		ConstU32<PERIOD>,
	>;
	type ValidatorId = <Self as frame_system::Config>::AccountId;
	type ValidatorIdOf = pallet_collator_selection::IdentityCollator;
	type ValidatorRegistration = Session;
	type WeightInfo = weights::pallet_collator_selection::WeightInfo<Runtime>;
}

parameter_types! {
	pub MaxEntriesPerReport: u32 = MAX_VALIDATOR_SET
		+ <<Runtime as pallet_collator_selection::Config>::MaxInvulnerables as frame_support::traits::Get<u32>>::get()
		+ <<Runtime as pallet_collator_selection::Config>::MaxCandidates as frame_support::traits::Get<u32>>::get()
		+ LEFT_AUTHORS_BUFFER;
	// No validators collate while no cap is stored.
	pub const DefaultMaxCollators: pallet_validator_collators::CollatorDraw =
		pallet_validator_collators::CollatorDraw::None;
}

impl pallet_validator_collators::Config for Runtime {
	type SetOrigin = EnsureXcm<Equals<AssetHubLocation>>;
	type UpdateOrigin = CollatorSelectionUpdateOrigin;
	type ValidatorRegistration = Session;
	type MaxValidators = ConstU32<MAX_VALIDATOR_SET>;
	type MaxEntriesPerReport = MaxEntriesPerReport;
	type PeriodicSession = pallet_session::PeriodicSessions<ConstU32<PERIOD>, ConstU32<OFFSET>>;
	type BlockReporter = ReportBlocksToAssetHub;
	type DefaultMaxCollators = DefaultMaxCollators;
	type DefaultReportPeriod = ConstU32<{ 10 * MINUTES * BLOCK_PROCESSING_VELOCITY }>;
	type UnixTime = Timestamp;
	type DefaultExpectedEraDuration = ConstU64<EXPECTED_ERA_DURATION_MILLIS>;
	type DefaultReportMargin = ConstU64<300_000>;
	type MaxReportMargin = ConstU64<1_800_000>;
	type WeightInfo = weights::pallet_validator_collators::WeightInfo<Runtime>;
}

/// Block reporter of `pallet_validator_collators`, sending to Asset Hub Polkadot.
pub type ReportBlocksToAssetHub =
	system_parachains_common::validator_collators::ReportBlocksToAssetHub<
		Runtime,
		xcm_config::XcmRouter,
		polkadot_runtime_constants::system_parachain::AssetHubParaId,
		<Runtime as pallet_message_queue::Config>::HeapSize,
	>;

parameter_types! {
	// One storage item; key size is 32; value is size 4+4+16+32 bytes = 56 bytes.
	pub const DepositBase: Balance = system_para_deposit(1, 88);
	// Additional storage item size of 32 bytes.
	pub const DepositFactor: Balance = system_para_deposit(0, 32);
}

impl pallet_multisig::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type RuntimeCall = RuntimeCall;
	type Currency = Balances;
	type DepositBase = DepositBase;
	type DepositFactor = DepositFactor;
	type MaxSignatories = ConstU32<100>;
	type WeightInfo = weights::pallet_multisig::WeightInfo<Runtime>;
	type BlockNumberProvider = System;
}

/// The type used to represent the kinds of proxying allowed.
#[derive(
	Copy,
	Clone,
	Eq,
	Default,
	PartialEq,
	Ord,
	PartialOrd,
	Encode,
	Decode,
	DecodeWithMemTracking,
	Debug,
	MaxEncodedLen,
	scale_info::TypeInfo,
)]
pub enum ProxyType {
	/// Fully permissioned proxy. Can execute any call on behalf of _proxied_.
	#[default]
	Any,
	/// Can execute any call that does not transfer funds or assets.
	NonTransfer,
	/// Proxy with the ability to reject time-delay proxy announcements.
	CancelProxy,
	/// Proxy for all Identity pallet calls.
	Identity,
	/// Proxy for identity registrars.
	IdentityJudgement,
	/// Collator selection proxy. Can execute calls related to collator selection mechanism.
	Collator,
	/// Validator stash proxy. Can do what `StakingOperator` does, and add or remove
	/// `StakingOperator` proxies.
	Staking,
	/// Operator proxy for validators collating here. Can set and purge session keys, also in
	/// `Utility` batches (batch, batch_all, force_batch).
	StakingOperator,
}

macro_rules! collator_selection_calls {
	() => {
		pallet_collator_selection::Call::set_invulnerables { .. } |
			pallet_collator_selection::Call::set_desired_candidates { .. } |
			pallet_collator_selection::Call::set_candidacy_bond { .. } |
			pallet_collator_selection::Call::register_as_candidate { .. } |
			pallet_collator_selection::Call::leave_intent { .. } |
			pallet_collator_selection::Call::add_invulnerable { .. } |
			pallet_collator_selection::Call::remove_invulnerable { .. } |
			pallet_collator_selection::Call::update_bond { .. } |
			pallet_collator_selection::Call::take_candidate_slot { .. }
	};
}

macro_rules! cumulus_pallet_parachain_system_calls {
	() => {
		cumulus_pallet_parachain_system::Call::set_validation_data { .. } |
			cumulus_pallet_parachain_system::Call::sudo_send_upward_message { .. }
	};
}

macro_rules! frame_system_calls {
	() => {
		frame_system::Call::remark { .. } |
			frame_system::Call::set_heap_pages { .. } |
			frame_system::Call::set_code { .. } |
			frame_system::Call::set_code_without_checks { .. } |
			frame_system::Call::set_storage { .. } |
			frame_system::Call::kill_storage { .. } |
			frame_system::Call::kill_prefix { .. } |
			frame_system::Call::remark_with_event { .. } |
			frame_system::Call::authorize_upgrade { .. } |
			frame_system::Call::authorize_upgrade_without_checks { .. } |
			frame_system::Call::apply_authorized_upgrade { .. }
	};
}

macro_rules! identity_calls {
	() => {
		pallet_identity::Call::add_registrar { .. } |
			pallet_identity::Call::set_identity { .. } |
			pallet_identity::Call::set_subs { .. } |
			pallet_identity::Call::clear_identity { .. } |
			pallet_identity::Call::request_judgement { .. } |
			pallet_identity::Call::cancel_request { .. } |
			pallet_identity::Call::set_fee { .. } |
			pallet_identity::Call::set_account_id { .. } |
			pallet_identity::Call::set_fields { .. } |
			pallet_identity::Call::provide_judgement { .. } |
			pallet_identity::Call::kill_identity { .. } |
			pallet_identity::Call::add_sub { .. } |
			pallet_identity::Call::rename_sub { .. } |
			pallet_identity::Call::remove_sub { .. } |
			pallet_identity::Call::quit_sub { .. } |
			pallet_identity::Call::add_username_authority { .. } |
			pallet_identity::Call::remove_username_authority { .. } |
			pallet_identity::Call::set_username_for { .. } |
			pallet_identity::Call::accept_username { .. } |
			pallet_identity::Call::remove_expired_approval { .. } |
			pallet_identity::Call::set_primary_username { .. } |
			pallet_identity::Call::unbind_username { .. } |
			pallet_identity::Call::remove_username { .. } |
			pallet_identity::Call::kill_username { .. }
	};
}

macro_rules! multisig_calls {
	() => {
		pallet_multisig::Call::as_multi_threshold_1 { .. } |
			pallet_multisig::Call::as_multi { .. } |
			pallet_multisig::Call::approve_as_multi { .. } |
			pallet_multisig::Call::cancel_as_multi { .. } |
			pallet_multisig::Call::poke_deposit { .. }
	};
}

macro_rules! proxy_calls {
	() => {
		pallet_proxy::Call::proxy { .. } |
			pallet_proxy::Call::add_proxy { .. } |
			pallet_proxy::Call::remove_proxy { .. } |
			pallet_proxy::Call::remove_proxies { .. } |
			pallet_proxy::Call::create_pure { .. } |
			pallet_proxy::Call::kill_pure { .. } |
			pallet_proxy::Call::announce { .. } |
			pallet_proxy::Call::remove_announcement { .. } |
			pallet_proxy::Call::reject_announcement { .. } |
			pallet_proxy::Call::proxy_announced { .. } |
			pallet_proxy::Call::poke_deposit { .. }
	};
}

macro_rules! session_calls {
	() => {
		pallet_session::Call::set_keys { .. } | pallet_session::Call::purge_keys { .. }
	};
}

macro_rules! timestamp_calls {
	() => {
		pallet_timestamp::Call::set { .. }
	};
}

macro_rules! utility_calls {
	() => {
		pallet_utility::Call::batch { .. } |
			pallet_utility::Call::as_derivative { .. } |
			pallet_utility::Call::batch_all { .. } |
			pallet_utility::Call::dispatch_as { .. } |
			pallet_utility::Call::force_batch { .. } |
			pallet_utility::Call::with_weight { .. } |
			pallet_utility::Call::if_else { .. } |
			pallet_utility::Call::dispatch_as_fallible { .. }
	};
}

impl InstanceFilter<RuntimeCall> for ProxyType {
	fn filter(&self, c: &RuntimeCall) -> bool {
		match self {
			ProxyType::Any => true,
			ProxyType::NonTransfer => matches!(
				c,
				RuntimeCall::System(frame_system_calls!()) |
					RuntimeCall::ParachainSystem(cumulus_pallet_parachain_system_calls!()) |
					RuntimeCall::Timestamp(timestamp_calls!()) |
					RuntimeCall::CollatorSelection(collator_selection_calls!()) |
					RuntimeCall::Session(session_calls!()) |
					RuntimeCall::Utility(utility_calls!()) |
					RuntimeCall::Multisig(multisig_calls!()) |
					RuntimeCall::Proxy(proxy_calls!()) |
					// We don't allow:
					// `request_judgement` puts up a deposit to transfer to a registrar,
					// `set_subs` and `add_sub` will take and repatriate deposits from the proxied
					// account, should not be allowed.
					RuntimeCall::Identity(pallet_identity::Call::add_registrar { .. }) |
					RuntimeCall::Identity(pallet_identity::Call::set_identity { .. }) |
					RuntimeCall::Identity(pallet_identity::Call::clear_identity { .. }) |
					RuntimeCall::Identity(pallet_identity::Call::cancel_request { .. }) |
					RuntimeCall::Identity(pallet_identity::Call::set_fee { .. }) |
					RuntimeCall::Identity(pallet_identity::Call::set_account_id { .. }) |
					RuntimeCall::Identity(pallet_identity::Call::set_fields { .. }) |
					RuntimeCall::Identity(pallet_identity::Call::provide_judgement { .. }) |
					RuntimeCall::Identity(pallet_identity::Call::kill_identity { .. }) |
					RuntimeCall::Identity(pallet_identity::Call::rename_sub { .. }) |
					RuntimeCall::Identity(pallet_identity::Call::remove_sub { .. }) |
					RuntimeCall::Identity(pallet_identity::Call::quit_sub { .. }) |
					RuntimeCall::Identity(pallet_identity::Call::add_username_authority { .. }) |
					RuntimeCall::Identity(
						pallet_identity::Call::remove_username_authority { .. }
					) | RuntimeCall::Identity(pallet_identity::Call::set_username_for { .. }) |
					RuntimeCall::Identity(pallet_identity::Call::accept_username { .. }) |
					RuntimeCall::Identity(pallet_identity::Call::remove_expired_approval { .. }) |
					RuntimeCall::Identity(pallet_identity::Call::set_primary_username { .. })
			),
			ProxyType::CancelProxy => matches!(
				c,
				RuntimeCall::Proxy(pallet_proxy::Call::reject_announcement { .. }) |
					RuntimeCall::Utility(utility_calls!()) |
					RuntimeCall::Multisig(multisig_calls!())
			),
			ProxyType::Identity => {
				matches!(
					c,
					RuntimeCall::Identity(identity_calls!()) |
						RuntimeCall::Utility(utility_calls!()) |
						RuntimeCall::Multisig(multisig_calls!())
				)
			},
			ProxyType::IdentityJudgement => matches!(
				c,
				RuntimeCall::Identity(pallet_identity::Call::provide_judgement { .. }) |
					RuntimeCall::Utility(utility_calls!()) |
					RuntimeCall::Multisig(multisig_calls!())
			),
			ProxyType::Collator => matches!(
				c,
				RuntimeCall::CollatorSelection(collator_selection_calls!()) |
					RuntimeCall::Utility(utility_calls!()) |
					RuntimeCall::Multisig(multisig_calls!())
			),
			ProxyType::Staking =>
				ProxyType::StakingOperator.filter(c) ||
					matches!(
						c,
						RuntimeCall::Proxy(pallet_proxy::Call::add_proxy {
							proxy_type: ProxyType::StakingOperator,
							..
						}) | RuntimeCall::Proxy(pallet_proxy::Call::remove_proxy {
							proxy_type: ProxyType::StakingOperator,
							..
						})
					),
			ProxyType::StakingOperator => matches!(
				c,
				RuntimeCall::Session(pallet_session::Call::set_keys { .. }) |
					RuntimeCall::Session(pallet_session::Call::purge_keys { .. }) |
					RuntimeCall::Utility(pallet_utility::Call::batch { .. }) |
					RuntimeCall::Utility(pallet_utility::Call::batch_all { .. }) |
					RuntimeCall::Utility(pallet_utility::Call::force_batch { .. })
			),
		}
	}

	fn is_superset(&self, o: &Self) -> bool {
		match (self, o) {
			(x, y) if x == y => true,
			(ProxyType::Any, _) => true,
			(_, ProxyType::Any) => false,
			(ProxyType::Identity, ProxyType::IdentityJudgement) => true,
			(ProxyType::NonTransfer, ProxyType::IdentityJudgement) => true,
			(ProxyType::NonTransfer, ProxyType::Collator) => true,
			(ProxyType::NonTransfer, ProxyType::Staking | ProxyType::StakingOperator) => true,
			(ProxyType::Staking, ProxyType::StakingOperator) => true,
			_ => false,
		}
	}
}

parameter_types! {
	// One storage item; key size 32, value size 8.
	pub const ProxyDepositBase: Balance = system_para_deposit(1, 40);
	// Additional storage item size of 33 bytes.
	pub const ProxyDepositFactor: Balance = system_para_deposit(0, 33);
	pub const MaxProxies: u16 = 32;
	// One storage item; key size 32, value size 16.
	pub const AnnouncementDepositBase: Balance = system_para_deposit(1, 48);
	pub const AnnouncementDepositFactor: Balance = system_para_deposit(0, 66);
	pub const MaxPending: u16 = 32;
}

impl pallet_proxy::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type RuntimeCall = RuntimeCall;
	type Currency = Balances;
	type ProxyType = ProxyType;
	type ProxyDepositBase = ProxyDepositBase;
	type ProxyDepositFactor = ProxyDepositFactor;
	type MaxProxies = MaxProxies;
	type WeightInfo = weights::pallet_proxy::WeightInfo<Runtime>;
	type MaxPending = MaxPending;
	type CallHasher = BlakeTwo256;
	type AnnouncementDepositBase = AnnouncementDepositBase;
	type AnnouncementDepositFactor = AnnouncementDepositFactor;
	type BlockNumberProvider = RelaychainDataProvider<Runtime>;
}

impl pallet_utility::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type RuntimeCall = RuntimeCall;
	type PalletsOrigin = OriginCaller;
	type WeightInfo = weights::pallet_utility::WeightInfo<Runtime>;
}

parameter_types! {
	pub MbmServiceWeight: Weight = Perbill::from_percent(80) * RuntimeBlockWeights::get().max_block;
}

impl pallet_migrations::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	#[cfg(not(feature = "runtime-benchmarks"))]
	type Migrations = migrations::MbmMigrations;
	// Benchmarks need mocked migrations to guarantee that they succeed.
	#[cfg(feature = "runtime-benchmarks")]
	type Migrations = pallet_migrations::mock_helpers::MockedMigrations;
	type CursorMaxLen = ConstU32<65_536>;
	type IdentifierMaxLen = ConstU32<256>;
	type MigrationStatusHandler = ();
	type FailedMigrationHandler = frame_support::migrations::FreezeChainOnFailedMigration;
	type MaxServiceWeight = MbmServiceWeight;
	type WeightInfo = weights::pallet_migrations::WeightInfo<Runtime>;
}

impl cumulus_pallet_weight_reclaim::Config for Runtime {
	type WeightInfo = weights::cumulus_pallet_weight_reclaim::WeightInfo<Runtime>;
}

#[cfg(feature = "runtime-benchmarks")]
pub struct VerifySignatureBenchmarkHelper;
#[cfg(feature = "runtime-benchmarks")]
impl pallet_verify_signature::BenchmarkHelper<Signature, AccountId>
	for VerifySignatureBenchmarkHelper
{
	fn create_signature(_entropy: &[u8], msg: &[u8]) -> (Signature, AccountId) {
		use sp_io::crypto::{sr25519_generate, sr25519_sign};
		use sp_runtime::{traits::IdentifyAccount, MultiSigner};
		let public = sr25519_generate(0.into(), None);
		let who_account: AccountId = MultiSigner::Sr25519(public).into_account();
		let signature = Signature::Sr25519(sr25519_sign(0.into(), &public, msg).unwrap());
		(signature, who_account)
	}
}

impl pallet_verify_signature::Config for Runtime {
	type Signature = Signature;
	type AccountIdentifier = sp_runtime::MultiSigner;
	type WeightInfo = ();
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = VerifySignatureBenchmarkHelper;
}

pub type PoolAssetsInstance = pallet_assets::Instance1;
impl pallet_assets::Config<PoolAssetsInstance> for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Balance = Balance;
	type RemoveItemsLimit = ConstU32<1000>;
	type AssetId = u32;
	type AssetIdParameter = u32;
	type ReserveData = ();
	type Currency = Balances;
	#[cfg(feature = "runtime-benchmarks")]
	type CreateOrigin =
		AsEnsureOriginWithArg<frame_system::EnsureSignedBy<AssetConversionOrigin, AccountId>>;
	#[cfg(not(feature = "runtime-benchmarks"))]
	type CreateOrigin = AsEnsureOriginWithArg<NeverEnsureOrigin<AccountId>>;
	type ForceOrigin = EnsureRoot<AccountId>;
	type AssetDeposit = ConstU128<0>;
	type AssetAccountDeposit = assets::AssetAccountDeposit;
	type MetadataDepositBase = ConstU128<0>;
	type MetadataDepositPerByte = ConstU128<0>;
	type ApprovalDeposit = ExistentialDeposit;
	type StringLimit = assets::AssetsStringLimit;
	type Freezer = ();
	type Holder = ();
	type Extra = ();
	type CallbackHandle = ();
	type AssetIdAllocator = ();
	type WeightInfo = weights::pallet_assets_pool::WeightInfo<Runtime>;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = ();
}

pub type NativeAndAssets = fungible::UnionOf<
	Balances,
	individuality::AssetsWithHolder,
	TargetFromLeft<xcm_config::RelayLocation, Location>,
	Location,
	AccountId,
>;

parameter_types! {
	pub const AssetConversionPalletId: PalletId = PalletId(*b"py/ascon");
	pub const LiquidityWithdrawalFee: Permill = Permill::from_percent(0);
	pub StakingPotAccount: AccountId =
		<pallet_collator_selection::StakingPotAccountId<Runtime> as frame_support::traits::TypedGet>::get();
	pub LpFee: Permill = Permill::from_rational(3u32, 1_000u32);
	/// Upper bound for per-pool swap fees set by `AdminOrigin` (polkadot-sdk#12369).
	pub MaxSwapFee: Permill = Permill::from_percent(2);
	pub const PoolSetupFee: Balance = system_para_deposit(1, 4) + assets::AssetDeposit::get();
}

#[cfg(feature = "runtime-benchmarks")]
parameter_types! {
	pub AssetsPalletIndex: u32 = <Assets as frame_support::traits::PalletInfoAccess>::index() as u32;
}

#[cfg(feature = "runtime-benchmarks")]
frame_support::ord_parameter_types! {
	pub const AssetConversionOrigin: AccountId =
		sp_runtime::traits::AccountIdConversion::<AccountId>::into_account_truncating(
			&AssetConversionPalletId::get(),
		);
}

pub type PoolIdToAccountId =
	pallet_asset_conversion::AccountIdConverter<AssetConversionPalletId, (Location, Location)>;

impl pallet_asset_conversion::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Balance = Balance;
	type HigherPrecisionBalance = sp_core::U256;
	type AssetKind = Location;
	type Assets = NativeAndAssets;
	type PoolId = (Self::AssetKind, Self::AssetKind);
	type PoolLocator = pallet_asset_conversion::WithFirstAsset<
		xcm_config::RelayLocation,
		AccountId,
		Self::AssetKind,
		PoolIdToAccountId,
	>;
	type PoolAssetId = u32;
	type PoolAssets = PoolAssets;
	type PoolSetupFee = PoolSetupFee;
	type PoolSetupFeeAsset = xcm_config::RelayLocation;
	type PoolSetupFeeTarget = ResolveAssetTo<StakingPotAccount, Self::Assets>;
	type LiquidityWithdrawalFee = LiquidityWithdrawalFee;
	type LPFee = LpFee;
	type AdminOrigin = EnsureRoot<AccountId>;
	type MaxSwapFee = MaxSwapFee;
	type PalletId = AssetConversionPalletId;
	type MaxSwapPathLength = ConstU32<3>;
	type MintMinLiquidity = ConstU128<100>;
	type WeightInfo = weights::pallet_asset_conversion::WeightInfo<Runtime>;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = assets_common::benchmarks::AssetPairFactory<
		xcm_config::RelayLocation,
		parachain_info::Pallet<Runtime>,
		AssetsPalletIndex,
		Self::AssetKind,
	>;
}

// Create the runtime by composing the FRAME pallets that were previously configured.
construct_runtime!(
	pub enum Runtime
	{
		// System support stuff.
		System: frame_system = 0,
		ParachainSystem: cumulus_pallet_parachain_system = 1,
		Timestamp: pallet_timestamp = 2,
		ParachainInfo: parachain_info = 3,
		MultiBlockMigrations: pallet_migrations = 4,
		WeightReclaim: cumulus_pallet_weight_reclaim = 5,
		RelayRandomness: indiv_pallet_relay_randomness = 6,

		// Monetary stuff.
		Balances: pallet_balances = 10,
		TransactionPayment: pallet_transaction_payment = 11,
		Assets: pallet_assets = 12,
		AssetRate: pallet_asset_rate = 13,
		AssetTxPayment: pallet_asset_tx_payment = 14,
		AssetsHolder: pallet_assets_holder = 15,
		OriginRestriction: indiv_pallet_origin_restriction = 16,
		AssetConversion: pallet_asset_conversion = 17,
		PoolAssets: pallet_assets::<Instance1> = 18,
		AccumulateForward: pallet_accumulate_and_forward = 19,

		// Collator support. The order of these 5 are important and shall not change.
		Authorship: pallet_authorship = 20,
		CollatorSelection: pallet_collator_selection = 21,
		Session: pallet_session = 22,
		Aura: pallet_aura = 23,
		AuraExt: cumulus_pallet_aura_ext = 24,
		ValidatorCollators: pallet_validator_collators = 25,
		AuthorityDiscovery: pallet_authority_discovery = 26,

		// XCM & related
		XcmpQueue: cumulus_pallet_xcmp_queue = 30,
		PolkadotXcm: pallet_xcm = 31,
		CumulusXcm: cumulus_pallet_xcm = 32,
		MessageQueue: pallet_message_queue = 34,

		// Handy utilities.
		Utility: pallet_utility = 40,
		Multisig: pallet_multisig = 41,
		Proxy: pallet_proxy = 42,
		VerifySignature: pallet_verify_signature = 43,

		// The main stage.
		Identity: pallet_identity = 50,

		// Individuality: personhood and everything built on it.
		// Indices follow the individuality-community reference runtime (`next-people-paseo`);
		// gaps are pallets it has or had that are not deployed here. Exception: `NetworkSuffix`
		// is 74 there but 75 here, which is already live.
		People: indiv_pallet_people = 51,
		Game: indiv_pallet_game = 55,
		Score: indiv_pallet_score = 56,
		NftCredits: indiv_pallet_nft_credits = 57,
		DummyDim: indiv_pallet_dummy_dim = 59,
		PeopleLite: indiv_pallet_people_lite = 62,
		Resources: indiv_pallet_resources = 63,
		ChunksManager: indiv_pallet_chunks_manager = 64,
		Members: indiv_pallet_members = 67,
		Coinage: indiv_pallet_coinage = 68,
		MembersNotifier: indiv_pallet_members_notifier = 69,
		Airdrop: indiv_pallet_airdrop = 70,
		Honour: indiv_pallet_honour = 71,
		PeopleAirdrops: indiv_pallet_people_airdrops = 72,
		Parameters: pallet_parameters = 73,
		NetworkSuffix: indiv_pallet_network_suffix = 75,
	}
);

#[cfg(feature = "runtime-benchmarks")]
mod benches {
	use super::{
		assets::hollar::{Hollar, HydrationLocation},
		parameter_types, vec, xcm_config, AccountId, Balances, ExistentialDeposit, ParachainSystem,
		PoolAssetsInstance, PriceForSiblingParachainDelivery, Runtime, RuntimeCall, RuntimeOrigin,
		System, XcmConfig, UNITS,
	};
	use alloc::{boxed::Box, vec::Vec};
	use codec::Encode;
	use frame_support::assert_ok;
	use polkadot_runtime_constants::system_parachain::AssetHubParaId;
	use system_parachains_constants::polkadot::locations::AssetHubLocation;

	frame_benchmarking::define_benchmarks!(
		// Substrate
		[frame_system, SystemBench::<Runtime>]
		[frame_system_extensions, SystemExtensionsBench::<Runtime>]
		[pallet_asset_tx_payment, AssetTxPayment]
		[pallet_asset_rate, AssetRate]
		[pallet_assets, Assets]
		[pallet_assets, Pool]
		[pallet_asset_conversion, AssetConversion]
		[pallet_balances, Balances]
		[pallet_accumulate_and_forward, AccumulateForward]
		[pallet_identity, Identity]
		[pallet_message_queue, MessageQueue]
		[pallet_migrations, MultiBlockMigrations]
		[pallet_multisig, Multisig]
		[pallet_proxy, Proxy]
		[pallet_session, SessionBench::<Runtime>]
		[pallet_parameters, Parameters]
		[indiv_pallet_network_suffix, NetworkSuffix]
		[pallet_transaction_payment, TransactionPayment]
		[pallet_timestamp, Timestamp]
		[pallet_utility, Utility]
		[pallet_verify_signature, VerifySignature]
		// Cumulus
		[cumulus_pallet_parachain_system, ParachainSystem]
		[cumulus_pallet_weight_reclaim, WeightReclaim]
		[cumulus_pallet_xcmp_queue, XcmpQueue]
		[pallet_collator_selection, CollatorSelection]
		[pallet_validator_collators, ValidatorCollators]
		// XCM
		[pallet_xcm, PalletXcmExtrinsicsBenchmark::<Runtime>]
		[pallet_xcm_benchmarks::fungible, XcmBalances]
		[pallet_xcm_benchmarks::generic, XcmGeneric]
		// Individuality
		[indiv_pallet_airdrop, Airdrop]
		[indiv_pallet_chunks_manager, ChunksManager]
		[indiv_pallet_coinage, Coinage]
		[indiv_pallet_dummy_dim, DummyDim]
		[indiv_pallet_game, Game]
		[indiv_pallet_honour, Honour]
		[indiv_pallet_members, Members]
		[indiv_pallet_members_notifier, MembersNotifier]
		[indiv_pallet_nft_credits, NftCredits]
		[indiv_pallet_origin_restriction, OriginRestriction]
		[indiv_pallet_people, People]
		[indiv_pallet_people_lite, PeopleLite]
		[indiv_pallet_relay_randomness, RelayRandomness]
		[indiv_pallet_resources, Resources]
		[indiv_pallet_score, Score]
		[indiv_pallet_people_airdrops, PeopleAirdrops]
	);

	impl frame_system_benchmarking::Config for Runtime {
		fn setup_set_code_requirements(code: &Vec<u8>) -> Result<(), BenchmarkError> {
			ParachainSystem::initialize_for_set_code_benchmark(code.len() as u32);
			Ok(())
		}

		fn verify_set_code() {
			System::assert_last_event(
				cumulus_pallet_parachain_system::Event::<Runtime>::ValidationFunctionStored.into(),
			);
		}

		fn batch_call(calls: Vec<RuntimeCall>) -> Option<RuntimeCall> {
			Some(RuntimeCall::Utility(pallet_utility::Call::batch { calls }))
		}
	}

	impl cumulus_pallet_session_benchmarking::Config for Runtime {
		fn generate_session_keys_and_proof(owner: Self::AccountId) -> (Self::Keys, Vec<u8>) {
			use frame_support::traits::fungible::Mutate;
			// Mint the key deposit on top of the balance the benchmark already funded.
			// TODO: Remove after https://github.com/paritytech/polkadot-sdk/issues/13336 is fixed.
			Balances::mint_into(&owner, crate::SessionKeyDeposit::get())
				.expect("mint session key deposit");
			let keys = crate::SessionKeys::generate(&owner.encode(), None);
			(keys.keys, keys.proof.encode())
		}
	}

	impl pallet_xcm::benchmarking::Config for Runtime {
		type DeliveryHelper = polkadot_runtime_common::xcm_sender::ToParachainDeliveryHelper<
			xcm_config::XcmConfig,
			ExistentialDepositAsset,
			PriceForSiblingParachainDelivery,
			AssetHubParaId,
			ParachainSystem,
		>;
		fn reachable_dest() -> Option<Location> {
			Some(AssetHubLocation::get())
		}

		fn teleportable_asset_and_dest() -> Option<(Asset, Location)> {
			// Relay/native token can be teleported between People and Asset Hub.
			Some((
				Asset { fun: Fungible(ExistentialDeposit::get()), id: AssetId(Parent.into()) },
				AssetHubLocation::get(),
			))
		}

		fn reserve_transferable_asset_and_dest() -> Option<(Asset, Location)> {
			None
		}

		fn set_up_complex_asset_transfer() -> Option<(Assets, u32, Location, Box<dyn FnOnce()>)> {
			// Only supports native token teleports to system parachain
			let native_location = Parent.into();
			let dest = AssetHubLocation::get();

			pallet_xcm::benchmarking::helpers::native_teleport_as_asset_transfer::<Runtime>(
				native_location,
				dest,
			)
		}

		fn get_asset() -> Asset {
			Asset { id: AssetId(Location::parent()), fun: Fungible(ExistentialDeposit::get()) }
		}

		/// `n` distinct `Assets`: `Location`-keyed, so the priciest kind to deposit.
		fn get_assets(n: u32) -> Assets {
			// Unfunded: `force_create` touches neither the owner's balance nor its references.
			let owner: AccountId = frame_benchmarking::whitelisted_caller();
			(0..n)
				.map(|index| {
					// Sibling-para location, so this resolves to `FungiblesTransactor`.
					let asset_location =
						Location::new(1, [Parachain(2000), GeneralIndex(index.into())]);
					// `sufficient`, so depositing needs no native provider reference.
					// `super::Assets`, because the glob-imported XCM `Assets` shadows the pallet.
					assert_ok!(super::Assets::force_create(
						RuntimeOrigin::root(),
						asset_location.clone(),
						owner.clone().into(),
						true,
						1u128,
					));
					Asset { id: AssetId(asset_location), fun: Fungible(1_000_000u128) }
				})
				.collect::<Vec<_>>()
				.into()
		}

		/// `Utility::batch`, so weighing a `Transact` recurses over every nested call.
		fn batch_call(calls: Vec<RuntimeCall>) -> Option<RuntimeCall> {
			Some(RuntimeCall::Utility(pallet_utility::Call::<Runtime>::batch { calls }))
		}

		/// `Multisig::as_multi_threshold_1`, a single-call dispatcher to nest calls with.
		fn wrap_call(call: RuntimeCall) -> Option<RuntimeCall> {
			Some(RuntimeCall::Multisig(pallet_multisig::Call::<Runtime>::as_multi_threshold_1 {
				other_signatories: Vec::new(),
				call: alloc::boxed::Box::new(call),
			}))
		}
	}

	use xcm::latest::prelude::*;
	use xcm_config::RelayLocation;

	parameter_types! {
		pub ExistentialDepositAsset: Option<Asset> = Some((
			RelayLocation::get(),
			ExistentialDeposit::get()
		).into());
	}

	impl pallet_xcm_benchmarks::Config for Runtime {
		type XcmConfig = XcmConfig;
		type AccountIdConverter = xcm_config::LocationToAccountId;
		type DeliveryHelper = polkadot_runtime_common::xcm_sender::ToParachainDeliveryHelper<
			XcmConfig,
			ExistentialDepositAsset,
			PriceForSiblingParachainDelivery,
			AssetHubParaId,
			ParachainSystem,
		>;
		fn valid_destination() -> Result<Location, BenchmarkError> {
			Ok(AssetHubLocation::get())
		}
		fn worst_case_holding(_depositable_count: u32) -> xcm_executor::AssetsInHolding {
			use pallet_xcm_benchmarks::MockCredit;
			// just concrete assets according to relay chain.
			let mut holding = xcm_executor::AssetsInHolding::new();
			holding.fungible.insert(
				AssetId(RelayLocation::get()),
				alloc::boxed::Box::new(MockCredit(1_000_000 * UNITS)),
			);
			holding
		}
	}

	parameter_types! {
		pub TrustedTeleporter: Option<(Location, Asset)> = Some((
			AssetHubLocation::get(),
			Asset { fun: Fungible(UNITS), id: AssetId(RelayLocation::get()) },
		));
		pub const CheckedAccount: Option<(AccountId, xcm_builder::MintLocation)> = None;
		pub TrustedReserve: Option<(Location, Asset)> = Some((
			HydrationLocation::get(),
			Hollar::get(),
		));
	}

	impl pallet_xcm_benchmarks::fungible::Config for Runtime {
		type TransactAsset = Balances;

		type CheckedAccount = CheckedAccount;
		type TrustedTeleporter = TrustedTeleporter;
		type TrustedReserve = TrustedReserve;

		fn get_asset() -> Asset {
			Asset { id: AssetId(RelayLocation::get()), fun: Fungible(UNITS) }
		}
	}

	impl pallet_xcm_benchmarks::generic::Config for Runtime {
		type RuntimeCall = RuntimeCall;
		type TransactAsset = Balances;

		fn worst_case_response() -> (u64, Response) {
			(0u64, Response::Version(Default::default()))
		}

		fn worst_case_asset_exchange() -> Result<(Assets, Assets), BenchmarkError> {
			Err(BenchmarkError::Skip)
		}

		fn universal_alias() -> Result<(Location, Junction), BenchmarkError> {
			Err(BenchmarkError::Skip)
		}

		fn transact_origin_and_runtime_call() -> Result<(Location, RuntimeCall), BenchmarkError> {
			Ok((
				AssetHubLocation::get(),
				frame_system::Call::remark_with_event { remark: vec![] }.into(),
			))
		}

		fn subscribe_origin() -> Result<Location, BenchmarkError> {
			Ok(AssetHubLocation::get())
		}

		fn claimable_asset() -> Result<(Location, Location, Assets), BenchmarkError> {
			let origin = AssetHubLocation::get();
			let assets: Assets = (AssetId(RelayLocation::get()), 1_000 * UNITS).into();
			let ticket = Location::new(0, []);
			Ok((origin, ticket, assets))
		}

		fn worst_case_for_trader() -> Result<(Asset, WeightLimit), BenchmarkError> {
			Ok((
				Asset { id: AssetId(RelayLocation::get()), fun: Fungible(1_000_000 * UNITS) },
				Limited(Weight::from_parts(5000, 5000)),
			))
		}

		fn unlockable_asset() -> Result<(Location, Location, Asset), BenchmarkError> {
			Err(BenchmarkError::Skip)
		}

		fn export_message_origin_and_destination(
		) -> Result<(Location, NetworkId, InteriorLocation), BenchmarkError> {
			Err(BenchmarkError::Skip)
		}

		fn alias_origin() -> Result<(Location, Location), BenchmarkError> {
			use system_parachains_common::benchmarking::set_up_worst_case_authorized_alias;

			// Worst case: `AuthorizedAliasers`, the last and priciest `Aliasers` entry.
			Ok(set_up_worst_case_authorized_alias::<Runtime>())
		}
	}

	pub use cumulus_pallet_session_benchmarking::Pallet as SessionBench;
	pub use frame_benchmarking::{BenchmarkBatch, BenchmarkError, BenchmarkList};
	pub use frame_support::traits::StorageInfoTrait;
	pub use frame_system_benchmarking::{
		extensions::Pallet as SystemExtensionsBench, Pallet as SystemBench,
	};
	pub use pallet_xcm::benchmarking::Pallet as PalletXcmExtrinsicsBenchmark;
	pub type XcmBalances = pallet_xcm_benchmarks::fungible::Pallet<Runtime>;
	pub type XcmGeneric = pallet_xcm_benchmarks::generic::Pallet<Runtime>;
	pub type Pool = pallet_assets::Pallet<Runtime, PoolAssetsInstance>;
	pub use frame_support::traits::WhitelistedStorageKeys;
	pub use sp_storage::TrackedStorageKey;
}

#[cfg(feature = "runtime-benchmarks")]
use benches::*;

/// Mortality window, in blocks, for the authorized transactions this runtime constructs and
/// submits. They are re-submitted every block by their offchain workers while the action stays due,
/// so a short window lets stale submissions expire from the pool promptly.
///
/// At the 2s block time this is ~4.3 minutes.
///
/// NOTE: must be a power of two for `Era::mortal`, and cannot exceed `BlockHashCount`.
pub const TRANSACTION_MORTALITY_PERIOD: BlockNumber = 128;

// A mortal era whose period exceeds the number of retained block hashes can never be validated
// (its birth hash is pruned before the window closes), so guard the invariant at compile time.
const _: () = assert!(TRANSACTION_MORTALITY_PERIOD <= BlockHashCount::get());

impl<LocalCall> frame_system::offchain::CreateTransactionBase<LocalCall> for Runtime
where
	RuntimeCall: From<LocalCall>,
{
	type Extrinsic = UncheckedExtrinsic;
	type RuntimeCall = RuntimeCall;
}

impl<LocalCall> frame_system::offchain::CreateBare<LocalCall> for Runtime
where
	RuntimeCall: From<LocalCall>,
{
	fn create_bare(call: Self::RuntimeCall) -> Self::Extrinsic {
		UncheckedExtrinsic::new_bare(call)
	}
}

impl<LocalCall> frame_system::offchain::CreateTransaction<LocalCall> for Runtime
where
	RuntimeCall: From<LocalCall>,
{
	type Extension = TxExtensionV0;

	fn create_transaction(call: Self::RuntimeCall, extension: Self::Extension) -> Self::Extrinsic {
		UncheckedExtrinsic::new_transaction(call, extension)
	}
}

impl<LocalCall> frame_system::offchain::CreateAuthorizedTransaction<LocalCall> for Runtime
where
	RuntimeCall: From<LocalCall>,
{
	fn create_extension() -> Self::Extension {
		(
			frame_system::AuthorizeCall::<Runtime>::new(),
			frame_system::CheckNonZeroSender::<Runtime>::new(),
			frame_system::CheckSpecVersion::<Runtime>::new(),
			frame_system::CheckTxVersion::<Runtime>::new(),
			frame_system::CheckGenesis::<Runtime>::new(),
			// Anchor the mortal era at `block_number() - 1`: offchain workers build this extension
			// while executing on the current block, whose own hash is not yet in storage, so the
			// birth block must be the parent.
			frame_system::CheckEra::<Runtime>::from(generic::Era::mortal(
				u64::from(TRANSACTION_MORTALITY_PERIOD),
				u64::from(System::block_number()).saturating_sub(1),
			)),
			frame_system::CheckNonce::<Runtime>::from(0),
			frame_system::CheckWeight::<Runtime>::new(),
			pallet_asset_tx_payment::ChargeAssetTxPayment::<Runtime>::from(0, None),
			frame_metadata_hash_extension::CheckMetadataHash::<Runtime>::new(false),
		)
			.into()
	}
}

impl_runtime_apis! {
	impl authority_discovery_primitives::AuthorityDiscoveryApi<Block> for Runtime {
		fn authorities() -> Vec<AuthorityDiscoveryId> {
			pallet_authority_discovery::Pallet::<Runtime>::current_authorities().to_vec()
		}
	}

	impl sp_consensus_aura::AuraApi<Block, AuraId> for Runtime {
		fn slot_duration() -> sp_consensus_aura::SlotDuration {
			sp_consensus_aura::SlotDuration::from_millis(SLOT_DURATION)
		}

		fn authorities() -> Vec<AuraId> {
			pallet_aura::Authorities::<Runtime>::get().into_inner()
		}
	}

	impl cumulus_primitives_core::RelayParentOffsetApi<Block> for Runtime {
		fn relay_parent_offset() -> u32 {
			RELAY_PARENT_OFFSET
		}
		fn max_claim_queue_offset() -> u8 {
			cumulus_pallet_parachain_system::Pallet::<Runtime>::max_claim_queue_offset()
		}
	}

	impl cumulus_primitives_aura::AuraUnincludedSegmentApi<Block> for Runtime {
		fn can_build_upon(
			included_hash: <Block as BlockT>::Hash,
			slot: cumulus_primitives_aura::Slot,
		) -> bool {
			ConsensusHook::can_build_upon(included_hash, slot)
		}
	}

	impl sp_api::Core<Block> for Runtime {
		fn version() -> RuntimeVersion {
			VERSION
		}

		fn execute_block(block: <Block as BlockT>::LazyBlock) {
			Executive::execute_block(block)
		}

		fn initialize_block(header: &<Block as BlockT>::Header) -> sp_runtime::ExtrinsicInclusionMode {
			Executive::initialize_block(header)
		}
	}

	impl sp_api::Metadata<Block> for Runtime {
		fn metadata() -> OpaqueMetadata {
			OpaqueMetadata::new(Runtime::metadata().into())
		}

		fn metadata_at_version(version: u32) -> Option<OpaqueMetadata> {
			Runtime::metadata_at_version(version)
		}

		fn metadata_versions() -> Vec<u32> {
			Runtime::metadata_versions()
		}
	}

	impl sp_block_builder::BlockBuilder<Block> for Runtime {
		fn apply_extrinsic(extrinsic: <Block as BlockT>::Extrinsic) -> ApplyExtrinsicResult {
			Executive::apply_extrinsic(extrinsic)
		}

		fn finalize_block() -> <Block as BlockT>::Header {
			Executive::finalize_block()
		}

		fn inherent_extrinsics(data: sp_inherents::InherentData) -> Vec<<Block as BlockT>::Extrinsic> {
			data.create_extrinsics()
		}

		fn check_inherents(
			block: <Block as BlockT>::LazyBlock,
			data: sp_inherents::InherentData,
		) -> sp_inherents::CheckInherentsResult {
			data.check_extrinsics(&block)
		}
	}

	impl sp_transaction_pool::runtime_api::TaggedTransactionQueue<Block> for Runtime {
		fn validate_transaction(
			source: TransactionSource,
			tx: <Block as BlockT>::Extrinsic,
			block_hash: <Block as BlockT>::Hash,
		) -> TransactionValidity {
			Executive::validate_transaction(source, tx, block_hash)
		}
	}

	impl sp_offchain::OffchainWorkerApi<Block> for Runtime {
		fn offchain_worker(header: &<Block as BlockT>::Header) {
			Executive::offchain_worker(header)
		}
	}

	impl sp_session::SessionKeys<Block> for Runtime {
		fn generate_session_keys(owner: Vec<u8>, seed: Option<Vec<u8>>) -> sp_session::OpaqueGeneratedSessionKeys {
			SessionKeys::generate(&owner, seed).into()
		}

		fn decode_session_keys(
			encoded: Vec<u8>,
		) -> Option<Vec<(Vec<u8>, KeyTypeId)>> {
			SessionKeys::decode_into_raw_public_keys(&encoded)
		}
	}

	impl frame_support::view_functions::runtime_api::RuntimeViewFunction<Block> for Runtime {
		fn execute_view_function(
			id: frame_support::view_functions::ViewFunctionId,
			input: Vec<u8>
		) -> Result<Vec<u8>, frame_support::view_functions::ViewFunctionDispatchError> {
			Runtime::execute_view_function(id, input)
		}
	}

	impl frame_system_rpc_runtime_api::AccountNonceApi<Block, AccountId, Nonce> for Runtime {
		fn account_nonce(account: AccountId) -> Nonce {
			System::account_nonce(account)
		}
	}

	impl pallet_transaction_payment_rpc_runtime_api::TransactionPaymentApi<Block, Balance> for Runtime {
		fn query_info(
			uxt: <Block as BlockT>::Extrinsic,
			len: u32,
		) -> pallet_transaction_payment_rpc_runtime_api::RuntimeDispatchInfo<Balance> {
			TransactionPayment::query_info(uxt, len)
		}
		fn query_fee_details(
			uxt: <Block as BlockT>::Extrinsic,
			len: u32,
		) -> pallet_transaction_payment::FeeDetails<Balance> {
			TransactionPayment::query_fee_details(uxt, len)
		}
		fn query_weight_to_fee(weight: Weight) -> Balance {
			TransactionPayment::weight_to_fee(weight)
		}
		fn query_length_to_fee(length: u32) -> Balance {
			TransactionPayment::length_to_fee(length)
		}
	}

	impl pallet_transaction_payment_rpc_runtime_api::TransactionPaymentCallApi<Block, Balance, RuntimeCall>
		for Runtime
	{
		fn query_call_info(
			call: RuntimeCall,
			len: u32,
		) -> pallet_transaction_payment::RuntimeDispatchInfo<Balance> {
			TransactionPayment::query_call_info(call, len)
		}
		fn query_call_fee_details(
			call: RuntimeCall,
			len: u32,
		) -> pallet_transaction_payment::FeeDetails<Balance> {
			TransactionPayment::query_call_fee_details(call, len)
		}
		fn query_weight_to_fee(weight: Weight) -> Balance {
			TransactionPayment::weight_to_fee(weight)
		}
		fn query_length_to_fee(length: u32) -> Balance {
			TransactionPayment::length_to_fee(length)
		}
	}

	impl xcm_runtime_apis::fees::XcmPaymentApi<Block> for Runtime {
		fn query_acceptable_payment_assets(xcm_version: xcm::Version) -> Result<Vec<VersionedAssetId>, XcmPaymentApiError> {
			// DOT, plus every asset governance registered a rate for.
			// `AssetKind` is an arbitrary `Location`, so a rate may also be registered for the
			// relay location itself; skip it there to avoid reporting DOT twice.
			let relay_location = xcm_config::RelayLocation::get();
			let acceptable_assets = core::iter::once(AssetId(relay_location.clone()))
				.chain(
					pallet_asset_rate::ConversionRateToNative::<Runtime>::iter_keys()
						.filter(|asset_kind| asset_kind != &relay_location)
						.map(AssetId),
				)
				.collect::<Vec<_>>();
			PolkadotXcm::query_acceptable_payment_assets(xcm_version, acceptable_assets)
		}

		fn query_weight_to_asset_fee(weight: Weight, asset: VersionedAssetId) -> Result<u128, XcmPaymentApiError> {
			use crate::xcm_config::XcmConfig;
			type Trader = <XcmConfig as xcm_executor::Config>::Trader;
			PolkadotXcm::query_weight_to_asset_fee::<Trader>(weight, asset)
		}

		fn query_xcm_weight(message: VersionedXcm<()>) -> Result<Weight, XcmPaymentApiError> {
			PolkadotXcm::query_xcm_weight(message)
		}

		fn query_delivery_fees(destination: VersionedLocation, message: VersionedXcm<()>, asset_id: VersionedAssetId) -> Result<VersionedAssets, XcmPaymentApiError> {
			type AssetExchanger = <xcm_config::XcmConfig as xcm_executor::Config>::AssetExchanger;
			PolkadotXcm::query_delivery_fees::<AssetExchanger>(destination, message, asset_id)
		}
	}

	impl xcm_runtime_apis::dry_run::DryRunApi<Block, RuntimeCall, RuntimeEvent, OriginCaller> for Runtime {
		fn dry_run_call(origin: OriginCaller, call: RuntimeCall, result_xcms_version: XcmVersion) -> Result<CallDryRunEffects<RuntimeEvent>, XcmDryRunApiError> {
			PolkadotXcm::dry_run_call::<Runtime, xcm_config::XcmRouter, OriginCaller, RuntimeCall>(origin, call, result_xcms_version)
		}

		fn dry_run_xcm(origin_location: VersionedLocation, xcm: VersionedXcm<RuntimeCall>) -> Result<XcmDryRunEffects<RuntimeEvent>, XcmDryRunApiError> {
			PolkadotXcm::dry_run_xcm::<xcm_config::XcmRouter>(origin_location, xcm)
		}
	}

	impl xcm_runtime_apis::conversions::LocationToAccountApi<Block, AccountId> for Runtime {
		fn convert_location(location: VersionedLocation) -> Result<
			AccountId,
			xcm_runtime_apis::conversions::Error
		> {
			xcm_runtime_apis::conversions::LocationToAccountHelper::<
				AccountId,
				xcm_config::LocationToAccountId,
			>::convert_location(location)
		}
	}

	impl xcm_runtime_apis::trusted_query::TrustedQueryApi<Block> for Runtime {
		fn is_trusted_reserve(asset: VersionedAsset, location: VersionedLocation) -> xcm_runtime_apis::trusted_query::XcmTrustedQueryResult {
			PolkadotXcm::is_trusted_reserve(asset, location)
		}
		fn is_trusted_teleporter(asset: VersionedAsset, location: VersionedLocation) -> xcm_runtime_apis::trusted_query::XcmTrustedQueryResult {
			PolkadotXcm::is_trusted_teleporter(asset, location)
		}
	}

	impl xcm_runtime_apis::authorized_aliases::AuthorizedAliasersApi<Block> for Runtime {
		fn authorized_aliasers(target: VersionedLocation) -> Result<
			Vec<xcm_runtime_apis::authorized_aliases::OriginAliaser>,
			xcm_runtime_apis::authorized_aliases::Error
		> {
			PolkadotXcm::authorized_aliasers(target)
		}
		fn is_authorized_alias(origin: VersionedLocation, target: VersionedLocation) -> Result<
			bool,
			xcm_runtime_apis::authorized_aliases::Error
		> {
			PolkadotXcm::is_authorized_alias(origin, target)
		}
	}

	impl indiv_pallet_game::runtime_api::PalletGameApi<Block, AccountId> for Runtime {
		fn tenure_credits(
			player: indiv_support::identity::AccountOrPerson<AccountId>,
		) -> Result<u32, sp_runtime::DispatchError> {
			Game::tenure_credits(player)
		}
	}

	#[api_version(2)]
	impl indiv_pallet_nft_credits::runtime_api::NftCreditsApi<Block, AccountId, BlockNumber> for Runtime {
		fn nft_claim_credit_roots(
			claimant: indiv_support::identity::AccountOrPerson<AccountId>,
		) -> Vec<(BlockNumber, indiv_support::credit_trees::NftClaimCreditTree)> {
			NftCredits::nft_claim_credit_roots(&claimant)
		}

		fn nft_claim_credit_proofs(
			tree_block: BlockNumber,
			claimant: indiv_support::identity::AccountOrPerson<AccountId>,
		) -> Result<Vec<indiv_pallet_nft_credits::NftClaimCreditProof>, indiv_pallet_nft_credits::NftClaimCreditProofError> {
			NftCredits::nft_claim_credit_proofs(tree_block, &claimant)
		}

		fn nft_claim_credit_proof_from_awards(
			tree_block: BlockNumber,
			awards: Vec<indiv_pallet_nft_credits::NftClaimCreditAward<AccountId>>,
			leaf_index: u32,
		) -> Result<indiv_pallet_nft_credits::NftClaimCreditProof, indiv_pallet_nft_credits::NftClaimCreditProofError> {
			NftCredits::nft_claim_credit_proof_from_awards(tree_block, awards, leaf_index)
		}

		fn nft_claim_credit_blocks(
			claimant: indiv_support::identity::AccountOrPerson<AccountId>,
		) -> Vec<(BlockNumber, indiv_pallet_nft_credits::NftClaimCreditBlockState)> {
			NftCredits::nft_claim_credit_blocks(&claimant)
		}
	}

	impl cumulus_primitives_core::CollectCollationInfo<Block> for Runtime {
		fn collect_collation_info(header: &<Block as BlockT>::Header) -> cumulus_primitives_core::CollationInfo {
			ParachainSystem::collect_collation_info(header)
		}
	}

	impl cumulus_primitives_core::GetParachainInfo<Block> for Runtime {
		fn parachain_id() -> ParaId {
			ParachainInfo::parachain_id()
		}
	}

	impl cumulus_primitives_core::KeyToIncludeInRelayProof<Block> for Runtime {
		fn keys_to_prove() -> cumulus_primitives_core::RelayProofRequest {
			cumulus_primitives_core::RelayProofRequest {
				keys: ValidatorCollators::relay_keys_to_prove(),
			}
		}
	}

	#[cfg(feature = "try-runtime")]
	impl frame_try_runtime::TryRuntime<Block> for Runtime {
		fn on_runtime_upgrade(checks: frame_try_runtime::UpgradeCheckSelect) -> (Weight, Weight) {
			let weight = Executive::try_runtime_upgrade(checks).unwrap();
			(weight, RuntimeBlockWeights::get().max_block)
		}

		fn execute_block(
			block: <Block as BlockT>::LazyBlock,
			state_root_check: bool,
			signature_check: bool,
			select: frame_try_runtime::TryStateSelect,
		) -> Weight {
			// NOTE: intentional unwrap: we don't want to propagate the error backwards, and want to
			// have a backtrace here.
			Executive::try_execute_block(block, state_root_check, signature_check, select).unwrap()
		}
	}

	#[cfg(feature = "runtime-benchmarks")]
	impl frame_benchmarking::Benchmark<Block> for Runtime {
		fn benchmark_metadata(extra: bool) -> (
			Vec<frame_benchmarking::BenchmarkList>,
			Vec<frame_support::traits::StorageInfo>,
		) {
			let mut list = Vec::<BenchmarkList>::new();
			list_benchmarks!(list, extra);

			let storage_info = AllPalletsWithSystem::storage_info();
			(list, storage_info)
		}

		fn dispatch_benchmark(
			config: frame_benchmarking::BenchmarkConfig
		) -> Result<Vec<frame_benchmarking::BenchmarkBatch>, alloc::string::String> {
			let whitelist: Vec<TrackedStorageKey> = AllPalletsWithSystem::whitelisted_storage_keys();
			let mut batches = Vec::<BenchmarkBatch>::new();
			let params = (&config, &whitelist);
			add_benchmarks!(params, batches);

			Ok(batches)
		}
	}

	impl sp_genesis_builder::GenesisBuilder<Block> for Runtime {
		fn build_state(config: Vec<u8>) -> sp_genesis_builder::Result {
			build_state::<RuntimeGenesisConfig>(config)
		}

		fn get_preset(id: &Option<sp_genesis_builder::PresetId>) -> Option<Vec<u8>> {
			get_preset::<RuntimeGenesisConfig>(id, &genesis_config_presets::get_preset)
		}

		fn preset_names() -> Vec<sp_genesis_builder::PresetId> {
			genesis_config_presets::preset_names()
		}
	}
}

cumulus_pallet_parachain_system::register_validate_block! {
	Runtime = Runtime,
	BlockExecutor = cumulus_pallet_aura_ext::BlockExecutor::<Runtime, Executive>,
}

#[test]
fn test_ed_is_one_tenth_of_relay() {
	let relay_ed = polkadot_runtime_constants::currency::EXISTENTIAL_DEPOSIT;
	let people_ed = ExistentialDeposit::get();
	assert_eq!(relay_ed / 10, people_ed);
}
