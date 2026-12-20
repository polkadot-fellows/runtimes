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

//! # Asset Hub Polkadot Runtime
//!
//! Asset Hub Polkadot is a parachain that provides an interface to create, manage, and use assets.
//! Assets may be fungible or non-fungible.
//!
//! ## Renaming
//!
//! This chain was originally known as "Statemint". You may see references to Statemint, Statemine,
//! and Westmint throughout the codebase. These are synonymous with "Asset Hub Polkadot, Kusama, and
//! Westend", respectively.
//!
//! ## Assets
//!
//! - Fungibles: Configuration of `pallet-assets`.
//! - Non-Fungibles (NFTs): Configuration of `pallet-uniques`.
//!
//! ## Other Functionality
//!
//! ### Native Balances
//!
//! Asset Hub Polkadot uses its parent DOT token as its native asset.
//!
//! ### Governance
//!
//! As a system parachain, Asset Hub defers its governance (namely, its `Root` origin), to its
//! Relay Chain parent, Polkadot.
//!
//! ### Collator Selection
//!
//! Asset Hub uses `pallet-collator-selection`, a simple first-come-first-served registration
//! system where collators can reserve a small bond to join the block producer set. There is no
//! slashing.
//!
//! ### XCM
//!
//! Because Asset Hub is fully under the control of the Relay Chain, it is meant to be a
//! `TrustedTeleporter`. It can also serve as a reserve location to other parachains for DOT as well
//! as other local assets.

#![cfg_attr(not(feature = "std"), no_std)]
#![recursion_limit = "512"]

// Make the WASM binary available.
#[cfg(feature = "std")]
include!(concat!(env!("OUT_DIR"), "/wasm_binary.rs"));

#[cfg(all(not(feature = "polkadot-ahm"), feature = "on-chain-release-build"))]
compile_error!("Asset Hub migration requires the `polkadot-ahm` feature");

extern crate alloc;

pub mod bridge_to_ethereum_config;
pub mod genesis_config_presets;
pub mod governance;
pub mod individuality;
pub mod kill_switch;
pub mod migrations;
mod psm;
#[cfg(all(test, feature = "try-runtime"))]
mod remote_tests;
pub mod staking;
pub mod treasury;
mod weights;
pub mod xcm_config;

use crate::governance::WhitelistedCaller;
use alloc::{borrow::Cow, vec, vec::Vec};
use assets_common::{
	foreign_creators::ForeignCreators,
	local_and_foreign_assets::{ForeignAssetReserveData, LocalFromLeft, TargetFromLeft},
	matching::{FromNetwork, FromSiblingParachain},
	AssetIdForTrustBackedAssetsConvert,
};
use core::cmp::Ordering;
use cumulus_pallet_parachain_system::{RelayNumberMonotonicallyIncreases, RelaychainDataProvider};
use cumulus_primitives_core::{AggregateMessageOrigin, ParaId};
use frame_support::traits::EnsureOrigin;
use governance::{
	pallet_custom_origins, FellowshipAdmin, GeneralAdmin, ProsperityEmergency, StakingAdmin,
	TechnicalMaintenance, Treasurer, TreasurySpender,
};
use polkadot_core_primitives::AccountIndex;
use polkadot_runtime_constants::time::{
	DAYS as RC_DAYS, HOURS as RC_HOURS, MINUTES as RC_MINUTES, YEARS as RC_YEARS,
};
use sp_api::impl_runtime_apis;
use sp_core::{crypto::KeyTypeId, ConstU128, Get, OpaqueMetadata};
use sp_runtime::{
	generic, impl_opaque_keys,
	traits::{
		AccountIdLookup, BlakeTwo256, Block as BlockT, ConvertInto, IdentityLookup, MultiVersion,
		PipelineAtVers, Verify,
	},
	transaction_validity::{TransactionSource, TransactionValidity},
	ApplyExtrinsicResult, FixedU128, Perbill, Permill,
};
use xcm::latest::prelude::*;
use xcm_runtime_apis::{
	dry_run::{CallDryRunEffects, Error as XcmDryRunApiError, XcmDryRunEffects},
	fees::Error as XcmPaymentApiError,
};

use sp_version::RuntimeVersion;

use authority_discovery_primitives::AuthorityId as AuthorityDiscoveryId;
use codec::{Decode, DecodeWithMemTracking, Encode, MaxEncodedLen};
use frame_support::{
	construct_runtime,
	dispatch::DispatchClass,
	dynamic_params::{dynamic_pallet_params, dynamic_params},
	genesis_builder_helper::{build_state, get_preset},
	migrations::ForceUnstuckOnFailedMigration,
	parameter_types,
	traits::{
		fungible::{self, HoldConsideration},
		fungibles,
		tokens::imbalance::{ResolveAssetTo, ResolveTo},
		AsEnsureOriginWithArg, ConstBool, ConstU32, ConstU64, ConstU8, ConstantStoragePrice,
		Contains, EitherOf, EitherOfDiverse, Equals, InsideBoth, InstanceFilter,
		LinearStoragePrice, NeverEnsureOrigin, PrivilegeCmp, TransformOrigin, WithdrawReasons,
	},
	weights::{ConstantMultiplier, Weight},
	PalletId,
};
use frame_system::{
	limits::{BlockLength, BlockWeights},
	pallet_prelude::BlockNumberFor,
	EnsureRoot, EnsureRootWithSuccess, EnsureSigned,
};
use pallet_asset_conversion_precompiles::AssetConversion as AssetConversionPrecompile;
use pallet_assets_precompiles::{
	Erc20TransferLogsCallback, ForeignAssetId, ForeignIdConfig, InlineIdConfig, ERC20,
};
use pallet_nfts::PalletFeatures;
use pallet_nomination_pools::PoolId;
use pallet_vesting_precompiles::Vesting as VestingPrecompile;
use pallet_xcm_precompiles::XcmPrecompile;
use parachains_common::{
	message_queue::*, AccountId, AssetHubPolkadotAuraId as AuraId, AssetIdForTrustBackedAssets,
	Balance, BlockNumber, Hash, Header, Nonce, Signature,
};
use sp_runtime::Debug;
use system_parachains_constants::{
	async_backing::{
		AVERAGE_ON_INITIALIZE_RATIO, HOURS, MAXIMUM_BLOCK_WEIGHT, MINUTES, NORMAL_DISPATCH_RATIO,
	},
	polkadot::{
		consensus::{
			elastic_scaling::{
				BLOCK_PROCESSING_VELOCITY, HOURS as PARA_HOURS,
				MILLISECS_PER_BLOCK as PARA_MILLISECS_PER_BLOCK, RELAY_PARENT_OFFSET,
				UNINCLUDED_SEGMENT_CAPACITY,
			},
			MAX_AURA_AUTHORITIES, RELAY_CHAIN_SLOT_DURATION_MILLIS,
		},
		currency::*,
		fee::WeightToFee as DotWeightToFee,
		staking::{EXPECTED_ERA_DURATION_MILLIS, LEFT_AUTHORS_BUFFER, MAX_VALIDATOR_SET},
	},
};
use xcm::{
	latest::prelude::{AssetId, BodyId},
	Version as XcmVersion, VersionedAsset, VersionedAssetId, VersionedAssets, VersionedLocation,
	VersionedXcm,
};
use xcm_config::{
	DotLocation, FellowshipLocation, ForeignAssetsConvertedConcreteId, LocationToAccountId,
	PoolAssetsConvertedConcreteId, RelayChainLocation, TrustBackedAssetsConvertedConcreteId,
	TrustBackedAssetsPalletLocation, XcmOriginToTransactDispatchOrigin,
};

#[cfg(any(feature = "std", test))]
pub use sp_runtime::BuildStorage;

// Polkadot imports
use pallet_xcm::{EnsureXcm, IsVoiceOfBody};
use polkadot_runtime_common::{
	claims as pallet_claims, prod_or_fast, BlockHashCount, SlowAdjustingFeeUpdate,
};
use polkadot_runtime_constants::fellowship::IsFellowshipVoice;
use weights::{BlockExecutionWeight, ExtrinsicBaseWeight, InMemoryDbWeight};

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
	// Note: "statemint" is the legacy name for this chain. It has been renamed to
	// "asset-hub-polkadot". Many wallets/tools depend on the `spec_name`, so it remains "statemint"
	// for the time being. Wallets/tools should update to treat "asset-hub-polkadot" equally.
	impl_name: Cow::Borrowed("statemint"),
	spec_name: Cow::Borrowed("statemint"),
	authoring_version: 1,
	spec_version: 2_007_002,
	impl_version: 0,
	apis: RUNTIME_API_VERSIONS,
	transaction_version: 15,
	system_version: 1,
};

/// Asset Hub Polkadot uses a 24s Aura slot duration.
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

/// Calls that are temporarily disabled at the runtime level.
///
/// The network is transitioning to a higher validator self-stake requirement
/// (`MinValidatorBond`). During this transition, `reap_stash` is filtered out to protect
/// previously-safe validators from getting permissionlessly reaped during the transition period.
///
/// The filter is intended to be removed once the transition completes and all active set validators
/// are consistently above the new minimum. Other staking calls remain permitted.
pub struct AllExceptReapStash;
impl Contains<RuntimeCall> for AllExceptReapStash {
	fn contains(call: &RuntimeCall) -> bool {
		!matches!(call, RuntimeCall::Staking(pallet_staking_async::Call::reap_stash { .. }))
	}
}

// Configure FRAME pallets to include in runtime.
impl frame_system::Config for Runtime {
	type BaseCallFilter = InsideBoth<AllExceptReapStash, TxPause>;
	type BlockWeights = RuntimeBlockWeights;
	type BlockLength = RuntimeBlockLength;
	type AccountId = AccountId;
	type RuntimeCall = RuntimeCall;
	type Lookup = AccountIdLookup<AccountId, ()>;
	type Nonce = Nonce;
	type Hash = Hash;
	type Hashing = BlakeTwo256;
	type Block = Block;
	type RuntimeEvent = RuntimeEvent;
	type RuntimeTask = RuntimeTask;
	type RuntimeOrigin = RuntimeOrigin;
	type BlockHashCount = BlockHashCount;
	type DbWeight = InMemoryDbWeight;
	type Version = Version;
	type PalletInfo = PalletInfo;
	type OnNewAccount = pallet_revive::AutoMapper<Runtime>;
	type OnKilledAccount = pallet_revive::AutoMapper<Runtime>;
	type AccountData = pallet_balances::AccountData<Balance>;
	type SystemWeightInfo = weights::frame_system::WeightInfo<Runtime>;
	type ExtensionsWeightInfo = weights::frame_system_extensions::WeightInfo<Runtime>;
	type SS58Prefix = SS58Prefix;
	type OnSetCode = cumulus_pallet_parachain_system::ParachainSetCode<Self>;
	type MaxConsumers = ConstU32<64>;
	type SingleBlockMigrations = migrations::SingleBlockMigrations;
	type MultiBlockMigrator = MultiBlockMigrations;
	type PreInherents = ();
	type PostInherents = ();
	type PostTransactions = ();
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
	type FailedMigrationHandler = ForceUnstuckOnFailedMigration;
	type MaxServiceWeight = MbmServiceWeight;
	type WeightInfo = weights::pallet_migrations::WeightInfo<Runtime>;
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
	// This comes from system_parachains_constants::polkadot::currency and is the ED for all system
	// parachains. For Asset Hub in particular, we set it to 1/10th of the amount.
	pub const ExistentialDeposit: Balance = SYSTEM_PARA_EXISTENTIAL_DEPOSIT / 10;
}

impl pallet_balances::Config for Runtime {
	type MaxLocks = ConstU32<50>;
	/// The type for recording an account's balance.
	type Balance = Balance;
	/// The ubiquitous event type.
	type RuntimeEvent = RuntimeEvent;
	type DustRemoval = Dap;
	type ExistentialDeposit = ExistentialDeposit;
	type AccountStore = System;
	type WeightInfo = weights::pallet_balances::WeightInfo<Runtime>;
	type MaxReserves = ConstU32<50>;
	type ReserveIdentifier = [u8; 8];
	type RuntimeHoldReason = RuntimeHoldReason;
	type RuntimeFreezeReason = RuntimeFreezeReason;
	type DoneSlashHandler = ();
}

parameter_types! {
	pub UnvestedFundsAllowedWithdrawReasons: WithdrawReasons =
		WithdrawReasons::except(WithdrawReasons::TRANSFER | WithdrawReasons::RESERVE);
}

impl pallet_vesting::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type BlockNumberToBalance = ConvertInto;
	type MinVestedTransfer = ExistentialDeposit;
	type WeightInfo = weights::pallet_vesting::WeightInfo<Runtime>;
	type UnvestedFundsAllowedWithdrawReasons = UnvestedFundsAllowedWithdrawReasons;
	/// Note for wallets and implementers: This means that vesting schedules are evaluated with the
	/// block number of the Relay Chain, not the parachain. This is because with Coretime and Async
	/// Backing, parachain block numbers may not be a good proxy for time. Vesting schedules should
	/// be set accordingly.
	type BlockNumberProvider = RelaychainDataProvider<Runtime>;
	const MAX_VESTING_SCHEDULES: u32 = 28;
}

parameter_types! {
	/// Relay Chain `TransactionByteFee` / 10
	pub const TransactionByteFee: Balance = system_parachains_constants::polkadot::fee::TRANSACTION_BYTE_FEE;
}

impl pallet_transaction_payment::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type OnChargeTransaction = pallet_transaction_payment::FungibleAdapter<
		Balances,
		ResolveTo<staking::DapStagingAccount, Balances>,
	>;
	type WeightToFee = DotWeightToFee<Self>;
	type LengthToFee = ConstantMultiplier<Balance, TransactionByteFee>;
	type FeeMultiplierUpdate = SlowAdjustingFeeUpdate<Self>;
	type OperationalFeeMultiplier = ConstU8<5>;
	type WeightInfo = weights::pallet_transaction_payment::WeightInfo<Self>;
}

#[cfg(feature = "runtime-benchmarks")]
impl pallet_transaction_payment::BenchmarkConfig for Runtime {}

parameter_types! {
	pub const AssetDeposit: Balance = system_para_deposit(1, 190);
	pub const AssetAccountDeposit: Balance = system_para_deposit(1, 16);
	pub const AssetsStringLimit: u32 = 50;
	/// Key = 32 bytes, Value = 36 bytes (32+1+1+1+1)
	// https://github.com/paritytech/substrate/blob/069917b/frame/assets/src/lib.rs#L257L271
	pub const MetadataDepositBase: Balance = system_para_deposit(1, 68);
	pub const MetadataDepositPerByte: Balance = system_para_deposit(0, 1);
}

/// We allow root to execute privileged asset operations.
pub type AssetsForceOrigin = EnsureRoot<AccountId>;

// Called "Trust Backed" assets because these are generally registered by some account, and users of
// the asset assume it has some claimed backing. The pallet is called `Assets` in
// `construct_runtime` to avoid breaking changes on storage reads.
pub type TrustBackedAssetsInstance = pallet_assets::Instance1;
type TrustBackedAssetsCall = pallet_assets::Call<Runtime, TrustBackedAssetsInstance>;
impl pallet_assets::Config<TrustBackedAssetsInstance> for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Balance = Balance;
	type AssetId = AssetIdForTrustBackedAssets;
	type AssetIdParameter = codec::Compact<AssetIdForTrustBackedAssets>;
	type Currency = Balances;
	type CreateOrigin = AsEnsureOriginWithArg<EnsureSigned<AccountId>>;
	type ForceOrigin = AssetsForceOrigin;
	type AssetDeposit = AssetDeposit;
	type MetadataDepositBase = MetadataDepositBase;
	type MetadataDepositPerByte = MetadataDepositPerByte;
	type ApprovalDeposit = ExistentialDeposit;
	type StringLimit = AssetsStringLimit;
	// Freezes and holds on trust-backed assets are required by `pallet_revive::PGasDeposit`, which
	// holds PGAS as a contract's storage deposit and freezes the PGAS existential deposit it mints
	// into each contract account.
	type Freezer = AssetsFreezer;
	type Holder = AssetsHolder;
	type Extra = ();
	type WeightInfo = weights::pallet_assets_local::WeightInfo<Runtime>;
	type CallbackHandle = Erc20TransferLogsCallback<
		Runtime,
		InlineIdConfig<{ TRUST_BACKED_ASSETS_PRECOMPILE }>,
		TrustBackedAssetsInstance,
	>;
	type AssetIdAllocator = pallet_assets::AutoIncAssetId<Runtime, TrustBackedAssetsInstance>;
	type AssetAccountDeposit = AssetAccountDeposit;
	type RemoveItemsLimit = frame_support::traits::ConstU32<1000>;
	type ReserveData = ();
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = ();
}

/// Allows freezes on the `Assets` pallet.
pub type AssetsFreezerInstance = pallet_assets_freezer::Instance1;
impl pallet_assets_freezer::Config<AssetsFreezerInstance> for Runtime {
	type RuntimeFreezeReason = RuntimeFreezeReason;
	type RuntimeEvent = RuntimeEvent;
}

/// Allows holds on the `Assets` pallet.
pub type AssetsHolderInstance = pallet_assets_holder::Instance1;
impl pallet_assets_holder::Config<AssetsHolderInstance> for Runtime {
	type RuntimeHoldReason = RuntimeHoldReason;
	type RuntimeEvent = RuntimeEvent;
}

parameter_types! {
	// we just reuse the same deposits
	pub const ForeignAssetsAssetDeposit: Balance = AssetDeposit::get();
	pub const ForeignAssetsAssetAccountDeposit: Balance = AssetAccountDeposit::get();
	pub const ForeignAssetsAssetsStringLimit: u32 = AssetsStringLimit::get();
	pub const ForeignAssetsMetadataDepositBase: Balance = MetadataDepositBase::get();
	pub const ForeignAssetsMetadataDepositPerByte: Balance = MetadataDepositPerByte::get();
}

/// Assets managed by some foreign location.
///
/// Note: we do not declare a `ForeignAssetsCall` type, as this type is used in proxy definitions.
/// We assume that a foreign location would not want to set an individual, local account as a proxy
/// for the issuance of their assets. This issuance should be managed by the foreign location's
/// governance.
pub type ForeignAssetsInstance = pallet_assets::Instance2;
impl pallet_assets::Config<ForeignAssetsInstance> for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Balance = Balance;
	type AssetId = Location;
	type AssetIdParameter = Location;
	type Currency = Balances;
	type CreateOrigin = ForeignCreators<
		(
			FromSiblingParachain<parachain_info::Pallet<Runtime>, Location>,
			FromNetwork<
				xcm_config::UniversalLocation,
				xcm_config::bridging::to_ethereum::EthereumNetwork,
				Location,
			>,
			xcm_config::bridging::to_kusama::KusamaAssetFromAssetHubKusama,
		),
		LocationToAccountId,
		AccountId,
		Location,
	>;
	type ForceOrigin = AssetsForceOrigin;
	type AssetDeposit = ForeignAssetsAssetDeposit;
	type MetadataDepositBase = ForeignAssetsMetadataDepositBase;
	type MetadataDepositPerByte = ForeignAssetsMetadataDepositPerByte;
	type ApprovalDeposit = ExistentialDeposit;
	type StringLimit = ForeignAssetsAssetsStringLimit;
	type Freezer = ();
	type Holder = ();
	type Extra = ();
	type WeightInfo = weights::pallet_assets_foreign::WeightInfo<Runtime>;
	type CallbackHandle = (
		ForeignAssetId<Runtime, ForeignAssetsInstance>,
		Erc20TransferLogsCallback<
			Runtime,
			ForeignIdConfig<{ FOREIGN_ASSETS_PRECOMPILE }, Runtime, ForeignAssetsInstance>,
			ForeignAssetsInstance,
		>,
	);
	type AssetIdAllocator = ();
	type AssetAccountDeposit = ForeignAssetsAssetAccountDeposit;
	type RemoveItemsLimit = frame_support::traits::ConstU32<1000>;
	type ReserveData = ForeignAssetReserveData;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = assets_common::benchmarks::LocationAssetsBenchmarkHelper;
}

parameter_types! {
	// One storage item; key size is 32; value is size 4+4+16+32 bytes = 56 bytes.
	pub const MultisigDepositBase: Balance = system_para_deposit(1, 88);
	// Additional storage item size of 32 bytes.
	pub const MultisigDepositFactor: Balance = system_para_deposit(0, 32);
	pub const MaxSignatories: u32 = 100;
}

impl pallet_multisig::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type RuntimeCall = RuntimeCall;
	type Currency = Balances;
	type DepositBase = MultisigDepositBase;
	type DepositFactor = MultisigDepositFactor;
	type MaxSignatories = MaxSignatories;
	type WeightInfo = weights::pallet_multisig::WeightInfo<Runtime>;
	type BlockNumberProvider = System;
}

impl pallet_utility::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type RuntimeCall = RuntimeCall;
	type PalletsOrigin = OriginCaller;
	type WeightInfo = weights::pallet_utility::WeightInfo<Runtime>;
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
	type WeightInfo = weights::pallet_verify_signature::WeightInfo<Runtime>;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = VerifySignatureBenchmarkHelper;
}

parameter_types! {
	/// Deposit for an index in the indices pallet.
	///
	/// 32 bytes for the account ID and 16 for the deposit. We cannot use `max_encoded_len` since it
	/// is not const.
	pub const IndexDeposit: Balance = system_para_deposit(1, 32 + 16);
}

impl pallet_indices::Config for Runtime {
	type AccountIndex = AccountIndex;
	type Currency = Balances;
	type Deposit = IndexDeposit;
	type RuntimeEvent = RuntimeEvent;
	type WeightInfo = weights::pallet_indices::WeightInfo<Runtime>;
}

parameter_types! {
	// One storage item; key size 32, value size 8; .
	pub const ProxyDepositBase: Balance = system_para_deposit(1, 40);
	// Additional storage item size of 33 bytes.
	pub const ProxyDepositFactor: Balance = system_para_deposit(0, 33);
	pub const MaxProxies: u16 = 32;
	// One storage item; key size 32, value size 16
	pub const AnnouncementDepositBase: Balance = system_para_deposit(1, 48);
	pub const AnnouncementDepositFactor: Balance = system_para_deposit(0, 66);
	pub const MaxPending: u16 = 32;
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
	/// Assets proxy. Can execute any call from `assets`, **including asset transfers**.
	Assets,
	/// Owner proxy. Can execute calls related to asset ownership.
	AssetOwner,
	/// Asset manager. Can execute calls related to asset management.
	AssetManager,
	/// Collator selection proxy. Can execute calls related to collator selection mechanism.
	Collator,

	// New variants introduced by the Asset Hub Migration from the Relay Chain.
	/// Allow to do governance.
	///
	/// Contains pallets `Treasury`, `Bounties`, `Utility`, `ChildBounties`, `ConvictionVoting`,
	/// `Referenda` and `Whitelist`.
	Governance,
	/// Allows access to staking related calls.
	///
	/// Contains the `Staking`, `StakingRcClient`, `Session`, `Utility`, `VoterList`,
	/// `NominationPools` pallets.
	Staking,
	/// Allows access to nomination pools related calls.
	///
	/// Contains the `NominationPools` and `Utility` pallets.
	NominationPools,
	/// To be used with the remote proxy pallet to manage parachain lease auctions on the relay.
	///
	/// This variant cannot do anything on Asset Hub itself.
	Auction,
	/// To be used with the remote proxy pallet to manage parachain registration on the relay.
	///
	/// This variant cannot do anything on Asset Hub itself.
	ParaRegistration,
	/// Operator proxy for validators. Can perform operational tasks: validating, chilling,
	/// kicking, and managing relay chain and Asset Hub session keys. Cannot bond/unbond funds,
	/// change reward destinations, or nominate.
	///
	/// Contains `Staking` (validate, chill, kick), `StakingRcClient` (set_keys, purge_keys),
	/// `Session` (set_keys, purge_keys) and `Utility` batching calls (batch, batch_all,
	/// force_batch).
	StakingOperator,
}

macro_rules! assets_calls {
	() => {
		pallet_assets::Call::create { .. } |
			pallet_assets::Call::force_create { .. } |
			pallet_assets::Call::start_destroy { .. } |
			pallet_assets::Call::destroy_accounts { .. } |
			pallet_assets::Call::destroy_approvals { .. } |
			pallet_assets::Call::finish_destroy { .. } |
			pallet_assets::Call::mint { .. } |
			pallet_assets::Call::burn { .. } |
			pallet_assets::Call::transfer { .. } |
			pallet_assets::Call::transfer_keep_alive { .. } |
			pallet_assets::Call::force_transfer { .. } |
			pallet_assets::Call::freeze { .. } |
			pallet_assets::Call::thaw { .. } |
			pallet_assets::Call::freeze_asset { .. } |
			pallet_assets::Call::thaw_asset { .. } |
			pallet_assets::Call::transfer_ownership { .. } |
			pallet_assets::Call::set_team { .. } |
			pallet_assets::Call::set_metadata { .. } |
			pallet_assets::Call::clear_metadata { .. } |
			pallet_assets::Call::force_set_metadata { .. } |
			pallet_assets::Call::force_clear_metadata { .. } |
			pallet_assets::Call::force_asset_status { .. } |
			pallet_assets::Call::approve_transfer { .. } |
			pallet_assets::Call::cancel_approval { .. } |
			pallet_assets::Call::force_cancel_approval { .. } |
			pallet_assets::Call::transfer_approved { .. } |
			pallet_assets::Call::touch { .. } |
			pallet_assets::Call::refund { .. } |
			pallet_assets::Call::set_min_balance { .. } |
			pallet_assets::Call::touch_other { .. } |
			pallet_assets::Call::refund_other { .. } |
			pallet_assets::Call::block { .. } |
			pallet_assets::Call::transfer_all { .. } |
			pallet_assets::Call::set_reserves { .. }
	};
}

macro_rules! bags_list_calls {
	() => {
		pallet_bags_list::Call::rebag { .. } |
			pallet_bags_list::Call::put_in_front_of { .. } |
			pallet_bags_list::Call::put_in_front_of_other { .. }
	};
}

macro_rules! bounties_calls {
	() => {
		pallet_bounties::Call::propose_bounty { .. } |
			pallet_bounties::Call::approve_bounty { .. } |
			pallet_bounties::Call::propose_curator { .. } |
			pallet_bounties::Call::unassign_curator { .. } |
			pallet_bounties::Call::accept_curator { .. } |
			pallet_bounties::Call::award_bounty { .. } |
			pallet_bounties::Call::claim_bounty { .. } |
			pallet_bounties::Call::close_bounty { .. } |
			pallet_bounties::Call::extend_bounty_expiry { .. } |
			pallet_bounties::Call::approve_bounty_with_curator { .. } |
			pallet_bounties::Call::poke_deposit { .. }
	};
}

macro_rules! child_bounties_calls {
	() => {
		pallet_child_bounties::Call::add_child_bounty { .. } |
			pallet_child_bounties::Call::propose_curator { .. } |
			pallet_child_bounties::Call::accept_curator { .. } |
			pallet_child_bounties::Call::unassign_curator { .. } |
			pallet_child_bounties::Call::award_child_bounty { .. } |
			pallet_child_bounties::Call::claim_child_bounty { .. } |
			pallet_child_bounties::Call::close_child_bounty { .. }
	};
}

macro_rules! claims_calls {
	() => {
		pallet_claims::Call::claim { .. } |
			pallet_claims::Call::mint_claim { .. } |
			pallet_claims::Call::claim_attest { .. } |
			pallet_claims::Call::attest { .. } |
			pallet_claims::Call::move_claim { .. }
	};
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

macro_rules! conviction_voting_calls {
	() => {
		pallet_conviction_voting::Call::vote { .. } |
			pallet_conviction_voting::Call::delegate { .. } |
			pallet_conviction_voting::Call::undelegate { .. } |
			pallet_conviction_voting::Call::unlock { .. } |
			pallet_conviction_voting::Call::remove_vote { .. } |
			pallet_conviction_voting::Call::remove_other_vote { .. }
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

macro_rules! multi_asset_bounties_calls {
	() => {
		pallet_multi_asset_bounties::Call::fund_bounty { .. } |
			pallet_multi_asset_bounties::Call::fund_child_bounty { .. } |
			pallet_multi_asset_bounties::Call::propose_curator { .. } |
			pallet_multi_asset_bounties::Call::accept_curator { .. } |
			pallet_multi_asset_bounties::Call::unassign_curator { .. } |
			pallet_multi_asset_bounties::Call::award_bounty { .. } |
			pallet_multi_asset_bounties::Call::close_bounty { .. } |
			pallet_multi_asset_bounties::Call::check_status { .. } |
			pallet_multi_asset_bounties::Call::retry_payment { .. } |
			pallet_multi_asset_bounties::Call::increase_value { .. }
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

macro_rules! nfts_calls {
	() => {
		pallet_nfts::Call::create { .. } |
			pallet_nfts::Call::force_create { .. } |
			pallet_nfts::Call::destroy { .. } |
			pallet_nfts::Call::mint { .. } |
			pallet_nfts::Call::force_mint { .. } |
			pallet_nfts::Call::burn { .. } |
			pallet_nfts::Call::transfer { .. } |
			pallet_nfts::Call::redeposit { .. } |
			pallet_nfts::Call::lock_item_transfer { .. } |
			pallet_nfts::Call::unlock_item_transfer { .. } |
			pallet_nfts::Call::lock_collection { .. } |
			pallet_nfts::Call::transfer_ownership { .. } |
			pallet_nfts::Call::set_team { .. } |
			pallet_nfts::Call::force_collection_owner { .. } |
			pallet_nfts::Call::force_collection_config { .. } |
			pallet_nfts::Call::approve_transfer { .. } |
			pallet_nfts::Call::cancel_approval { .. } |
			pallet_nfts::Call::clear_all_transfer_approvals { .. } |
			pallet_nfts::Call::lock_item_properties { .. } |
			pallet_nfts::Call::set_attribute { .. } |
			pallet_nfts::Call::force_set_attribute { .. } |
			pallet_nfts::Call::clear_attribute { .. } |
			pallet_nfts::Call::approve_item_attributes { .. } |
			pallet_nfts::Call::cancel_item_attributes_approval { .. } |
			pallet_nfts::Call::set_metadata { .. } |
			pallet_nfts::Call::clear_metadata { .. } |
			pallet_nfts::Call::set_collection_metadata { .. } |
			pallet_nfts::Call::clear_collection_metadata { .. } |
			pallet_nfts::Call::set_accept_ownership { .. } |
			pallet_nfts::Call::set_collection_max_supply { .. } |
			pallet_nfts::Call::update_mint_settings { .. } |
			pallet_nfts::Call::set_price { .. } |
			pallet_nfts::Call::buy_item { .. } |
			pallet_nfts::Call::pay_tips { .. } |
			pallet_nfts::Call::create_swap { .. } |
			pallet_nfts::Call::cancel_swap { .. } |
			pallet_nfts::Call::claim_swap { .. } |
			pallet_nfts::Call::mint_pre_signed { .. } |
			pallet_nfts::Call::set_attributes_pre_signed { .. }
	};
}

macro_rules! nomination_pools_calls {
	() => {
		pallet_nomination_pools::Call::join { .. } |
			pallet_nomination_pools::Call::bond_extra { .. } |
			pallet_nomination_pools::Call::claim_payout { .. } |
			pallet_nomination_pools::Call::unbond { .. } |
			pallet_nomination_pools::Call::pool_withdraw_unbonded { .. } |
			pallet_nomination_pools::Call::withdraw_unbonded { .. } |
			pallet_nomination_pools::Call::create { .. } |
			pallet_nomination_pools::Call::create_with_pool_id { .. } |
			pallet_nomination_pools::Call::nominate { .. } |
			pallet_nomination_pools::Call::set_state { .. } |
			pallet_nomination_pools::Call::set_metadata { .. } |
			pallet_nomination_pools::Call::set_configs { .. } |
			pallet_nomination_pools::Call::update_roles { .. } |
			pallet_nomination_pools::Call::chill { .. } |
			pallet_nomination_pools::Call::bond_extra_other { .. } |
			pallet_nomination_pools::Call::set_claim_permission { .. } |
			pallet_nomination_pools::Call::claim_payout_other { .. } |
			pallet_nomination_pools::Call::set_commission { .. } |
			pallet_nomination_pools::Call::set_commission_max { .. } |
			pallet_nomination_pools::Call::set_commission_change_rate { .. } |
			pallet_nomination_pools::Call::claim_commission { .. } |
			pallet_nomination_pools::Call::adjust_pool_deposit { .. } |
			pallet_nomination_pools::Call::set_commission_claim_permission { .. } |
			pallet_nomination_pools::Call::apply_slash { .. } |
			pallet_nomination_pools::Call::migrate_delegation { .. } |
			pallet_nomination_pools::Call::migrate_pool_to_delegate_stake { .. }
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

macro_rules! referenda_calls {
	() => {
		pallet_referenda::Call::submit { .. } |
			pallet_referenda::Call::place_decision_deposit { .. } |
			pallet_referenda::Call::refund_decision_deposit { .. } |
			pallet_referenda::Call::cancel { .. } |
			pallet_referenda::Call::kill { .. } |
			pallet_referenda::Call::nudge_referendum { .. } |
			pallet_referenda::Call::one_fewer_deciding { .. } |
			pallet_referenda::Call::refund_submission_deposit { .. } |
			pallet_referenda::Call::set_metadata { .. }
	};
}

macro_rules! scheduler_calls {
	() => {
		pallet_scheduler::Call::schedule { .. } |
			pallet_scheduler::Call::cancel { .. } |
			pallet_scheduler::Call::schedule_named { .. } |
			pallet_scheduler::Call::cancel_named { .. } |
			pallet_scheduler::Call::schedule_after { .. } |
			pallet_scheduler::Call::schedule_named_after { .. } |
			pallet_scheduler::Call::set_retry { .. } |
			pallet_scheduler::Call::set_retry_named { .. } |
			pallet_scheduler::Call::cancel_retry { .. } |
			pallet_scheduler::Call::cancel_retry_named { .. }
	};
}

macro_rules! session_calls {
	() => {
		pallet_session::Call::set_keys { .. } | pallet_session::Call::purge_keys { .. }
	};
}

macro_rules! staking_async_calls {
	() => {
		pallet_staking_async::Call::bond { .. } |
			pallet_staking_async::Call::bond_extra { .. } |
			pallet_staking_async::Call::unbond { .. } |
			pallet_staking_async::Call::withdraw_unbonded { .. } |
			pallet_staking_async::Call::validate { .. } |
			pallet_staking_async::Call::nominate { .. } |
			pallet_staking_async::Call::chill { .. } |
			pallet_staking_async::Call::set_payee { .. } |
			pallet_staking_async::Call::set_controller { .. } |
			pallet_staking_async::Call::set_validator_count { .. } |
			pallet_staking_async::Call::increase_validator_count { .. } |
			pallet_staking_async::Call::scale_validator_count { .. } |
			pallet_staking_async::Call::force_no_eras { .. } |
			pallet_staking_async::Call::force_new_era { .. } |
			pallet_staking_async::Call::force_unstake { .. } |
			pallet_staking_async::Call::force_new_era_always { .. } |
			pallet_staking_async::Call::cancel_deferred_slash { .. } |
			pallet_staking_async::Call::payout_stakers { .. } |
			pallet_staking_async::Call::rebond { .. } |
			pallet_staking_async::Call::reap_stash { .. } |
			pallet_staking_async::Call::kick { .. } |
			pallet_staking_async::Call::set_staking_configs { .. } |
			pallet_staking_async::Call::chill_other { .. } |
			pallet_staking_async::Call::force_apply_min_commission { .. } |
			pallet_staking_async::Call::set_min_commission { .. } |
			pallet_staking_async::Call::payout_stakers_by_page { .. } |
			pallet_staking_async::Call::update_payee { .. } |
			pallet_staking_async::Call::deprecate_controller_batch { .. } |
			pallet_staking_async::Call::restore_ledger { .. } |
			pallet_staking_async::Call::migrate_currency { .. } |
			pallet_staking_async::Call::apply_slash { .. } |
			pallet_staking_async::Call::prune_era_step { .. } |
			pallet_staking_async::Call::set_max_commission { .. } |
			pallet_staking_async::Call::set_validator_self_stake_incentive_config { .. }
	};
}

macro_rules! staking_async_rc_client_calls {
	() => {
		pallet_staking_async_rc_client::Call::relay_session_report { .. } |
			pallet_staking_async_rc_client::Call::relay_new_offence_paged { .. } |
			pallet_staking_async_rc_client::Call::set_keys { .. } |
			pallet_staking_async_rc_client::Call::purge_keys { .. }
	};
}

macro_rules! timestamp_calls {
	() => {
		pallet_timestamp::Call::set { .. }
	};
}

macro_rules! treasury_calls {
	() => {
		pallet_treasury::Call::spend_local { .. } |
			pallet_treasury::Call::remove_approval { .. } |
			pallet_treasury::Call::spend { .. } |
			pallet_treasury::Call::payout { .. } |
			pallet_treasury::Call::check_status { .. } |
			pallet_treasury::Call::void_spend { .. }
	};
}

macro_rules! uniques_calls {
	() => {
		pallet_uniques::Call::create { .. } |
			pallet_uniques::Call::force_create { .. } |
			pallet_uniques::Call::destroy { .. } |
			pallet_uniques::Call::mint { .. } |
			pallet_uniques::Call::burn { .. } |
			pallet_uniques::Call::transfer { .. } |
			pallet_uniques::Call::redeposit { .. } |
			pallet_uniques::Call::freeze { .. } |
			pallet_uniques::Call::thaw { .. } |
			pallet_uniques::Call::freeze_collection { .. } |
			pallet_uniques::Call::thaw_collection { .. } |
			pallet_uniques::Call::transfer_ownership { .. } |
			pallet_uniques::Call::set_team { .. } |
			pallet_uniques::Call::approve_transfer { .. } |
			pallet_uniques::Call::cancel_approval { .. } |
			pallet_uniques::Call::force_item_status { .. } |
			pallet_uniques::Call::set_attribute { .. } |
			pallet_uniques::Call::clear_attribute { .. } |
			pallet_uniques::Call::set_metadata { .. } |
			pallet_uniques::Call::clear_metadata { .. } |
			pallet_uniques::Call::set_collection_metadata { .. } |
			pallet_uniques::Call::clear_collection_metadata { .. } |
			pallet_uniques::Call::set_accept_ownership { .. } |
			pallet_uniques::Call::set_collection_max_supply { .. } |
			pallet_uniques::Call::set_price { .. } |
			pallet_uniques::Call::buy_item { .. }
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

macro_rules! whitelist_calls {
	() => {
		pallet_whitelist::Call::whitelist_call { .. } |
			pallet_whitelist::Call::remove_whitelisted_call { .. } |
			pallet_whitelist::Call::dispatch_whitelisted_call { .. } |
			pallet_whitelist::Call::dispatch_whitelisted_call_with_preimage { .. }
	};
}

impl InstanceFilter<RuntimeCall> for ProxyType {
	fn filter(&self, c: &RuntimeCall) -> bool {
		match self {
			ProxyType::Any => true,
			ProxyType::Auction => false, // Only for remote proxy
			ProxyType::NonTransfer => matches!(
				c,
				RuntimeCall::System(frame_system_calls!()) |
				RuntimeCall::Scheduler(scheduler_calls!()) |
				// Not on AH RuntimeCall::Babe(..) |
				RuntimeCall::Timestamp(timestamp_calls!()) |
				RuntimeCall::CollatorSelection(collator_selection_calls!()) |
				RuntimeCall::Indices(pallet_indices::Call::claim{..}) |
				RuntimeCall::Indices(pallet_indices::Call::free{..}) |
				RuntimeCall::Indices(pallet_indices::Call::freeze{..}) |
				// Specifically omitting Indices `transfer`, `force_transfer`
				// Specifically omitting the entire Balances pallet
				RuntimeCall::Staking(staking_async_calls!()) |
				RuntimeCall::StakingRcClient(staking_async_rc_client_calls!()) |
				RuntimeCall::Session(session_calls!()) |
				// Not on AH RuntimeCall::Grandpa(..) |
				RuntimeCall::Treasury(treasury_calls!()) |
				RuntimeCall::Bounties(bounties_calls!()) |
				RuntimeCall::ChildBounties(child_bounties_calls!()) |
				RuntimeCall::MultiAssetBounties(multi_asset_bounties_calls!()) |
				RuntimeCall::ConvictionVoting(conviction_voting_calls!()) |
				RuntimeCall::Referenda(referenda_calls!()) |
				RuntimeCall::Whitelist(whitelist_calls!()) |
				RuntimeCall::Claims(claims_calls!()) |
				RuntimeCall::Vesting(pallet_vesting::Call::vest{..}) |
				RuntimeCall::Vesting(pallet_vesting::Call::vest_other{..}) |
				// Specifically omitting Vesting `vested_transfer`, and `force_vested_transfer`
				RuntimeCall::Utility(utility_calls!()) |
				RuntimeCall::Proxy(proxy_calls!()) |
				RuntimeCall::Multisig(multisig_calls!()) |
				// Not on AH RuntimeCall::Registrar(paras_registrar::Call::register {..}) |
				// Not on AH RuntimeCall::Registrar(paras_registrar::Call::deregister {..}) |
				// Not on AH RuntimeCall::Registrar(paras_registrar::Call::reserve {..}) |
				// Not on AH RuntimeCall::Crowdloan(..) |
				// Not on AH RuntimeCall::Slots(..) |
				// Not on AH RuntimeCall::Auctions(..) |
				RuntimeCall::VoterList(bags_list_calls!()) |
				RuntimeCall::NominationPools(nomination_pools_calls!()) /* Not on AH RuntimeCall::FastUnstake(..) */
			),
			ProxyType::Governance => matches!(
				c,
				RuntimeCall::Treasury(treasury_calls!()) |
					RuntimeCall::Bounties(bounties_calls!()) |
					RuntimeCall::Utility(utility_calls!()) |
					RuntimeCall::ChildBounties(child_bounties_calls!()) |
					RuntimeCall::MultiAssetBounties(multi_asset_bounties_calls!()) |
					RuntimeCall::ConvictionVoting(conviction_voting_calls!()) |
					RuntimeCall::Referenda(referenda_calls!()) |
					RuntimeCall::Whitelist(whitelist_calls!())
			),
			ProxyType::Staking => matches!(
				c,
				RuntimeCall::Staking(staking_async_calls!()) |
					RuntimeCall::StakingRcClient(staking_async_rc_client_calls!()) |
					RuntimeCall::Session(session_calls!()) |
					RuntimeCall::Utility(utility_calls!()) |
					// Not on AH RuntimeCall::FastUnstake(..) |
					RuntimeCall::VoterList(bags_list_calls!()) |
					RuntimeCall::NominationPools(nomination_pools_calls!()) |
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
				RuntimeCall::Staking(pallet_staking_async::Call::validate { .. }) |
					RuntimeCall::Staking(pallet_staking_async::Call::chill { .. }) |
					RuntimeCall::Staking(pallet_staking_async::Call::kick { .. }) |
					RuntimeCall::StakingRcClient(
						pallet_staking_async_rc_client::Call::set_keys { .. }
					) | RuntimeCall::StakingRcClient(
					pallet_staking_async_rc_client::Call::purge_keys { .. }
				) | RuntimeCall::Session(pallet_session::Call::set_keys { .. }) |
					RuntimeCall::Session(pallet_session::Call::purge_keys { .. }) |
					RuntimeCall::Utility(pallet_utility::Call::batch { .. }) |
					RuntimeCall::Utility(pallet_utility::Call::batch_all { .. }) |
					RuntimeCall::Utility(pallet_utility::Call::force_batch { .. })
			),
			ProxyType::NominationPools => {
				matches!(
					c,
					RuntimeCall::NominationPools(nomination_pools_calls!()) |
						RuntimeCall::Utility(utility_calls!())
				)
			},
			ProxyType::CancelProxy => {
				matches!(
					c,
					RuntimeCall::Proxy(pallet_proxy::Call::reject_announcement { .. }) |
						RuntimeCall::Utility(utility_calls!()) |
						RuntimeCall::Multisig(multisig_calls!())
				)
			},
			ProxyType::ParaRegistration => false, // Only for remote proxy
			// AH specific proxy types that are not on the Relay:
			ProxyType::Assets => {
				matches!(
					c,
					RuntimeCall::Assets(assets_calls!()) |
						RuntimeCall::Utility(utility_calls!()) |
						RuntimeCall::Multisig(multisig_calls!()) |
						RuntimeCall::Nfts(nfts_calls!()) |
						RuntimeCall::Uniques(uniques_calls!())
				)
			},
			ProxyType::AssetOwner => matches!(
				c,
				RuntimeCall::Assets(TrustBackedAssetsCall::create { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::start_destroy { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::destroy_accounts { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::destroy_approvals { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::finish_destroy { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::transfer_ownership { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::set_team { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::set_metadata { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::clear_metadata { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::set_min_balance { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::create { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::destroy { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::redeposit { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::transfer_ownership { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::set_team { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::set_collection_max_supply { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::lock_collection { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::create { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::destroy { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::transfer_ownership { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::set_team { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::set_metadata { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::set_attribute { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::set_collection_metadata { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::clear_metadata { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::clear_attribute { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::clear_collection_metadata { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::set_collection_max_supply { .. }) |
					RuntimeCall::Utility(utility_calls!()) |
					RuntimeCall::Multisig(multisig_calls!())
			),
			ProxyType::AssetManager => matches!(
				c,
				RuntimeCall::Assets(TrustBackedAssetsCall::mint { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::burn { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::freeze { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::block { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::thaw { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::freeze_asset { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::thaw_asset { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::touch_other { .. }) |
					RuntimeCall::Assets(TrustBackedAssetsCall::refund_other { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::force_mint { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::update_mint_settings { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::mint_pre_signed { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::set_attributes_pre_signed { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::lock_item_transfer { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::unlock_item_transfer { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::lock_item_properties { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::set_metadata { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::clear_metadata { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::set_collection_metadata { .. }) |
					RuntimeCall::Nfts(pallet_nfts::Call::clear_collection_metadata { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::mint { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::burn { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::freeze { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::thaw { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::freeze_collection { .. }) |
					RuntimeCall::Uniques(pallet_uniques::Call::thaw_collection { .. }) |
					RuntimeCall::Utility(utility_calls!()) |
					RuntimeCall::Multisig(multisig_calls!())
			),
			ProxyType::Collator => matches!(
				c,
				RuntimeCall::CollatorSelection(collator_selection_calls!()) |
					RuntimeCall::Utility(utility_calls!()) |
					RuntimeCall::Multisig(multisig_calls!())
			),
		}
	}

	fn is_superset(&self, o: &Self) -> bool {
		match (self, o) {
			(x, y) if x == y => true,
			(ProxyType::Any, _) => true,
			(_, ProxyType::Any) => false,
			(ProxyType::Assets, ProxyType::AssetOwner) => true,
			(ProxyType::Assets, ProxyType::AssetManager) => true,
			(ProxyType::Staking, ProxyType::StakingOperator) => true,
			// Only list proxy types whose calls are all allowed by `NonTransfer`.
			(
				ProxyType::NonTransfer,
				ProxyType::CancelProxy |
				ProxyType::Collator |
				ProxyType::Governance |
				ProxyType::Staking |
				ProxyType::StakingOperator |
				ProxyType::NominationPools |
				ProxyType::Auction |
				ProxyType::ParaRegistration,
			) => true,
			_ => false,
		}
	}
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

parameter_types! {
	pub const ReservedXcmpWeight: Weight = MAXIMUM_BLOCK_WEIGHT.saturating_div(4);
	pub const ReservedDmpWeight: Weight = MAXIMUM_BLOCK_WEIGHT.saturating_div(4);
	pub const RelayOrigin: AggregateMessageOrigin = AggregateMessageOrigin::Parent;
}

impl cumulus_pallet_parachain_system::Config for Runtime {
	type SchedulingSignatureVerifier = ();
	type RuntimeEvent = RuntimeEvent;
	type OnSystemEvent = ValidatorCollators;
	type SelfParaId = parachain_info::Pallet<Runtime>;
	type DmpQueue = frame_support::traits::EnqueueWithOrigin<MessageQueue, RelayOrigin>;
	type ReservedDmpWeight = ReservedDmpWeight;
	type OutboundXcmpMessageSource = XcmpQueue;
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

impl parachain_info::Config for Runtime {}

impl pallet_message_queue::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type WeightInfo = weights::pallet_message_queue::WeightInfo<Runtime>;
	#[cfg(feature = "runtime-benchmarks")]
	type MessageProcessor = pallet_message_queue::mock_helpers::NoopMessageProcessor<
		cumulus_primitives_core::AggregateMessageOrigin,
	>;
	#[cfg(not(feature = "runtime-benchmarks"))]
	type MessageProcessor = xcm_builder::ProcessXcmMessage<
		AggregateMessageOrigin,
		xcm_executor::XcmExecutor<xcm_config::XcmConfig>,
		RuntimeCall,
	>;
	type Size = u32;
	// The XCMP queue pallet is only ever able to handle the `Sibling(ParaId)` origin:
	type QueueChangeHandler = NarrowOriginToSibling<XcmpQueue>;
	type QueuePausedQuery = NarrowOriginToSibling<XcmpQueue>;
	type HeapSize = sp_core::ConstU32<{ 64 * 1024 }>;
	type MaxStale = sp_core::ConstU32<8>;
	type ServiceWeight = dynamic_params::message_queue::MaxOnInitWeight;
	type IdleMaxServiceWeight = dynamic_params::message_queue::MaxOnIdleWeight;
}

impl cumulus_pallet_aura_ext::Config for Runtime {}

parameter_types! {
	/// The asset ID for the asset that we use to pay for message delivery fees.
	pub FeeAssetId: AssetId = AssetId(xcm_config::DotLocation::get());
	/// The base fee for the message delivery fees.
	pub const ToSiblingBaseDeliveryFee: u128 = CENTS.saturating_mul(3);
	pub const ToParentBaseDeliveryFee: u128 = CENTS.saturating_mul(3);
}

pub type PriceForSiblingParachainDelivery = polkadot_runtime_common::xcm_sender::ExponentialPrice<
	FeeAssetId,
	ToSiblingBaseDeliveryFee,
	TransactionByteFee,
	XcmpQueue,
>;
pub type PriceForParentDelivery = polkadot_runtime_common::xcm_sender::ExponentialPrice<
	FeeAssetId,
	ToParentBaseDeliveryFee,
	TransactionByteFee,
	ParachainSystem,
>;

impl cumulus_pallet_xcmp_queue::Config for Runtime {
	type WeightInfo = weights::cumulus_pallet_xcmp_queue::WeightInfo<Runtime>;
	type RuntimeEvent = RuntimeEvent;
	type ChannelInfo = ParachainSystem;
	type VersionWrapper = PolkadotXcm;
	// Enqueue XCMP messages from siblings for later processing.
	type XcmpQueue = TransformOrigin<MessageQueue, AggregateMessageOrigin, ParaId, ParaIdToSibling>;
	type MaxActiveOutboundChannels = ConstU32<128>;
	// Most on-chain HRMP channels are configured to use 102400 bytes of max message size, so we
	// need to set the page size larger than that until we reduce the channel size on-chain.
	type MaxPageSize = ConstU32<{ 103 * 1024 }>;
	type MaxInboundSuspended = sp_core::ConstU32<1_000>;
	type ControllerOrigin =
		EitherOfDiverse<EnsureRoot<AccountId>, EnsureXcm<IsFellowshipVoice<FellowshipLocation>>>;
	type ControllerOriginConverter = XcmOriginToTransactDispatchOrigin;
	type PriceForSiblingDelivery = PriceForSiblingParachainDelivery;
}

impl cumulus_pallet_xcmp_queue::migration::v5::V5Config for Runtime {
	// This must be the same as the `ChannelInfo` from the `Config`:
	type ChannelList = ParachainSystem;
}

parameter_types! {
	pub const Period: u32 = 6 * HOURS;
	pub const Offset: u32 = 0;
	/// One `NextKeys` entry plus one `KeyOwner` entry per session key.
	pub SessionKeyDeposit: Balance = system_para_deposit(1, SessionKeys::max_encoded_len() as u32)
		.saturating_add(system_para_deposit(
			<SessionKeys as sp_runtime::traits::OpaqueKeys>::key_ids().len() as u32,
			<Runtime as pallet_session::Config>::ValidatorId::max_encoded_len() as u32,
		));
}

impl pallet_session::Config for Runtime {
	type Currency = Balances;
	type KeyDeposit = SessionKeyDeposit;
	type RuntimeEvent = RuntimeEvent;
	type ValidatorId = <Self as frame_system::Config>::AccountId;
	// we don't have stash and controller, thus we don't need the convert as well.
	type ValidatorIdOf = pallet_collator_selection::IdentityCollator;
	type ShouldEndSession = ValidatorCollators;
	type NextSessionRotation = pallet_session::PeriodicSessions<Period, Offset>;
	type SessionManager =
		system_parachains_common::validator_collators::InterleavedSessionManager<Runtime>;
	// Essentially just Aura, but let's be pedantic.
	type SessionHandler = <SessionKeys as sp_runtime::traits::OpaqueKeys>::KeyTypeIdProviders;
	type Keys = SessionKeys;
	type WeightInfo = weights::pallet_session::WeightInfo<Runtime>;
	type DisablingStrategy = ();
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
	// `StakingAdmin` pluralistic body.
	pub const StakingAdminBodyId: BodyId = BodyId::Defense;
}

/// We allow root and the `StakingAdmin` to execute privileged collator selection operations.
pub type CollatorSelectionUpdateOrigin = EitherOfDiverse<
	EnsureRoot<AccountId>,
	EitherOfDiverse<
		// Allow StakingAdmin from OpenGov on RC
		EnsureXcm<IsVoiceOfBody<RelayChainLocation, StakingAdminBodyId>>,
		// Allow StakingAdmin from OpenGov on AH (local)
		StakingAdmin,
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
		Period,
	>;
	type ValidatorId = <Self as frame_system::Config>::AccountId;
	type ValidatorIdOf = pallet_collator_selection::IdentityCollator;
	type ValidatorRegistration = Session;
	type WeightInfo = weights::pallet_collator_selection::WeightInfo<Runtime>;
}

parameter_types! {
	pub MaxEntriesPerReport: u32 = MAX_VALIDATOR_SET
		+ <<Runtime as pallet_collator_selection::Config>::MaxInvulnerables as Get<u32>>::get()
		+ <<Runtime as pallet_collator_selection::Config>::MaxCandidates as Get<u32>>::get()
		+ LEFT_AUTHORS_BUFFER;
	// No validators collate while no cap is stored.
	pub const DefaultMaxCollators: pallet_validator_collators::CollatorDraw =
		pallet_validator_collators::CollatorDraw::None;
}

impl pallet_validator_collators::Config for Runtime {
	type SetOrigin = frame_system::EnsureNever<AccountId>;
	type UpdateOrigin = CollatorSelectionUpdateOrigin;
	type ValidatorRegistration = Session;
	type MaxValidators = staking::MaxValidatorSet;
	type MaxEntriesPerReport = MaxEntriesPerReport;
	type PeriodicSession = pallet_session::PeriodicSessions<Period, Offset>;
	type BlockReporter = staking::CreditBlocksLocally;
	type DefaultMaxCollators = DefaultMaxCollators;
	type DefaultReportPeriod = ConstU32<{ 10 * MINUTES * BLOCK_PROCESSING_VELOCITY }>;
	type UnixTime = Timestamp;
	type DefaultExpectedEraDuration = ConstU64<EXPECTED_ERA_DURATION_MILLIS>;
	type DefaultReportMargin = ConstU64<300_000>;
	type MaxReportMargin = ConstU64<1_800_000>;
	type WeightInfo = weights::pallet_validator_collators::WeightInfo<Runtime>;
}

impl pallet_validator_set_announcer::Config for Runtime {
	type Sender = staking::ValidatorSetToSystemChains;
	type Destinations = ValidatorCollatorChains;
	type WeightInfo = weights::pallet_validator_set_announcer::WeightInfo<Runtime>;
}

parameter_types! {
	pub const MaxBlocksPerEntry: u32 =
		(2 * EXPECTED_ERA_DURATION_MILLIS / PARA_MILLISECS_PER_BLOCK) as u32;
	/// The sibling chains that report their authored blocks here.
	pub ValidatorCollatorChains: Vec<ParaId> = vec![
		polkadot_runtime_constants::system_parachain::PEOPLE_ID.into(),
		polkadot_runtime_constants::system_parachain::BULLETIN_ID.into(),
	];
}

impl pallet_staking_async_points_converter::Config for Runtime {
	type Source = ParaId;
	type ReportOrigin = staking::EnsureReportingSiblings<ValidatorCollatorChains>;
	type PointsOrigin = CollatorSelectionUpdateOrigin;
	type RewardPoints = Staking;
	// Room for a chain's blocks to earn as many era points as the relay chain, with an era's total
	// far below `u32::MAX`.
	type MaxPointsPerService = ConstU32<10_000>;
	type MaxBlocksPerEntry = MaxBlocksPerEntry;
	type WeightInfo = weights::pallet_staking_async_points_converter::WeightInfo<Runtime>;
}

impl pallet_asset_conversion_tx_payment::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type AssetId = Location;
	type OnChargeAssetTransaction = pallet_asset_conversion_tx_payment::SwapAssetAdapter<
		DotLocation,
		NativeAndAssets,
		AssetConversion,
		ResolveAssetTo<staking::DapStagingAccount, NativeAndAssets>,
	>;
	type WeightInfo = weights::pallet_asset_conversion_tx_payment::WeightInfo<Self>;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = AssetConversionTxHelper;
}

parameter_types! {
	pub const UniquesCollectionDeposit: Balance = 10 * UNITS; // 10 UNIT deposit to create uniques class
	pub const UniquesItemDeposit: Balance = UNITS / 100; // 1 / 100 UNIT deposit to create uniques instance
	pub const UniquesMetadataDepositBase: Balance = system_para_deposit(1, 129);
	pub const UniquesAttributeDepositBase: Balance = system_para_deposit(1, 0);
	pub const UniquesDepositPerByte: Balance = system_para_deposit(0, 1);
}

impl pallet_uniques::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type CollectionId = u32;
	type ItemId = u32;
	type Currency = Balances;
	type ForceOrigin = AssetsForceOrigin;
	type CollectionDeposit = UniquesCollectionDeposit;
	type ItemDeposit = UniquesItemDeposit;
	type MetadataDepositBase = UniquesMetadataDepositBase;
	type AttributeDepositBase = UniquesAttributeDepositBase;
	type DepositPerByte = UniquesDepositPerByte;
	type StringLimit = ConstU32<128>;
	type KeyLimit = ConstU32<32>; // Max 32 bytes per key
	type ValueLimit = ConstU32<64>; // Max 64 bytes per value
	type WeightInfo = weights::pallet_uniques::WeightInfo<Runtime>;
	#[cfg(feature = "runtime-benchmarks")]
	type Helper = ();
	type CreateOrigin = AsEnsureOriginWithArg<EnsureSigned<AccountId>>;
	type Locker = ();
}

parameter_types! {
	pub NftsPalletFeatures: PalletFeatures = PalletFeatures::all_enabled();
	pub const NftsMaxDeadlineDuration: BlockNumber = 12 * 30 * RC_DAYS;
	// re-use the Uniques deposits
	pub const NftsCollectionDeposit: Balance = system_para_deposit(1, 130);
	pub const NftsItemDeposit: Balance = system_para_deposit(1, 164) / 40;
	pub const NftsMetadataDepositBase: Balance = system_para_deposit(1, 129) / 10;
	pub const NftsAttributeDepositBase: Balance = system_para_deposit(1, 0) / 10;
	pub const NftsDepositPerByte: Balance = system_para_deposit(0, 1);
}

impl pallet_nfts::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type CollectionId = u32;
	type ItemId = u32;
	type Currency = Balances;
	type CreateOrigin = AsEnsureOriginWithArg<EnsureSigned<AccountId>>;
	type ForceOrigin = AssetsForceOrigin;
	type Locker = ();
	type CollectionDeposit = NftsCollectionDeposit;
	type ItemDeposit = NftsItemDeposit;
	type MetadataDepositBase = NftsMetadataDepositBase;
	type AttributeDepositBase = NftsAttributeDepositBase;
	type DepositPerByte = NftsDepositPerByte;
	type StringLimit = ConstU32<256>;
	type KeyLimit = ConstU32<64>;
	type ValueLimit = ConstU32<256>;
	type ApprovalsLimit = ConstU32<20>;
	type ItemAttributesApprovalsLimit = ConstU32<30>;
	type MaxTips = ConstU32<10>;
	type MaxDeadlineDuration = NftsMaxDeadlineDuration;
	type MaxAttributesPerCall = ConstU32<10>;
	type Features = NftsPalletFeatures;
	type OffchainSignature = Signature;
	type OffchainPublic = <Signature as Verify>::Signer;
	type WeightInfo = weights::pallet_nfts::WeightInfo<Runtime>;
	#[cfg(feature = "runtime-benchmarks")]
	type Helper = ();
	type BlockNumberProvider = RelaychainDataProvider<Runtime>;
}

/// XCM router instance to BridgeHub with bridging capabilities for `Kusama` global
/// consensus with dynamic fees and back-pressure.
pub type ToKusamaXcmRouterInstance = pallet_xcm_bridge_hub_router::Instance1;
impl pallet_xcm_bridge_hub_router::Config<ToKusamaXcmRouterInstance> for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type WeightInfo = weights::pallet_xcm_bridge_hub_router::WeightInfo<Runtime>;

	type UniversalLocation = xcm_config::UniversalLocation;
	type BridgedNetworkId = xcm_config::bridging::to_kusama::KusamaNetwork;
	type Bridges = xcm_config::bridging::NetworkExportTable;
	type DestinationVersion = PolkadotXcm;

	type SiblingBridgeHubLocation = xcm_config::bridging::SiblingBridgeHub;
	type BridgeHubOrigin =
		EitherOfDiverse<EnsureRoot<AccountId>, EnsureXcm<Equals<Self::SiblingBridgeHubLocation>>>;
	type ToBridgeHubSender = XcmpQueue;

	type ByteFee = xcm_config::bridging::XcmBridgeHubRouterByteFee;
	type FeeAsset = xcm_config::bridging::XcmBridgeHubRouterFeeAssetId;
	type LocalXcmChannelManager =
		cumulus_pallet_xcmp_queue::bridging::InAndOutXcmpChannelStatusProvider<Runtime>;
	type UnpaidExport = frame_support::traits::ConstBool<true>;
}

pub type PoolAssetsInstance = pallet_assets::Instance3;
impl pallet_assets::Config<PoolAssetsInstance> for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Balance = Balance;
	type RemoveItemsLimit = ConstU32<1000>;
	type AssetId = u32;
	type AssetIdParameter = u32;
	type Currency = Balances;
	type CreateOrigin = NeverEnsureOrigin<AccountId>;
	type ForceOrigin = AssetsForceOrigin;
	type AssetDeposit = ConstU128<0>;
	type AssetAccountDeposit = AssetAccountDeposit;
	type MetadataDepositBase = ConstU128<0>;
	type MetadataDepositPerByte = ConstU128<0>;
	type ApprovalDeposit = ExistentialDeposit;
	type StringLimit = ConstU32<50>;
	type Freezer = ();
	type Holder = ();
	type Extra = ();
	type CallbackHandle = Erc20TransferLogsCallback<
		Runtime,
		InlineIdConfig<{ POOL_ASSETS_PRECOMPILE }>,
		PoolAssetsInstance,
	>;
	type AssetIdAllocator = ();
	type WeightInfo = weights::pallet_assets_pool::WeightInfo<Runtime>;
	type ReserveData = ();
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = ();
}

/// Union fungibles implementation for `Assets`` and `ForeignAssets`.
pub type LocalAndForeignAssets = fungibles::UnionOf<
	Assets,
	ForeignAssets,
	LocalFromLeft<
		AssetIdForTrustBackedAssetsConvert<TrustBackedAssetsPalletLocation, Location>,
		AssetIdForTrustBackedAssets,
		Location,
	>,
	Location,
	AccountId,
>;

/// Union fungibles implementation for [`LocalAndForeignAssets`] and `Balances`.
pub type NativeAndAssets = fungible::UnionOf<
	Balances,
	LocalAndForeignAssets,
	TargetFromLeft<DotLocation, Location>,
	Location,
	AccountId,
>;

parameter_types! {
	pub const AssetConversionPalletId: PalletId = PalletId(*b"py/ascon");
	pub const LiquidityWithdrawalFee: Permill = Permill::from_percent(0);
	pub LpFee: Permill = Permill::from_rational(3u32, 1_000u32);
	/// Upper bound for per-pool swap fees set by `AdminOrigin` (polkadot-sdk#12369).
	pub MaxSwapFee: Permill = Permill::from_percent(2);
	// Storage deposit for pool setup within asset conversion pallet
	// and pool's lp token creation within assets pallet.
	pub const PoolSetupFee: Balance = system_para_deposit(1, 4) + AssetDeposit::get();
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
		DotLocation,
		AccountId,
		Self::AssetKind,
		PoolIdToAccountId,
	>;
	type PoolAssetId = u32;
	type PoolAssets = PoolAssets;
	type PoolSetupFee = PoolSetupFee;
	type PoolSetupFeeAsset = DotLocation;
	type PoolSetupFeeTarget = ResolveAssetTo<staking::DapStagingAccount, Self::Assets>;
	type LiquidityWithdrawalFee = LiquidityWithdrawalFee;
	type LPFee = LpFee;
	type AdminOrigin = AssetsForceOrigin;
	type MaxSwapFee = MaxSwapFee;
	type PalletId = AssetConversionPalletId;
	type MaxSwapPathLength = ConstU32<3>;
	type MintMinLiquidity = ConstU128<100>;
	type WeightInfo = weights::pallet_asset_conversion::WeightInfo<Runtime>;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = assets_common::benchmarks::AssetPairFactory<
		DotLocation,
		parachain_info::Pallet<Runtime>,
		xcm_config::TrustBackedAssetsPalletIndex,
		Self::AssetKind,
	>;
}

// PSM configuration for Asset Hub Polkadot.
parameter_types! {
	/// Fixed deposit held for a permissionless PSM created via `create_psm`.
	pub const PsmCreationDeposit: Balance = 100 * UNITS;
	pub PsmHoldReason: RuntimeHoldReason =
		RuntimeHoldReason::Psm(pallet_psm::HoldReason::CreationDeposit);
	pub const NoPsmDepositor: Option<AccountId> = None;
	/// PalletId for deriving the PSM system account.
	pub const PsmPalletId: PalletId = PalletId(*b"py/pegsm");
}

type PsmAssets = psm::UnionOf<
	Assets,
	ForeignAssets,
	LocalFromLeft<
		AssetIdForTrustBackedAssetsConvert<TrustBackedAssetsPalletLocation, Location>,
		AssetIdForTrustBackedAssets,
		Location,
	>,
	Location,
	AccountId,
>;

type PsmCreateOrigin = EitherOf<
	pallet_psm::EnsureAssetOwner<Runtime>,
	EnsureRootWithSuccess<AccountId, NoPsmDepositor>,
>;

#[cfg(feature = "runtime-benchmarks")]
pub struct PsmBenchmarkHelper;
#[cfg(feature = "runtime-benchmarks")]
impl pallet_psm::BenchmarkHelper<Location, AccountId> for PsmBenchmarkHelper {
	fn get_asset_id(asset_index: u32) -> Location {
		Location::new(0, [PalletInstance(50), GeneralIndex(asset_index.into())])
	}

	fn create_asset(asset_id: Location, owner: &AccountId, decimals: u8) {
		use frame_support::traits::fungibles::{
			metadata::Mutate as MetadataMutate, Create, Inspect,
		};
		if !<PsmAssets as Inspect<AccountId>>::asset_exists(asset_id.clone()) {
			let _ =
				<PsmAssets as Create<AccountId>>::create(asset_id.clone(), owner.clone(), true, 1);
		}
		let _ = Balances::force_set_balance(
			RuntimeOrigin::root(),
			owner.clone().into(),
			10u128.pow(18),
		);
		let _ = <PsmAssets as MetadataMutate<AccountId>>::set(
			asset_id,
			owner,
			b"Benchmark".to_vec(),
			b"BNC".to_vec(),
			decimals,
		);
	}
}

impl pallet_psm::Config for Runtime {
	type Fungibles = PsmAssets;
	type Consideration = HoldConsideration<
		AccountId,
		Balances,
		PsmHoldReason,
		ConstantStoragePrice<PsmCreationDeposit, Balance>,
	>;
	type CreateOrigin = PsmCreateOrigin;
	type RuntimeOrigin = RuntimeOrigin;
	type PalletsOrigin = OriginCaller;
	type AssetId = Location;
	type WeightInfo = weights::pallet_psm::WeightInfo<Runtime>;
	type PalletId = PsmPalletId;
	type MaxExternals = ConstU32<5>;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = PsmBenchmarkHelper;
}

parameter_types! {
	pub const PreimageBaseDeposit: Balance = system_para_deposit(2, 64);
	pub const PreimageByteDeposit: Balance = system_para_deposit(0, 1);
	pub const PreimageHoldReason: RuntimeHoldReason =
		RuntimeHoldReason::Preimage(pallet_preimage::HoldReason::Preimage);
}

impl pallet_preimage::Config for Runtime {
	type WeightInfo = weights::pallet_preimage::WeightInfo<Runtime>;
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type ManagerOrigin = EnsureRoot<AccountId>;
	type Consideration = HoldConsideration<
		AccountId,
		Balances,
		PreimageHoldReason,
		LinearStoragePrice<PreimageBaseDeposit, PreimageByteDeposit, Balance>,
	>;
}

parameter_types! {
	pub ZeroWeight: Weight = Weight::zero();
	pub const NoPreimagePostponement: Option<u32> = Some(10);
}

/// Used the compare the privilege of an origin inside the scheduler.
pub struct OriginPrivilegeCmp;

impl PrivilegeCmp<OriginCaller> for OriginPrivilegeCmp {
	fn cmp_privilege(left: &OriginCaller, right: &OriginCaller) -> Option<Ordering> {
		if left == right {
			return Some(Ordering::Equal);
		}

		match (left, right) {
			// Root is greater than anything.
			(OriginCaller::system(frame_system::RawOrigin::Root), _) => Some(Ordering::Greater),
			// For every other origin we don't care, as they are not used for `ScheduleOrigin`.
			_ => None,
		}
	}
}

impl pallet_scheduler::Config for Runtime {
	type RuntimeOrigin = RuntimeOrigin;
	type RuntimeEvent = RuntimeEvent;
	type PalletsOrigin = OriginCaller;
	type RuntimeCall = RuntimeCall;
	type MaximumWeight = dynamic_params::scheduler::MaximumWeight;
	// Also allow Treasurer to schedule recurring payments.
	type ScheduleOrigin = EitherOf<EnsureRoot<AccountId>, Treasurer>;
	type MaxScheduledPerBlock = dynamic_params::scheduler::MaxScheduledPerBlock;
	type WeightInfo = weights::pallet_scheduler::WeightInfo<Runtime>;
	type OriginPrivilegeCmp = OriginPrivilegeCmp;
	type Preimages = Preimage;
	type BlockNumberProvider = RelaychainDataProvider<Runtime>;
}

pub struct DynamicParameterOrigin;
impl frame_support::traits::EnsureOriginWithArg<RuntimeOrigin, RuntimeParametersKey>
	for DynamicParameterOrigin
{
	type Success = ();

	fn try_origin(
		origin: RuntimeOrigin,
		key: &RuntimeParametersKey,
	) -> Result<Self::Success, RuntimeOrigin> {
		use crate::RuntimeParametersKey::*;

		match key {
			StakingElection(_) =>
				EitherOf::<EnsureRoot<AccountId>, StakingAdmin>::ensure_origin(origin.clone()),
			Individuality(_) => EitherOfDiverse::<
				individuality::RootOrWhitelist,
				TechnicalMaintenance,
			>::ensure_origin(origin.clone())
			.map(|_| ()),
			ValidatorCollation(_) =>
				CollatorSelectionUpdateOrigin::ensure_origin(origin.clone()).map(|_| ()),
			// Root only. Otherwise a track could make its own pauses longer, or its cooldown
			// shorter.
			RuntimeParametersKey::KillSwitch(_) =>
				<EnsureRoot<AccountId> as EnsureOrigin<_>>::ensure_origin(origin.clone())
					.map(|_| ()),
			// technical params, can be controlled by the fellowship voice.
			Scheduler(_) | MessageQueue(_) => EitherOfDiverse::<
				EnsureRoot<AccountId>,
				EnsureXcm<IsFellowshipVoice<FellowshipLocation>>,
			>::ensure_origin(origin.clone())
			.map(|_success| ()),
		}
		.map_err(|_| origin)
	}

	#[cfg(feature = "runtime-benchmarks")]
	fn try_successful_origin(_key: &RuntimeParametersKey) -> Result<RuntimeOrigin, ()> {
		// Provide the origin for the parameter returned by `Default`:
		Ok(RuntimeOrigin::root())
	}
}

impl pallet_parameters::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type RuntimeParameters = RuntimeParameters;
	type AdminOrigin = DynamicParameterOrigin;
	type WeightInfo = weights::pallet_parameters::WeightInfo<Runtime>;
}

/// Dynamic params that can be adjusted at runtime.
#[dynamic_params(RuntimeParameters, pallet_parameters::Parameters::<Runtime>)]
pub mod dynamic_params {
	use super::*;
	/// Parameters used to `election-provider-multi-block` and friends.
	#[dynamic_pallet_params]
	#[codec(index = 0)]
	pub mod staking_election {
		/// Signed phase duration for election-provider-multi-block.
		#[codec(index = 0)]
		pub static SignedPhase: BlockNumber = 30 * MINUTES;
		/// Maximum signed submissions allowed for election-provider-multi-block.
		#[codec(index = 1)]
		pub static MaxSignedSubmissions: u32 = 16;
		/// Unsigned phase duration for election-provider-multi-block.
		#[codec(index = 2)]
		pub static UnsignedPhase: BlockNumber = 15 * MINUTES;
		/// Miner pages for unsigned phase.
		#[codec(index = 3)]
		pub static MinerPages: u32 = 4;
		/// Maximum electing voters.
		#[codec(index = 4)]
		pub static MaxElectingVoters: u32 = 22_500;
		/// Target snapshot per block for validators.
		///
		/// Safety note: This increases the weight of `on_initialize_into_snapshot_msp` weight.
		///
		/// Should always be equal to `staking.maxValidatorsCount`.
		#[codec(index = 5)]
		pub static TargetSnapshotPerBlock: u32 = 2000;

		/// This is the upper bound on how much we are willing to inflate per era. We also emit a
		/// warning event in case an era is longer than this amount.
		///
		/// Under normal conditions, this upper bound is never needed, and eras would be 24h each
		/// exactly. Yet, since this is the first deployment of pallet-staking-async, there might be
		/// misconfiguration, so we allow up to 12h more in each era.
		#[codec(index = 6)]
		pub static MaxEraDuration: u64 = 36 * (1000 * 60 * 60);
	}

	/// Parameters about the scheduler pallet.
	#[dynamic_pallet_params]
	#[codec(index = 1)]
	pub mod scheduler {
		/// Maximum items scheduled per block.
		#[codec(index = 0)]
		pub static MaxScheduledPerBlock: u32 = 50;

		/// Maximum amount of weight given to execution of scheduled tasks on-init in scheduler
		#[codec(index = 1)]
		pub static MaximumWeight: Weight =
			Perbill::from_percent(80) * RuntimeBlockWeights::get().max_block;
	}

	/// Parameters about the MQ pallet.
	#[dynamic_pallet_params]
	#[codec(index = 2)]
	pub mod message_queue {
		/// Max weight used on-init.
		#[codec(index = 0)]
		pub static MaxOnInitWeight: Option<Weight> =
			Some(Perbill::from_percent(50) * RuntimeBlockWeights::get().max_block);

		/// Max weight used on-idle.
		#[codec(index = 1)]
		pub static MaxOnIdleWeight: Option<Weight> =
			Some(Perbill::from_percent(50) * RuntimeBlockWeights::get().max_block);
	}

	/// Individuality economic and policy parameters.
	#[dynamic_pallet_params]
	#[codec(index = 3)]
	pub mod individuality {
		/// PGAS minted to a proven person for each successful claim.
		#[codec(index = 0)]
		pub static PgasClaimAmount: Balance = 60 * crate::individuality::PgasMinBalance::get();
		/// PGAS claims that can be batched against 1 proof at a time.
		#[codec(index = 1)]
		pub static MaxPgasClaimsPerBatch: u32 = 5;
		/// Maximum PGAS claims per period for a full person.
		#[codec(index = 2)]
		pub static MaxClaimsPerPeriodPerPerson: u32 = 100;
		/// Maximum PGAS claims per period for a lite person.
		#[codec(index = 3)]
		pub static MaxClaimsPerPeriodPerLitePerson: u32 = 50;
		/// Maximum PGAS claim records removed by one cleanup call.
		#[codec(index = 4)]
		pub static MaxPgasClaimRecordCleanupPerCall: u32 = 20;
		/// Seconds for which an alias proof remains valid.
		#[codec(index = 5)]
		pub static AliasProofValidityWindow: u64 = 300;
		// Indices 7, 8 and 9 belonged to the removed `DotnsMaxContractCallWeight`,
		// `DotnsMaxValiditySeconds` and `DotnsMaxFutureSkewSeconds`, which the limits of
		// `indiv-pallet-dotns-gateway` replace. Do not reuse them.
		/// Maximum allowance for anonymous full-person dotNS registration attempts.
		#[codec(index = 10)]
		pub static DotnsPersonRegistrationAllowanceMax: Balance = MILLICENTS;
		/// Per-block recovery for anonymous full-person dotNS registration attempts.
		///
		/// `pallet-origin-restriction` measures recovery against the relay chain block number, so
		/// the formula counts the relay chain's six-second blocks: the allowance recovers once
		/// every thirty minutes.
		#[codec(index = 11)]
		pub static DotnsPersonRegistrationAllowanceRecovery: Balance =
			50 * CENTS / ((30 * RC_MINUTES) as Balance);
		/// Fee charged for creating an alias mapping.
		#[codec(index = 12)]
		pub static AliasFee: Balance = UNITS / 4;
		/// Block interval for the alias-account stale-mapping sweep.
		#[codec(index = 13)]
		pub static StaleAliasSweepInterval: BlockNumber = PARA_HOURS;
		/// Maximum aliases processed by one stale-alias sweep call.
		#[codec(index = 14)]
		pub static MaxStaleAliasBatch: u32 = 32;
	}

	#[dynamic_pallet_params]
	#[codec(index = 4)]
	pub mod validator_collation {
		/// Off, no set is stored or sent.
		#[codec(index = 0)]
		pub static Enabled: bool = false;
	}

	/// How long each kill switch level can pause for, in relay chain blocks. Zero turns a level
	/// off. See [`crate::kill_switch`].
	#[dynamic_pallet_params]
	#[codec(index = 5)]
	pub mod kill_switch {
		/// The Fellowship's bots. Long enough for five fellows to show up.
		#[codec(index = 0)]
		pub static BotPauseDuration: BlockNumber = RC_HOURS;
		/// The Fellowship's first fast track, about 15% of rank 3+.
		#[codec(index = 1)]
		pub static FastPauseDuration: BlockNumber = 12 * RC_HOURS;
		/// The Fellowship's second fast track, about 45% of rank 3+. Long enough to get a
		/// normal Fellowship referendum through.
		#[codec(index = 2)]
		pub static WidePauseDuration: BlockNumber = 2 * RC_DAYS;
		/// The full Fellowship.
		#[codec(index = 3)]
		pub static FellowshipPauseDuration: BlockNumber = 7 * RC_DAYS;
		/// How long a target whose pause ran out can only be paused by a higher level than the
		/// pause reached.
		#[codec(index = 4)]
		pub static Cooldown: BlockNumber = 7 * RC_DAYS;
	}
}

#[cfg(feature = "runtime-benchmarks")]
impl Default for RuntimeParameters {
	fn default() -> Self {
		RuntimeParameters::StakingElection(
			dynamic_params::staking_election::Parameters::SignedPhase(
				dynamic_params::staking_election::SignedPhase,
				Some(30 * MINUTES),
			),
		)
	}
}

parameter_types! {
	pub PalletClaimsPrefix: &'static [u8] = b"Pay DOTs to the Polkadot account:";
}

impl pallet_claims::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type VestingSchedule = Vesting;
	type Prefix = PalletClaimsPrefix;
	/// Only Root can move a claim.
	type MoveClaimOrigin = EnsureRoot<AccountId>;
	type WeightInfo = weights::polkadot_runtime_common_claims::WeightInfo<Runtime>;
}

parameter_types! {
	/// First block of the AHM https://assethub-polkadot.subscan.io/event/10254470-7
	pub MigrationStartBlock: BlockNumberFor<Runtime> = 10_254_470u32;
	/// Last block of the AHM https://assethub-polkadot.subscan.io/event/10259208-1
	pub MigrationEndBlock: BlockNumberFor<Runtime> = 10_259_208u32;
	pub PalletAssetsIndex: usize = <crate::Assets as frame_support::pallet_prelude::PalletInfoAccess>::index();
	// Assets of the Stellaswap account that will be migrated.
	pub RelevantAssets: Vec<Location> = vec![
		// USDT
		Location::new(
			0,
			[
				Junction::PalletInstance(PalletAssetsIndex::get() as u8),
				Junction::GeneralIndex(1984),
			],
		),
		// USDC
		Location::new(
			0,
			[
				Junction::PalletInstance(PalletAssetsIndex::get() as u8),
				Junction::GeneralIndex(1337),
			],
		),
		// DED
		Location::new(
			0,
			[
				Junction::PalletInstance(PalletAssetsIndex::get() as u8),
				Junction::GeneralIndex(30),
			],
		),
		// TSN
		Location::new(
			0,
			[
				Junction::PalletInstance(PalletAssetsIndex::get() as u8),
				Junction::GeneralIndex(1107),
			],
		),
	];
}

impl pallet_ah_ops::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type Fungibles = NativeAndAssets;
	type AssetId = Location;
	type RelevantAssets = RelevantAssets;
	type RcBlockNumberProvider = RelaychainDataProvider<Runtime>;
	type MigrateOrigin =
		EitherOfDiverse<EnsureRoot<AccountId>, EnsureXcm<IsFellowshipVoice<FellowshipLocation>>>;
	type WeightInfo = weights::pallet_ah_ops::WeightInfo<Runtime>;
	type MigrationCompletion = ConstBool<true>;
	type TreasuryPreMigrationAccount = xcm_config::PreMigrationRelayTreasuryPalletAccount;
	type TreasuryPostMigrationAccount = xcm_config::PostMigrationTreasuryAccount;
	type MigrationStartBlock = MigrationStartBlock;
	type MigrationEndBlock = MigrationEndBlock;
}

parameter_types! {
	pub const DepositPerItem: Balance = system_para_deposit(1, 0);
	pub const DepositPerChildTrieItem: Balance = system_para_deposit(1, 0) / 100;
	pub const DepositPerByte: Balance = system_para_deposit(0, 1);
	pub CodeHashLockupDepositPercent: Perbill = Perbill::from_percent(30);
	pub const MaxEthExtrinsicWeight: FixedU128 = FixedU128::from_rational(5, 10);
	/// Fraction of a PGAS-backed storage deposit refunded when the deposit is released. The rest is
	/// burned, so a contract cannot mint free PGAS by churning storage.
	pub const PGasRefundPercent: Perbill = Perbill::from_percent(10);
}

impl pallet_revive::Config for Runtime {
	type Time = Timestamp;
	// Keep this at zero until every eth-rpc serving the chain runs `stable2611` and the upstream
	// change to how buffered logs are charged has landed:
	// https://github.com/polkadot-fellows/runtimes/issues/1391
	type MaxOutsideFrameLogs = ConstU32<0>;
	type Balance = Balance;
	type Currency = Balances;
	type RuntimeEvent = RuntimeEvent;
	type RuntimeCall = RuntimeCall;
	type RuntimeOrigin = RuntimeOrigin;
	type DepositPerItem = DepositPerItem;
	type DepositPerChildTrieItem = DepositPerChildTrieItem;
	type DepositPerByte = DepositPerByte;
	type WeightInfo = weights::pallet_revive::WeightInfo<Runtime>;
	type Precompiles = (
		ERC20<Self, InlineIdConfig<{ TRUST_BACKED_ASSETS_PRECOMPILE }>, TrustBackedAssetsInstance>,
		ERC20<Self, InlineIdConfig<{ POOL_ASSETS_PRECOMPILE }>, PoolAssetsInstance>,
		ERC20<
			Self,
			ForeignIdConfig<{ FOREIGN_ASSETS_PRECOMPILE }, Self, ForeignAssetsInstance>,
			ForeignAssetsInstance,
		>,
		XcmPrecompile<Self>,
		AssetConversionPrecompile<{ ASSET_CONVERSION_PRECOMPILE }, Self>,
		VestingPrecompile<Self>,
		// Lets a contract verify a ring-VRF personhood proof without learning who the person is.
		indiv_precompile_personhood::PersonhoodCheck<Self>,
	);
	type AddressMapper = pallet_revive::AccountId32Mapper<Self>;
	type RuntimeMemory = ConstU32<{ 128 * 1024 * 1024 }>;
	type PVFMemory = ConstU32<{ 512 * 1024 * 1024 }>;
	type UploadOrigin = EnsureSigned<Self::AccountId>;
	type InstantiateOrigin = EnsureSigned<Self::AccountId>;
	type RuntimeHoldReason = RuntimeHoldReason;
	type CodeHashLockupDepositPercent = CodeHashLockupDepositPercent;
	type ChainId = ConstU64<420_420_419>;
	type NativeToEthRatio = ConstU32<100_000_000>; // 10^(18 - 10) Eth is 10^18, Native is 10^10.
	type FindAuthor = <Runtime as pallet_authorship::Config>::FindAuthor;
	type AllowEVMBytecode = ConstBool<true>;
	type FeeInfo = pallet_revive::evm::fees::Info<Address, Signature, EthExtraImpl>;
	// Enable deposit payment in PGas with fallback in native.
	type Deposit = pallet_revive::PGasDeposit<
		Runtime,
		Assets,
		AssetsHolder,
		AssetsFreezer,
		individuality::PgasAssetId,
		PGasRefundPercent,
	>;
	type MaxEthExtrinsicWeight = MaxEthExtrinsicWeight;
	// Must be set to `false` in a live chain
	type DebugEnabled = ConstBool<false>;
	type AutoMap = ConstBool<true>;
	type GasScale = ConstU32<80_000>;
	type OnBurn = Dap;
}

impl pallet_assets_precompiles::ForeignAssetsConfig for Runtime {
	// must match the AssetId type used by the `ForeignAssets` instance
	type ForeignAssetId = <Runtime as pallet_assets::Config<ForeignAssetsInstance>>::AssetId;
	#[cfg(feature = "runtime-benchmarks")]
	type AssetsInstance = ForeignAssetsInstance;
}

impl pallet_assets_precompiles::PermitConfig for Runtime {
	type ChainId = <Runtime as pallet_revive::Config>::ChainId;
	type WeightInfo = weights::pallet_assets_precompiles::WeightInfo<Runtime>;
}

impl pallet_vesting_precompiles::pallet::Config for Runtime {
	type WeightInfo = weights::pallet_vesting_precompiles::WeightInfo<Runtime>;
}

/// Address prefix of the `ERC20` precompile for trust-backed assets (`Assets`).
///
/// The same value configures the precompile and the instance's `Erc20TransferLogsCallback`. The
/// callback derives from it the token address that emits its `Transfer` logs.
pub const TRUST_BACKED_ASSETS_PRECOMPILE: u16 = 0x0120;
/// Address prefix of the `ERC20` precompile for foreign assets (`ForeignAssets`).
///
/// See [`TRUST_BACKED_ASSETS_PRECOMPILE`].
pub const FOREIGN_ASSETS_PRECOMPILE: u16 = 0x0220;
/// Address prefix of the `ERC20` precompile for pool assets (`PoolAssets`).
///
/// See [`TRUST_BACKED_ASSETS_PRECOMPILE`].
pub const POOL_ASSETS_PRECOMPILE: u16 = 0x0320;
/// Precompile address identifier (embedded at bytes [16..18] of the H160 address).
pub const ASSET_CONVERSION_PRECOMPILE: u16 = 0x0420;

impl cumulus_pallet_weight_reclaim::Config for Runtime {
	type WeightInfo = weights::cumulus_pallet_weight_reclaim::WeightInfo<Runtime>;
}

// Create the runtime by composing the FRAME pallets that were previously configured.
construct_runtime!(
	pub enum Runtime
	{
		// System support stuff.
		System: frame_system = 0,
		ParachainSystem: cumulus_pallet_parachain_system = 1,
		// RandomnessCollectiveFlip = 2 removed
		Timestamp: pallet_timestamp = 3,
		ParachainInfo: parachain_info = 4,
		Preimage: pallet_preimage = 5,
		Scheduler: pallet_scheduler = 6,
		Parameters: pallet_parameters = 7,
		WeightReclaim: cumulus_pallet_weight_reclaim = 8,
		MultiBlockMigrations: pallet_migrations = 9,

		// Monetary stuff.
		Balances: pallet_balances = 10,
		TransactionPayment: pallet_transaction_payment = 11,
		AssetTxPayment: pallet_asset_conversion_tx_payment = 13,
		Vesting: pallet_vesting = 14,
		Claims: pallet_claims = 15,
		Dap: pallet_dap = 16,

		// Collator support. the order of these 5 are important and shall not change.
		Authorship: pallet_authorship = 20,
		CollatorSelection: pallet_collator_selection = 21,
		Session: pallet_session = 22,
		Aura: pallet_aura = 23,
		AuraExt: cumulus_pallet_aura_ext = 24,
		ValidatorCollators: pallet_validator_collators = 25,
		ValidatorSetAnnouncer: pallet_validator_set_announcer = 26,
		AuthorityDiscovery: pallet_authority_discovery = 27,
		StakingPointsConverter: pallet_staking_async_points_converter = 28,

		// XCM helpers.
		XcmpQueue: cumulus_pallet_xcmp_queue = 30,
		PolkadotXcm: pallet_xcm = 31,
		CumulusXcm: cumulus_pallet_xcm = 32,
		// DmpQueue: cumulus_pallet_dmp_queue = 33, removed
		ToKusamaXcmRouter: pallet_xcm_bridge_hub_router::<Instance1> = 34,
		MessageQueue: pallet_message_queue = 35,
		SnowbridgeSystemFrontend: snowbridge_pallet_system_frontend = 36,

		// Handy utilities.
		Utility: pallet_utility = 40,
		Multisig: pallet_multisig = 41,
		Proxy: pallet_proxy = 42,
		Indices: pallet_indices = 43,
		VerifySignature: pallet_verify_signature = 44,

		Assets: pallet_assets::<Instance1> = 50,
		Uniques: pallet_uniques = 51,
		Nfts: pallet_nfts = 52,
		ForeignAssets: pallet_assets::<Instance2> = 53,
		PoolAssets: pallet_assets::<Instance3> = 54,
		AssetConversion: pallet_asset_conversion = 55,
		Psm: pallet_psm = 56,
		AssetsFreezer: pallet_assets_freezer::<Instance1> = 57,
		AssetsHolder: pallet_assets_holder::<Instance1> = 58,

		// OpenGov stuff
		Treasury: pallet_treasury = 60,
		ConvictionVoting: pallet_conviction_voting = 61,
		Referenda: pallet_referenda = 62,
		Origins: pallet_custom_origins = 63,
		Whitelist: pallet_whitelist = 64,
		Bounties: pallet_bounties = 65,
		ChildBounties: pallet_child_bounties = 66,
		AssetRate: pallet_asset_rate = 67,
		MultiAssetBounties: pallet_multi_asset_bounties = 68,

		// Staking in the 80s
		NominationPools: pallet_nomination_pools = 80,
		VoterList: pallet_bags_list::<Instance1> = 82,
		DelegatedStaking: pallet_delegated_staking = 83,
		StakingRcClient: pallet_staking_async_rc_client = 84,
		MultiBlockElection: pallet_election_provider_multi_block = 85,
		MultiBlockElectionVerifier: pallet_election_provider_multi_block::verifier = 86,
		MultiBlockElectionUnsigned: pallet_election_provider_multi_block::unsigned = 87,
		MultiBlockElectionSigned: pallet_election_provider_multi_block::signed = 88,
		Staking: pallet_staking_async = 89,

		// Contracts in the 90s
		Revive: pallet_revive = 90,

		AssetsPrecompiles: pallet_assets_precompiles::pallet = 91,
		AssetsPrecompilesPermit: pallet_assets_precompiles::permit::pallet = 92,
		VestingPrecompiles: pallet_vesting_precompiles::pallet = 93,

		// Individuality pallets
		NftClaims: indiv_pallet_nft_claims = 96,
		MembersSubscriber: indiv_pallet_members_subscriber = 97,
		AliasAccounts: indiv_pallet_alias_accounts = 98,
		Pgas: indiv_pallet_pgas = 99,
		DotnsGateway: indiv_pallet_dotns_gateway = 152,
		OriginRestriction: indiv_pallet_origin_restriction = 153,
		NetworkSuffix: indiv_pallet_network_suffix = 154,
		Scarcity: indiv_pallet_scarcity = 155,
		PgasAllowance: pallet_pgas_allowance = 252,

		// Emergency pauses
		TxPause: pallet_tx_pause = 101,
		KillSwitch: pallet_kill_switch = 102,

		// Asset Hub Migration in the 250s
		AhOps: pallet_ah_ops = 254,
	}
);

/// The address format for describing accounts.
pub type Address = sp_runtime::MultiAddress<AccountId, ()>;
/// Block type as expected by this runtime.
pub type Block = generic::Block<Header, UncheckedExtrinsic>;
/// A Block signed with a Justification
pub type SignedBlock = generic::SignedBlock<Block>;
/// BlockId type as expected by this runtime.
pub type BlockId = generic::BlockId<Block>;
/// The `TransactionExtension` pipeline version 0. **Frozen.**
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
		pallet_asset_conversion_tx_payment::ChargeAssetTxPayment<Runtime>,
		pallet_claims::PrevalidateAttests<Runtime>,
		frame_metadata_hash_extension::CheckMetadataHash<Runtime>,
		pallet_revive::evm::tx_extension::SetOrigin<Runtime>,
	),
>;

/// The `TransactionExtension` pipeline version 1. **Frozen** — it shipped in 2.5.0, so signers
/// already build against it.
pub type TxExtensionV1 = cumulus_pallet_weight_reclaim::StorageWeightReclaim<
	Runtime,
	(
		// Origin modifiers.
		(
			(),
			pallet_verify_signature::VerifySignature<Runtime>,
			frame_system::AuthorizeCall<Runtime>,
			indiv_pallet_pgas::AsPgas<Runtime>,
			indiv_pallet_dotns_gateway::AsDotnsGateway<Runtime>,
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
		pallet_pgas_allowance::ChargePGAS<
			Runtime,
			pallet_asset_conversion_tx_payment::ChargeAssetTxPayment<Runtime>,
		>,
		pallet_claims::PrevalidateAttests<Runtime>,
		// Nested only to stay within the 12-element limit of `TransactionExtension`'s tuple impls.
		// A nested tuple encodes exactly like the flattened one.
		(
			frame_metadata_hash_extension::CheckMetadataHash<Runtime>,
			pallet_revive::evm::tx_extension::SetOrigin<Runtime>,
		),
	),
>;

/// The `TransactionExtension` pipeline version 2. Latest.
///
/// Version 1 plus the Scarcity origin modifier.
pub type TxExtensionV2 = cumulus_pallet_weight_reclaim::StorageWeightReclaim<
	Runtime,
	(
		// Origin modifiers.
		(
			pallet_verify_signature::VerifySignature<Runtime>,
			indiv_pallet_scarcity::extension::AsScarcity<Runtime>,
			frame_system::AuthorizeCall<Runtime>,
			indiv_pallet_pgas::AsPgas<Runtime>,
			indiv_pallet_dotns_gateway::AsDotnsGateway<Runtime>,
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
		pallet_pgas_allowance::ChargePGAS<
			Runtime,
			pallet_asset_conversion_tx_payment::ChargeAssetTxPayment<Runtime>,
		>,
		pallet_claims::PrevalidateAttests<Runtime>,
		// Nested only to stay within the 12-element limit of `TransactionExtension`'s tuple impls.
		// A nested tuple encodes exactly like the flattened one.
		(
			frame_metadata_hash_extension::CheckMetadataHash<Runtime>,
			pallet_revive::evm::tx_extension::SetOrigin<Runtime>,
		),
	),
>;

/// The transaction extension pipelines a general transaction may select other than version 0.
pub type TxExtensionOtherVersions =
	MultiVersion<PipelineAtVers<1, TxExtensionV1>, PipelineAtVers<2, TxExtensionV2>>;

/// Default extensions applied to Ethereum transactions.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EthExtraImpl;

impl pallet_revive::evm::runtime::EthExtra for EthExtraImpl {
	type Config = Runtime;
	type ExtensionV0 = TxExtensionV0;
	type ExtensionOtherVersions = TxExtensionOtherVersions;

	fn get_eth_extension(nonce: u32, tip: Balance) -> Self::ExtensionV0 {
		(
			frame_system::AuthorizeCall::<Runtime>::new(),
			frame_system::CheckNonZeroSender::<Runtime>::new(),
			frame_system::CheckSpecVersion::<Runtime>::new(),
			frame_system::CheckTxVersion::<Runtime>::new(),
			frame_system::CheckGenesis::<Runtime>::new(),
			frame_system::CheckMortality::from(generic::Era::Immortal),
			frame_system::CheckNonce::<Runtime>::from(nonce),
			frame_system::CheckWeight::<Runtime>::new(),
			pallet_asset_conversion_tx_payment::ChargeAssetTxPayment::<Runtime>::from(tip, None),
			pallet_claims::PrevalidateAttests::<Runtime>::new(),
			frame_metadata_hash_extension::CheckMetadataHash::<Runtime>::new(false),
			pallet_revive::evm::tx_extension::SetOrigin::<Runtime>::new_from_eth_transaction(),
		)
			.into()
	}
}

/// Unchecked extrinsic type as expected by this runtime.
pub type UncheckedExtrinsic =
	pallet_revive::evm::runtime::UncheckedExtrinsic<Address, Signature, EthExtraImpl>;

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
			frame_system::CheckEra::<Runtime>::from(generic::Era::Immortal),
			frame_system::CheckNonce::<Runtime>::from(0),
			frame_system::CheckWeight::<Runtime>::new(),
			pallet_asset_conversion_tx_payment::ChargeAssetTxPayment::<Runtime>::from(0, None),
			pallet_claims::PrevalidateAttests::<Runtime>::new(),
			frame_metadata_hash_extension::CheckMetadataHash::<Runtime>::new(false),
			pallet_revive::evm::tx_extension::SetOrigin::<Runtime>::default(),
		)
			.into()
	}
}

/// Executive: handles dispatch to the various modules.
pub type Executive = frame_executive::Executive<
	Runtime,
	Block,
	frame_system::ChainContext<Runtime>,
	Runtime,
	AllPalletsWithSystem,
>;

#[cfg(feature = "runtime-benchmarks")]
pub struct AssetConversionTxHelper;

#[cfg(feature = "runtime-benchmarks")]
pub type AssetConversionAssetIdFor<T> = <T as pallet_asset_conversion_tx_payment::Config>::AssetId;

#[cfg(feature = "runtime-benchmarks")]
impl
	pallet_asset_conversion_tx_payment::BenchmarkHelperTrait<
		AccountId,
		AssetConversionAssetIdFor<Runtime>,
		AssetConversionAssetIdFor<Runtime>,
	> for AssetConversionTxHelper
{
	fn create_asset_id_parameter(
		seed: u32,
	) -> (AssetConversionAssetIdFor<Runtime>, AssetConversionAssetIdFor<Runtime>) {
		// Use a different parachain' foreign assets pallet so that the asset is indeed foreign.
		let asset_id = Location::new(
			1,
			[
				Junction::Parachain(3000),
				Junction::PalletInstance(53),
				Junction::GeneralIndex(seed.into()),
			],
		);
		(asset_id.clone(), asset_id)
	}

	fn setup_balances_and_pool(asset_id: AssetConversionAssetIdFor<Runtime>, account: AccountId) {
		use alloc::boxed::Box;
		use frame_support::{assert_ok, traits::fungibles::Mutate};

		assert_ok!(ForeignAssets::force_create(
			RuntimeOrigin::root(),
			asset_id.clone(),
			account.clone().into(), /* owner */
			true,                   /* is_sufficient */
			1,
		));

		let lp_provider = account.clone();
		use frame_support::traits::Currency;
		let _ = Balances::deposit_creating(&lp_provider, u64::MAX.into());
		assert_ok!(ForeignAssets::mint_into(asset_id.clone(), &lp_provider, u64::MAX.into()));

		let token_native = Box::new(DotLocation::get());
		let token_second = Box::new(asset_id);

		assert_ok!(AssetConversion::create_pool(
			RuntimeOrigin::signed(lp_provider.clone()),
			token_native.clone(),
			token_second.clone()
		));

		assert_ok!(AssetConversion::add_liquidity(
			RuntimeOrigin::signed(lp_provider.clone()),
			token_native,
			token_second,
			(u32::MAX / 8).into(), // 1 desired
			u32::MAX.into(),       // 2 desired
			1,                     // 1 min
			1,                     // 2 min
			lp_provider,
		));
	}
}

#[cfg(feature = "runtime-benchmarks")]
type StakingRcClientBench<T> = pallet_staking_async_rc_client::benchmarking::Pallet<T>;

#[cfg(feature = "runtime-benchmarks")]
type NominationPoolsBench<T> = pallet_nomination_pools_benchmarking::Pallet<T>;

#[cfg(feature = "runtime-benchmarks")]
impl pallet_nomination_pools_benchmarking::Config for Runtime {}

#[cfg(feature = "runtime-benchmarks")]
mod benches {
	use super::*;
	use alloc::boxed::Box;
	use frame_support::assert_ok;
	use polkadot_runtime_constants::system_parachain::PeopleParaId;
	use system_parachains_constants::polkadot::locations::PeopleLocation;

	frame_benchmarking::define_benchmarks!(
		[frame_system, SystemBench::<Runtime>]
		[frame_system_extensions, SystemExtensionsBench::<Runtime>]
		[pallet_assets, Local]
		[pallet_assets, Foreign]
		[pallet_assets, Pool]
		[pallet_assets_precompiles, AssetsPrecompiles]
		[pallet_asset_conversion, AssetConversion]
		[pallet_asset_conversion_tx_payment, AssetTxPayment]
		[pallet_psm, Psm]
		[pallet_kill_switch, KillSwitch]
		[pallet_balances, Balances]
		[pallet_indices, Indices]
		[pallet_message_queue, MessageQueue]
		[pallet_migrations, MultiBlockMigrations]
		[pallet_multisig, Multisig]
		[pallet_nfts, Nfts]
		[pallet_nomination_pools, NominationPoolsBench::<Runtime>]
		[pallet_preimage, Preimage]
		[pallet_proxy, Proxy]
		[pallet_scheduler, Scheduler]
		[pallet_parameters, Parameters]
		[indiv_pallet_network_suffix, NetworkSuffix]
		[pallet_session, SessionBench::<Runtime>]
		[pallet_uniques, Uniques]
		[pallet_utility, Utility]
		[pallet_verify_signature, VerifySignature]
		[pallet_vesting, Vesting]
		[pallet_vesting_precompiles, VestingPrecompiles]
		[pallet_timestamp, Timestamp]
		[pallet_treasury, Treasury]
		[pallet_transaction_payment, TransactionPayment]
		[pallet_collator_selection, CollatorSelection]
		[pallet_validator_collators, ValidatorCollators]
		[pallet_validator_set_announcer, ValidatorSetAnnouncer]
		[cumulus_pallet_parachain_system, ParachainSystem]
		[cumulus_pallet_weight_reclaim, WeightReclaim]
		[cumulus_pallet_xcmp_queue, XcmpQueue]
		[pallet_conviction_voting, ConvictionVoting]
		[pallet_referenda, Referenda]
		[pallet_whitelist, Whitelist]
		[pallet_bounties, Bounties]
		[pallet_child_bounties, ChildBounties]
		[pallet_asset_rate, AssetRate]
		[pallet_multi_asset_bounties, MultiAssetBounties]
		[pallet_indices, Indices]
		[polkadot_runtime_common::claims, Claims]
		[pallet_ah_ops, AhOps]
		[pallet_revive, Revive]

		// XCM
		[pallet_xcm, PalletXcmExtrinsicsBenchmark::<Runtime>]
		// Bridges
		[pallet_xcm_bridge_hub_router, ToKusama]
		[snowbridge_pallet_system_frontend, SnowbridgeSystemFrontend]
		// NOTE: Make sure you point to the individual modules below.
		[pallet_xcm_benchmarks::fungible, XcmBalances]
		[pallet_xcm_benchmarks::generic, XcmGeneric]

		// Staking
		[pallet_staking_async, Staking]
		[pallet_staking_async_rc_client, StakingRcClientBench::<Runtime>]
		[pallet_staking_async_points_converter, StakingPointsConverter]
		[pallet_bags_list, VoterList]
		[pallet_dap, Dap]
		// DelegatedStaking has no calls
		[pallet_election_provider_multi_block, MultiBlockElection]
		[pallet_election_provider_multi_block::verifier, MultiBlockElectionVerifier]
		[pallet_election_provider_multi_block::unsigned, MultiBlockElectionUnsigned]
		[pallet_election_provider_multi_block::signed, MultiBlockElectionSigned]

		// Individuality
		[indiv_pallet_alias_accounts, AliasAccounts]
		[indiv_pallet_dotns_gateway, DotnsGateway]
		[indiv_pallet_members_subscriber, MembersSubscriber]
		[indiv_pallet_nft_claims, NftClaims]
		[indiv_pallet_origin_restriction, OriginRestriction]
		[indiv_pallet_pgas, Pgas]
		[indiv_pallet_scarcity, Scarcity]
		[pallet_pgas_allowance, PgasAllowance]
	);

	use frame_benchmarking::BenchmarkError;

	use xcm::latest::prelude::{
		AccountId32, Asset, Assets as XcmAssets, Fungible, Here, InteriorLocation, Junction,
		Location, NetworkId, Parent, ParentThen, Response, XCM_VERSION,
	};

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
			Balances::mint_into(&owner, SessionKeyDeposit::get())
				.expect("mint session key deposit");
			let keys = SessionKeys::generate(&owner.encode(), None);
			(keys.keys, keys.proof.encode())
		}
	}

	use pallet_xcm_benchmarks::asset_instance_from;
	use xcm_config::{DotLocation, MaxAssetsIntoHolding};

	parameter_types! {
		pub ExistentialDepositAsset: Option<Asset> = Some((
			DotLocation::get(),
			ExistentialDeposit::get()
		).into());
		pub const RandomParaId: ParaId = ParaId::new(43211234);
	}

	impl pallet_staking_async_rc_client::benchmarking::Config for Runtime {
		type DeliveryHelper = cumulus_primitives_utility::ToParentDeliveryHelper<
			xcm_config::XcmConfig,
			ExistentialDepositAsset,
			PriceForParentDelivery,
		>;

		fn account_to_location(account: Self::AccountId) -> Location {
			[AccountId32 { network: None, id: account.into() }].into()
		}

		fn generate_session_keys_and_proof(owner: Self::AccountId) -> (Vec<u8>, Vec<u8>) {
			use staking::RelayChainSessionKeys;
			let keys = RelayChainSessionKeys::generate(&owner.encode(), None);
			(keys.keys.encode(), keys.proof.encode())
		}

		fn setup_validator() -> Self::AccountId {
			use frame_benchmarking::account;
			use frame_support::traits::fungible::Mutate;

			let stash: Self::AccountId = account("validator", 0, 0);
			// Must be >= 2 * KeyDeposit (10 DOT) since we bond half.
			let balance = 100 * UNITS;

			let _ = Balances::mint_into(&stash, balance);

			assert_ok!(Staking::bond(
				RuntimeOrigin::signed(stash.clone()),
				balance / 2,
				pallet_staking_async::RewardDestination::Stash
			));
			assert_ok!(Staking::validate(
				RuntimeOrigin::signed(stash.clone()),
				pallet_staking_async::ValidatorPrefs::default()
			));

			stash
		}
	}

	impl pallet_xcm::benchmarking::Config for Runtime {
		type DeliveryHelper = (
			polkadot_runtime_common::xcm_sender::ToParachainDeliveryHelper<
				xcm_config::XcmConfig,
				ExistentialDepositAsset,
				PriceForSiblingParachainDelivery,
				RandomParaId,
				ParachainSystem,
			>,
			polkadot_runtime_common::xcm_sender::ToParachainDeliveryHelper<
				xcm_config::XcmConfig,
				ExistentialDepositAsset,
				PriceForSiblingParachainDelivery,
				PeopleParaId,
				ParachainSystem,
			>,
		);

		fn reachable_dest() -> Option<Location> {
			Some(PeopleLocation::get())
		}

		fn teleportable_asset_and_dest() -> Option<(Asset, Location)> {
			// Relay/native token can be teleported between AH and People.
			Some((
				Asset { fun: Fungible(ExistentialDeposit::get()), id: AssetId(Parent.into()) },
				PeopleLocation::get(),
			))
		}

		fn reserve_transferable_asset_and_dest() -> Option<(Asset, Location)> {
			// We get an account to create USDT and give it enough WND to exist.
			let account = frame_benchmarking::whitelisted_caller();
			assert_ok!(<Balances as fungible::Mutate<_>>::mint_into(
				&account,
				ExistentialDeposit::get() + (1_000 * UNITS)
			));

			// We then create USDT.
			let usdt_id = 1984u32;
			let usdt_location =
				Location::new(0, [PalletInstance(50), GeneralIndex(usdt_id.into())]);
			assert_ok!(Assets::force_create(
				RuntimeOrigin::root(),
				usdt_id.into(),
				account.clone().into(),
				true,
				1
			));

			// And return USDT as the reserve transferable asset.
			Some((
				Asset { fun: Fungible(ExistentialDeposit::get()), id: AssetId(usdt_location) },
				ParentThen(Parachain(RandomParaId::get().into()).into()).into(),
			))
		}

		fn set_up_complex_asset_transfer() -> Option<(XcmAssets, u32, Location, Box<dyn FnOnce()>)>
		{
			// Transfer to People some local AH asset (local-reserve-transfer) while paying
			// fees using teleported native token.
			// (We don't care that Relay doesn't accept incoming unknown AH local asset)
			let dest = PeopleLocation::get();

			let fee_amount = ExistentialDeposit::get();
			let fee_asset: Asset = (Location::parent(), fee_amount).into();

			let who = frame_benchmarking::whitelisted_caller();
			// Give some multiple of the existential deposit
			let balance = fee_amount + ExistentialDeposit::get() * 1000;
			let _ = <Balances as frame_support::traits::Currency<_>>::make_free_balance_be(
				&who, balance,
			);
			// verify initial balance
			assert_eq!(Balances::free_balance(&who), balance);

			// set up local asset
			let asset_amount = 10u128;
			let initial_asset_amount = asset_amount * 10;
			let (asset_id, _, _) = pallet_assets::benchmarking::create_default_minted_asset::<
				Runtime,
				pallet_assets::Instance1,
			>(true, initial_asset_amount);
			let asset_location =
				Location::new(0, [PalletInstance(50), GeneralIndex(u32::from(asset_id).into())]);
			let transfer_asset: Asset = (asset_location, asset_amount).into();

			let assets: XcmAssets = vec![fee_asset.clone(), transfer_asset].into();
			let fee_index = if assets.get(0).unwrap().eq(&fee_asset) { 0 } else { 1 };

			// verify transferred successfully
			let verify = Box::new(move || {
				// verify native balance after transfer, decreased by transferred fee amount
				// (plus transport fees)
				assert!(Balances::free_balance(&who) <= balance - fee_amount);
				// verify asset balance decreased by exactly transferred amount
				assert_eq!(
					Assets::balance(asset_id.into(), &who),
					initial_asset_amount - asset_amount,
				);
			});
			Some((assets, fee_index as u32, dest, verify))
		}

		fn get_asset() -> Asset {
			use frame_support::traits::tokens::fungible;
			let account = frame_benchmarking::whitelisted_caller();
			assert_ok!(<Balances as fungible::Mutate<_>>::mint_into(
				&account,
				<Balances as fungible::Inspect<_>>::minimum_balance(),
			));
			let asset_id = 1984;
			assert_ok!(Assets::force_create(
				RuntimeOrigin::root(),
				asset_id.into(),
				account.into(),
				true,
				1u128,
			));
			let amount = 1_000_000u128;
			let asset_location =
				Location::new(0, [PalletInstance(50), GeneralIndex(asset_id.into())]);
			Asset { id: AssetId(asset_location), fun: Fungible(amount) }
		}

		/// `n` distinct `ForeignAssets`: `Location`-keyed, so the priciest kind to deposit.
		fn get_assets(n: u32) -> XcmAssets {
			// Unfunded: `force_create` touches neither the owner's balance nor its references.
			let owner: AccountId = frame_benchmarking::whitelisted_caller();
			(0..n)
				.map(|index| {
					// Sibling-para location, so this resolves to `ForeignFungiblesTransactor`.
					let asset_location =
						Location::new(1, [Parachain(2000), GeneralIndex(index.into())]);
					// `sufficient`, so depositing needs no native provider reference.
					assert_ok!(ForeignAssets::force_create(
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

	impl pallet_xcm_benchmarks::Config for Runtime {
		type XcmConfig = xcm_config::XcmConfig;
		type AccountIdConverter = xcm_config::LocationToAccountId;
		type DeliveryHelper = polkadot_runtime_common::xcm_sender::ToParachainDeliveryHelper<
			xcm_config::XcmConfig,
			ExistentialDepositAsset,
			PriceForSiblingParachainDelivery,
			PeopleParaId,
			ParachainSystem,
		>;
		fn valid_destination() -> Result<Location, BenchmarkError> {
			Ok(PeopleLocation::get())
		}
		fn worst_case_holding(depositable_count: u32) -> xcm_executor::AssetsInHolding {
			use pallet_xcm_benchmarks::MockCredit;
			// A mix of fungible, non-fungible, and concrete assets.
			let holding_non_fungibles = MaxAssetsIntoHolding::get() / 2 - depositable_count;
			let holding_fungibles = holding_non_fungibles - 2; // -2 for two `iter::once` below
			let fungibles_amount: u128 = 100;

			let mut holding = xcm_executor::AssetsInHolding::new();

			// Add fungible assets with MockCredit
			for i in 0..holding_fungibles {
				holding.fungible.insert(
					AssetId(GeneralIndex(i as u128).into()),
					alloc::boxed::Box::new(MockCredit(fungibles_amount * (i + 1) as u128)),
				);
			}

			// Add two more fungible assets
			holding
				.fungible
				.insert(AssetId(Here.into()), alloc::boxed::Box::new(MockCredit(u128::MAX)));
			holding.fungible.insert(
				AssetId(DotLocation::get()),
				alloc::boxed::Box::new(MockCredit(1_000_000 * UNITS)),
			);

			// Add non-fungible assets
			for i in 0..holding_non_fungibles {
				holding
					.non_fungible
					.insert((AssetId(GeneralIndex(i as u128).into()), asset_instance_from(i)));
			}

			holding
		}
	}

	parameter_types! {
		pub TrustedTeleporter: Option<(Location, Asset)> = Some((
			PeopleLocation::get(),
			Asset { fun: Fungible(UNITS), id: AssetId(DotLocation::get()) },
		));
		// AssetHubPolkadot trusts AssetHubKusama as reserve for KSMs
		pub TrustedReserve: Option<(Location, Asset)> = Some({
			use frame_support::traits::tokens::fungible::{Inspect, Mutate};
			let ksm_id = xcm_config::bridging::to_kusama::KsmLocation::get();
			let ksm = Asset::from((ksm_id.clone(), 1000000000000_u128));
			let reserve = xcm_config::bridging::to_kusama::AssetHubKusama::get();
			let (account, _) = pallet_xcm_benchmarks::account_and_location::<Runtime>(1);
			assert_ok!(<Balances as Mutate<_>>::mint_into(
				&account,
				<Balances as Inspect<_>>::minimum_balance(),
			));
			// register foreign KSMs
			assert_ok!(ForeignAssets::force_create(
				RuntimeOrigin::root(),
				ksm_id.clone(),
				account.clone().into(),
				true,
				1u128,
			));
			let reserves = ForeignAssetReserveData { reserve, teleportable: false };
			// set trusted reserve
			assert_ok!(ForeignAssets::set_reserves(
				RuntimeOrigin::signed(account),
				ksm_id.clone(),
				vec![reserves.clone()].try_into().unwrap(),
			));
			(reserves.reserve, ksm)
		});
	}

	impl pallet_xcm_benchmarks::fungible::Config for Runtime {
		type TransactAsset = Balances;

		type CheckedAccount = xcm_config::TeleportTracking;
		type TrustedTeleporter = TrustedTeleporter;
		type TrustedReserve = TrustedReserve;

		fn get_asset() -> Asset {
			use frame_support::traits::tokens::fungible;
			let (account, _) = pallet_xcm_benchmarks::account_and_location::<Runtime>(1);
			assert_ok!(<Balances as fungible::Mutate<_>>::mint_into(
				&account,
				ExistentialDeposit::get(),
			));
			let asset_id = 1984;
			assert_ok!(Assets::force_create(
				RuntimeOrigin::root(),
				asset_id.into(),
				account.into(),
				true,
				1u128,
			));
			let amount = 1_000_000u128;
			let asset_location =
				Location::new(0, [PalletInstance(50), GeneralIndex(asset_id.into())]);
			Asset { id: AssetId(asset_location), fun: Fungible(amount) }
		}
	}

	impl pallet_xcm_benchmarks::generic::Config for Runtime {
		type TransactAsset = Balances;
		type RuntimeCall = RuntimeCall;

		fn worst_case_response() -> (u64, Response) {
			(0u64, Response::Version(Default::default()))
		}

		fn worst_case_asset_exchange() -> Result<(XcmAssets, XcmAssets), BenchmarkError> {
			let native_asset_location = Location::parent();
			let native_asset_id = AssetId(native_asset_location.clone());
			let (account, _) = pallet_xcm_benchmarks::account_and_location::<Runtime>(1);
			let origin = RuntimeOrigin::signed(account.clone());
			let asset_location = Location::new(1, [Junction::Parachain(2001)]);
			let asset_id = AssetId(asset_location.clone());

			// We set everything up, initial amounts, liquidity pools, liquidity...
			assert_ok!(<Balances as fungible::Mutate<_>>::mint_into(
				&account,
				ExistentialDeposit::get() + (2_000 * UNITS)
			));

			assert_ok!(ForeignAssets::force_create(
				RuntimeOrigin::root(),
				asset_location.clone(),
				account.clone().into(),
				true,
				1,
			));

			assert_ok!(ForeignAssets::mint(
				origin.clone(),
				asset_location.clone(),
				account.clone().into(),
				4_000 * UNITS,
			));

			assert_ok!(AssetConversion::create_pool(
				origin.clone(),
				native_asset_location.clone().into(),
				asset_location.clone().into(),
			));

			// 1 UNIT of the native asset is worth 2 UNITS of the foreign asset.
			assert_ok!(AssetConversion::add_liquidity(
				origin,
				native_asset_location.into(),
				asset_location.into(),
				1_000 * UNITS,
				2_000 * UNITS,
				1,
				1,
				account,
			));

			let give_assets: XcmAssets = (native_asset_id, 500 * UNITS).into();
			let receive_assets: XcmAssets = (asset_id, 660 * UNITS).into();

			Ok((give_assets, receive_assets))
		}

		fn universal_alias() -> Result<(Location, Junction), BenchmarkError> {
			xcm_config::bridging::BridgingBenchmarksHelper::prepare_universal_alias()
				.ok_or(BenchmarkError::Skip)
		}

		fn transact_origin_and_runtime_call() -> Result<(Location, RuntimeCall), BenchmarkError> {
			Ok((
				PeopleLocation::get(),
				frame_system::Call::remark_with_event { remark: vec![] }.into(),
			))
		}

		fn subscribe_origin() -> Result<Location, BenchmarkError> {
			Ok(PeopleLocation::get())
		}

		fn claimable_asset() -> Result<(Location, Location, XcmAssets), BenchmarkError> {
			let origin = PeopleLocation::get();
			let assets: XcmAssets = (AssetId(DotLocation::get()), 1_000 * UNITS).into();
			let ticket = Location { parents: 0, interior: Here };
			Ok((origin, ticket, assets))
		}

		fn worst_case_for_trader() -> Result<(Asset, WeightLimit), BenchmarkError> {
			Ok((
				Asset { id: AssetId(DotLocation::get()), fun: Fungible(1_000 * UNITS) },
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

	use pallet_xcm_bridge_hub_router::benchmarking::Config as XcmBridgeHubRouterConfig;

	impl XcmBridgeHubRouterConfig<ToKusamaXcmRouterInstance> for Runtime {
		fn make_congested() {
			cumulus_pallet_xcmp_queue::bridging::suspend_channel_for_benchmarks::<Runtime>(
				xcm_config::bridging::SiblingBridgeHubParaId::get().into(),
			);
		}

		fn ensure_bridged_target_destination() -> Result<Location, BenchmarkError> {
			ParachainSystem::open_outbound_hrmp_channel_for_benchmarks_or_tests(
				xcm_config::bridging::SiblingBridgeHubParaId::get().into(),
			);
			let bridged_asset_hub = xcm_config::bridging::to_kusama::AssetHubKusama::get();
			PolkadotXcm::force_xcm_version(
				RuntimeOrigin::root(),
				Box::new(bridged_asset_hub.clone()),
				XCM_VERSION,
			)
			.map_err(|e| {
				log::error!(
					"Failed to dispatch `force_xcm_version({:?}, {:?}, {:?})`, error: {:?}",
					RuntimeOrigin::root(),
					bridged_asset_hub,
					XCM_VERSION,
					e
				);
				BenchmarkError::Stop("XcmVersion was not stored!")
			})?;
			Ok(bridged_asset_hub)
		}
	}

	pub use cumulus_pallet_session_benchmarking::Pallet as SessionBench;
	pub use frame_benchmarking::{BenchmarkBatch, BenchmarkList};
	pub use frame_support::traits::{StorageInfoTrait, WhitelistedStorageKeys};
	pub use frame_system_benchmarking::{
		extensions::Pallet as SystemExtensionsBench, Pallet as SystemBench,
	};
	pub use pallet_xcm::benchmarking::Pallet as PalletXcmExtrinsicsBenchmark;
	pub use pallet_xcm_bridge_hub_router::benchmarking::Pallet as XcmBridgeHubRouterBench;
	pub use sp_storage::TrackedStorageKey;

	pub type XcmBalances = pallet_xcm_benchmarks::fungible::Pallet<Runtime>;
	pub type XcmGeneric = pallet_xcm_benchmarks::generic::Pallet<Runtime>;

	pub type Local = pallet_assets::Pallet<Runtime, TrustBackedAssetsInstance>;
	pub type Foreign = pallet_assets::Pallet<Runtime, ForeignAssetsInstance>;
	pub type Pool = pallet_assets::Pallet<Runtime, PoolAssetsInstance>;

	pub type ToKusama = XcmBridgeHubRouterBench<Runtime, ToKusamaXcmRouterInstance>;
}

#[cfg(feature = "runtime-benchmarks")]
use benches::*;

pallet_revive::impl_runtime_apis_plus_revive_traits!(
	Runtime,
	Revive,
	Executive,
	EthExtraImpl,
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

	impl authority_discovery_primitives::AuthorityDiscoveryApi<Block> for Runtime {
		fn authorities() -> Vec<AuthorityDiscoveryId> {
			pallet_authority_discovery::Pallet::<Runtime>::current_authorities().to_vec()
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
			let native_asset = xcm_config::DotLocation::get();
			// We accept the native asset to pay fees.
			let mut acceptable_assets = vec![AssetId(native_asset.clone())];
			// We also accept all assets in a pool with the native token.
			acceptable_assets.extend(
				assets_common::PoolAdapter::<Runtime>::get_assets_in_pool_with(native_asset)
				.map_err(|()| XcmPaymentApiError::VersionedConversionFailed)?
			);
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
			PolkadotXcm::query_delivery_fees::<xcm_config::PoolAssetsExchanger>(destination, message, asset_id)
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

	impl indiv_pallet_scarcity::runtime_api::ScarcityApi<Block> for Runtime {
		fn metadata_batch(
			queries: indiv_pallet_scarcity::runtime_api::MetadataQueries,
		) -> Vec<indiv_pallet_scarcity::runtime_api::MetadataLayers> {
			Scarcity::metadata_batch(queries)
		}
	}

	#[api_version(2)]
	impl indiv_pallet_nft_claims::runtime_api::NftClaimsApi<Block> for Runtime {
		fn preview_mints(
			queries: indiv_pallet_nft_claims::runtime_api::PreviewQueries,
		) -> Vec<indiv_pallet_nft_claims::runtime_api::PreviewOutcome> {
			NftClaims::preview_mints(queries)
		}

		fn credit_statuses(
			queries: indiv_pallet_nft_claims::runtime_api::CreditStatusQueries,
		) -> Vec<indiv_pallet_nft_claims::runtime_api::CreditStatus> {
			NftClaims::credit_statuses(queries)
		}
	}

	impl assets_common::runtime_api::FungiblesApi<
		Block,
		AccountId,
	> for Runtime
	{
		fn query_account_balances(account: AccountId) -> Result<xcm::VersionedAssets, assets_common::runtime_api::FungiblesAccessError> {
			use assets_common::fungible_conversion::{convert, convert_balance};
			Ok([
				// collect pallet_balance
				{
					let balance = Balances::free_balance(account.clone());
					if balance > 0 {
						vec![convert_balance::<DotLocation, Balance>(balance)?]
					} else {
						vec![]
					}
				},
				// collect pallet_assets (TrustBackedAssets)
				convert::<_, _, _, _, TrustBackedAssetsConvertedConcreteId>(
					Assets::account_balances(account.clone())
						.iter()
						.filter(|(_, balance)| balance > &0)
				)?,
				// collect pallet_assets (ForeignAssets)
				convert::<_, _, _, _, ForeignAssetsConvertedConcreteId>(
					ForeignAssets::account_balances(account.clone())
						.iter()
						.filter(|(_, balance)| balance > &0)
				)?,
				// collect pallet_assets (PoolAssets)
				convert::<_, _, _, _, PoolAssetsConvertedConcreteId>(
					PoolAssets::account_balances(account)
					.iter()
					.filter(|(_, balance)| balance > &0)
				)?,
				// collect ... e.g. other tokens
			].concat().into())
		}
	}

	impl cumulus_primitives_core::CollectCollationInfo<Block> for Runtime {
		fn collect_collation_info(header: &<Block as BlockT>::Header) -> cumulus_primitives_core::CollationInfo {
			ParachainSystem::collect_collation_info(header)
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

	impl pallet_rc_migrator::runtime_api::AssetHubMigrationApi<Block, BlockNumber> for Runtime {
		fn migration_start_block() -> BlockNumber {
			<Runtime as pallet_ah_ops::Config>::MigrationStartBlock::get()
		}

		fn migration_end_block() -> BlockNumber {
			<Runtime as pallet_ah_ops::Config>::MigrationEndBlock::get()
		}
	}

	impl pallet_asset_conversion::AssetConversionApi<Block, Balance, Location> for Runtime {
		fn quote_price_exact_tokens_for_tokens(
			asset1: Location,
			asset2: Location,
			amount: Balance,
			include_fee: bool,
		) -> Option<Balance> {
			AssetConversion::quote_price_exact_tokens_for_tokens(
				asset1,
				asset2,
				amount,
				include_fee,
			)
		}

		fn quote_price_tokens_for_exact_tokens(
			asset1: Location,
			asset2: Location,
			amount: Balance,
			include_fee: bool,
		) -> Option<Balance> {
			AssetConversion::quote_price_tokens_for_exact_tokens(
				asset1,
				asset2,
				amount,
				include_fee,
			)
		}

		fn get_reserves(
			asset1: Location,
			asset2: Location,
		) -> Option<(Balance, Balance)> {
			AssetConversion::get_reserves(asset1, asset2).ok()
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

	impl pallet_nomination_pools_runtime_api::NominationPoolsApi<
		Block,
		AccountId,
		Balance,
	> for Runtime {
		fn pending_rewards(member: AccountId) -> Balance {
			NominationPools::api_pending_rewards(member).unwrap_or_default()
		}

		fn points_to_balance(pool_id: PoolId, points: Balance) -> Balance {
			NominationPools::api_points_to_balance(pool_id, points)
		}

		fn balance_to_points(pool_id: PoolId, new_funds: Balance) -> Balance {
			NominationPools::api_balance_to_points(pool_id, new_funds)
		}

		fn pool_pending_slash(pool_id: PoolId) -> Balance {
			NominationPools::api_pool_pending_slash(pool_id)
		}

		fn member_pending_slash(member: AccountId) -> Balance {
			NominationPools::api_member_pending_slash(member)
		}

		fn pool_needs_delegate_migration(pool_id: PoolId) -> bool {
			NominationPools::api_pool_needs_delegate_migration(pool_id)
		}

		fn member_needs_delegate_migration(member: AccountId) -> bool {
			NominationPools::api_member_needs_delegate_migration(member)
		}

		fn member_total_balance(member: AccountId) -> Balance {
			NominationPools::api_member_total_balance(member)
		}

		fn pool_balance(pool_id: PoolId) -> Balance {
			NominationPools::api_pool_balance(pool_id)
		}

		fn pool_accounts(pool_id: PoolId) -> (AccountId, AccountId) {
			NominationPools::api_pool_accounts(pool_id)
		}
	}

	impl pallet_staking_runtime_api::StakingApi<Block, Balance, AccountId> for Runtime {
		fn nominations_quota(balance: Balance) -> u32 {
			Staking::api_nominations_quota(balance)
		}

		fn eras_stakers_page_count(era: sp_staking::EraIndex, account: AccountId) -> sp_staking::Page {
			Staking::api_eras_stakers_page_count(era, account)
		}

		fn pending_rewards(era: sp_staking::EraIndex, account: AccountId) -> bool {
			Staking::api_pending_rewards(era, account)
		}
	}

	impl system_parachains_common::apis::Inflation<Block> for Runtime {
		fn experimental_issuance_prediction_info() -> system_parachains_common::apis::InflationInfo {
			crate::staking::EraPayout::impl_experimental_inflation_info()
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
);

cumulus_pallet_parachain_system::register_validate_block! {
	Runtime = Runtime,
	BlockExecutor = cumulus_pallet_aura_ext::BlockExecutor::<Runtime, Executive>,
}

#[cfg(test)]
mod tests {
	use super::*;
	use frame_support::{assert_noop, hypothetically_ok};
	use sp_runtime::{
		traits::{Dispatchable, Zero},
		DispatchError,
	};
	use sp_weights::WeightToFee as WeightToFeeT;

	type WeightToFee = DotWeightToFee<Runtime>;

	/// Pin transaction extension version 0, and assert that version 1 extends it with the
	/// Individuality origin modifiers and version 2 extends version 1 with the Scarcity one.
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
				"PrevalidateAttests",
				"CheckMetadataHash",
				"EthSetOrigin",
				"StorageWeightReclaim",
			],
		);

		// Versions 1 and 2 must be advertised in the metadata, otherwise no wallet can construct
		// them.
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

		let v1_additions = [
			"UnitTransactionExtension",
			"VerifyMultiSignature",
			"AsPgas",
			"AsDotnsGateway",
			"RestrictOrigins",
		];
		let v1_without_additions: Vec<&str> =
			v1.iter().copied().filter(|id| !v1_additions.contains(id)).collect();
		assert_eq!(v1_without_additions, v0, "version 1 must extend version 0, not reshuffle it");
		for id in v1_additions {
			assert!(v1.contains(&id), "version 1 must carry `{id}`");
		}

		// Version 2 is version 1 plus the Scarcity origin modifier, without the unit extension.
		let v2_without_scarcity: Vec<&str> =
			v2.iter().copied().filter(|id| *id != "AsScarcity").collect();
		let v1_without_unit: Vec<&str> =
			v1.iter().copied().filter(|id| *id != "UnitTransactionExtension").collect();
		assert_eq!(
			v2_without_scarcity, v1_without_unit,
			"version 2 must extend version 1, not reshuffle it"
		);
		assert!(v2.contains(&"AsScarcity"), "version 2 must carry `AsScarcity`");

		// `AsScarcity` must replace the signed origin before anything that reads the signer as an
		// account: a purse key has none, and payment charging it would make purse transfers paid.
		let position = |id: &str| v2.iter().position(|i| *i == id).expect("identifier is present");
		for later in ["CheckNonce", "ChargeAssetTxPayment"] {
			assert!(
				position("AsScarcity") < position(later),
				"`AsScarcity` must precede `{later}`"
			);
		}
	}

	/// We can fit at least 1000 transfers in a block.
	#[test]
	fn sane_block_weight() {
		use pallet_balances::WeightInfo;
		let block = RuntimeBlockWeights::get().max_block;
		let base = RuntimeBlockWeights::get().get(DispatchClass::Normal).base_extrinsic;
		let transfer =
			base + weights::pallet_balances::WeightInfo::<Runtime>::transfer_allow_death();

		let fit = block.checked_div_per_component(&transfer).unwrap_or_default();
		assert!(fit >= 1000, "{fit} should be at least 1000");
	}

	/// The fee for one transfer is at most 1 CENT.
	#[test]
	fn sane_transfer_fee() {
		use pallet_balances::WeightInfo;
		let base = RuntimeBlockWeights::get().get(DispatchClass::Normal).base_extrinsic;
		let transfer =
			base + weights::pallet_balances::WeightInfo::<Runtime>::transfer_allow_death();

		let fee: Balance = WeightToFee::weight_to_fee(&transfer);
		assert!(fee <= CENTS, "{} MILLICENTS should be at most 1000", fee / MILLICENTS);
	}

	/// Weight is being charged for both dimensions.
	#[test]
	fn weight_charged_for_both_components() {
		let fee: Balance = WeightToFee::weight_to_fee(&Weight::from_parts(20_000, 0));
		assert!(!fee.is_zero(), "Charges for ref time");

		let fee: Balance = WeightToFee::weight_to_fee(&Weight::from_parts(0, 20_000));
		assert!(!fee.is_zero(), "Charges for proof size");
	}

	/// Filling up a block by proof size is at most 30 times more expensive than ref time.
	///
	/// This is just a sanity check.
	#[test]
	fn full_block_fee_ratio() {
		let block = RuntimeBlockWeights::get().max_block;
		let time_fee: Balance =
			WeightToFee::weight_to_fee(&Weight::from_parts(block.ref_time(), 0));
		let proof_fee: Balance =
			WeightToFee::weight_to_fee(&Weight::from_parts(0, block.proof_size()));

		let proof_o_time = proof_fee.checked_div(time_fee).unwrap_or_default();
		assert!(proof_o_time <= 30, "{proof_o_time} should be at most 30");
		let time_o_proof = time_fee.checked_div(proof_fee).unwrap_or_default();
		assert!(time_o_proof <= 30, "{time_o_proof} should be at most 30");
	}

	#[test]
	fn test_transasction_byte_fee_is_one_twentieth_of_relay() {
		let relay_tbf = polkadot_runtime_constants::fee::TRANSACTION_BYTE_FEE;
		let parachain_tbf = TransactionByteFee::get();
		assert_eq!(relay_tbf / 20, parachain_tbf);
	}

	#[test]
	fn create_foreign_asset_deposit_is_equal_to_asset_hub_foreign_asset_pallet_deposit() {
		assert_eq!(
			bp_asset_hub_polkadot::CreateForeignAssetDeposit::get(),
			ForeignAssetsAssetDeposit::get()
		);
	}

	#[test]
	fn proxy_type_is_superset_works() {
		// Assets IS supertype of AssetOwner and AssetManager
		assert!(ProxyType::Assets.is_superset(&ProxyType::AssetOwner));
		assert!(ProxyType::Assets.is_superset(&ProxyType::AssetManager));
		// NonTransfer is NOT supertype of Any, Assets, AssetOwner and AssetManager
		assert!(!ProxyType::NonTransfer.is_superset(&ProxyType::Any));
		assert!(!ProxyType::NonTransfer.is_superset(&ProxyType::Assets));
		assert!(!ProxyType::NonTransfer.is_superset(&ProxyType::AssetOwner));
		assert!(!ProxyType::NonTransfer.is_superset(&ProxyType::AssetManager));
		// NonTransfer is supertype of remaining stuff
		assert!(ProxyType::NonTransfer.is_superset(&ProxyType::CancelProxy));
		assert!(ProxyType::NonTransfer.is_superset(&ProxyType::Collator));
		assert!(ProxyType::NonTransfer.is_superset(&ProxyType::Governance));
		assert!(ProxyType::NonTransfer.is_superset(&ProxyType::Staking));
		assert!(ProxyType::NonTransfer.is_superset(&ProxyType::StakingOperator));
		assert!(ProxyType::NonTransfer.is_superset(&ProxyType::NominationPools));
		assert!(ProxyType::NonTransfer.is_superset(&ProxyType::Auction));
		assert!(ProxyType::NonTransfer.is_superset(&ProxyType::ParaRegistration));
		// Staking IS supertype of StakingOperator
		assert!(ProxyType::Staking.is_superset(&ProxyType::StakingOperator));
	}

	/// Every `is_superset` edge must be backed by the call filters, otherwise a proxy can
	/// escalate itself by adding a "subset" proxy that allows more calls.
	#[test]
	fn proxy_type_superset_relation_matches_call_filters() {
		use frame_support::traits::InstanceFilter;
		use sp_runtime::MultiAddress;

		let who = MultiAddress::Id(AccountId::from([0u8; 32]));
		let remark = RuntimeCall::System(frame_system::Call::remark { remark: vec![] });
		let calls = vec![
			remark.clone(),
			RuntimeCall::Balances(pallet_balances::Call::transfer_keep_alive {
				dest: who.clone(),
				value: 1,
			}),
			RuntimeCall::CollatorSelection(pallet_collator_selection::Call::leave_intent {}),
			RuntimeCall::Session(pallet_session::Call::purge_keys {}),
			RuntimeCall::Staking(pallet_staking_async::Call::chill {}),
			RuntimeCall::StakingRcClient(pallet_staking_async_rc_client::Call::purge_keys {
				max_delivery_and_remote_execution_fee: None,
			}),
			RuntimeCall::NominationPools(pallet_nomination_pools::Call::chill { pool_id: 0 }),
			RuntimeCall::Treasury(pallet_treasury::Call::check_status { index: 0 }),
			RuntimeCall::ConvictionVoting(pallet_conviction_voting::Call::remove_vote {
				class: None,
				index: 0,
			}),
			RuntimeCall::Utility(pallet_utility::Call::batch { calls: vec![] }),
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
			RuntimeCall::Assets(TrustBackedAssetsCall::create {
				id: 1.into(),
				admin: who.clone(),
				min_balance: 1,
			}),
			RuntimeCall::Assets(TrustBackedAssetsCall::mint {
				id: 1.into(),
				beneficiary: who,
				amount: 1,
			}),
		];
		let proxy_types = [
			ProxyType::Any,
			ProxyType::NonTransfer,
			ProxyType::CancelProxy,
			ProxyType::Assets,
			ProxyType::AssetOwner,
			ProxyType::AssetManager,
			ProxyType::Collator,
			ProxyType::Governance,
			ProxyType::Staking,
			ProxyType::NominationPools,
			ProxyType::Auction,
			ProxyType::ParaRegistration,
			ProxyType::StakingOperator,
		];

		for sup in &proxy_types {
			for sub in proxy_types.iter().filter(|sub| sup.is_superset(sub)) {
				for call in calls.iter().filter(|call| sub.filter(call)) {
					assert!(
						sup.filter(call),
						"{sup:?} is a superset of {sub:?}, but does not allow {call:?}"
					);
				}
			}
		}
	}

	#[test]
	fn staking_operator_proxy_filter_works() {
		use frame_support::traits::InstanceFilter;

		// StakingOperator ALLOWS these calls:
		// - Staking::validate
		assert!(ProxyType::StakingOperator.filter(&RuntimeCall::Staking(
			pallet_staking_async::Call::validate {
				prefs: pallet_staking_async::ValidatorPrefs::default()
			}
		)));

		// - Staking::chill
		assert!(ProxyType::StakingOperator
			.filter(&RuntimeCall::Staking(pallet_staking_async::Call::chill {})));

		// - Staking::kick
		assert!(ProxyType::StakingOperator
			.filter(&RuntimeCall::Staking(pallet_staking_async::Call::kick { who: vec![] })));

		// - StakingRcClient::set_keys (session key management on Asset Hub)
		assert!(ProxyType::StakingOperator.filter(&RuntimeCall::StakingRcClient(
			pallet_staking_async_rc_client::Call::set_keys {
				keys: Default::default(),
				proof: Default::default(),
				max_delivery_and_remote_execution_fee: None,
			}
		)));

		// - StakingRcClient::purge_keys
		assert!(ProxyType::StakingOperator.filter(&RuntimeCall::StakingRcClient(
			pallet_staking_async_rc_client::Call::purge_keys {
				max_delivery_and_remote_execution_fee: None,
			}
		)));

		// - Utility batching calls
		assert!(ProxyType::StakingOperator
			.filter(&RuntimeCall::Utility(pallet_utility::Call::batch { calls: vec![] })));
		assert!(ProxyType::StakingOperator
			.filter(&RuntimeCall::Utility(pallet_utility::Call::batch_all { calls: vec![] })));
		assert!(ProxyType::StakingOperator
			.filter(&RuntimeCall::Utility(pallet_utility::Call::force_batch { calls: vec![] })));

		// - Session calls: set and purge keys, so the operator can rotate the stash's Asset Hub
		//   collator keys
		assert!(ProxyType::StakingOperator.filter(&RuntimeCall::Session(
			pallet_session::Call::set_keys {
				keys: SessionKeys {
					aura: sp_consensus_aura::ed25519::AuthorityId::from(
						sp_core::ed25519::Public::from_raw([0u8; 32]),
					),
					authority_discovery: AuthorityDiscoveryId::from(
						sp_core::sr25519::Public::from_raw([0u8; 32]),
					),
				},
				proof: vec![],
			}
		)));
		assert!(ProxyType::StakingOperator
			.filter(&RuntimeCall::Session(pallet_session::Call::purge_keys {})));

		// - Utility non-batching calls are disallowed
		assert!(!ProxyType::StakingOperator.filter(&RuntimeCall::Utility(
			pallet_utility::Call::as_derivative {
				index: 0,
				call: Box::new(RuntimeCall::System(frame_system::Call::remark { remark: vec![] })),
			}
		)));
		assert!(!ProxyType::StakingOperator.filter(&RuntimeCall::Utility(
			pallet_utility::Call::dispatch_as {
				as_origin: Box::new(OriginCaller::system(frame_system::RawOrigin::Root)),
				call: Box::new(RuntimeCall::System(frame_system::Call::remark { remark: vec![] })),
			}
		)));
		assert!(!ProxyType::StakingOperator.filter(&RuntimeCall::Utility(
			pallet_utility::Call::with_weight {
				call: Box::new(RuntimeCall::System(frame_system::Call::remark { remark: vec![] })),
				weight: Default::default(),
			}
		)));

		// StakingOperator DISALLOWS these calls:
		// - Staking::bond_extra (cannot add more stake)
		assert!(!ProxyType::StakingOperator.filter(&RuntimeCall::Staking(
			pallet_staking_async::Call::bond_extra { max_additional: 1000 }
		)));

		// - Staking::unbond (cannot remove stake)
		assert!(!ProxyType::StakingOperator
			.filter(&RuntimeCall::Staking(pallet_staking_async::Call::unbond { value: 1000 })));

		// - Staking::rebond (cannot rebond)
		assert!(!ProxyType::StakingOperator
			.filter(&RuntimeCall::Staking(pallet_staking_async::Call::rebond { value: 1000 })));

		// - Staking::withdraw_unbonded (cannot withdraw)
		assert!(!ProxyType::StakingOperator.filter(&RuntimeCall::Staking(
			pallet_staking_async::Call::withdraw_unbonded { num_slashing_spans: 0 }
		)));

		// - Staking::set_payee (cannot redirect rewards)
		assert!(!ProxyType::StakingOperator.filter(&RuntimeCall::Staking(
			pallet_staking_async::Call::update_payee { controller: [0u8; 32].into() }
		)));

		// - Staking::nominate (cannot nominate)
		assert!(!ProxyType::StakingOperator.filter(&RuntimeCall::Staking(
			pallet_staking_async::Call::nominate { targets: vec![] }
		)));

		// - NominationPools calls
		assert!(!ProxyType::StakingOperator.filter(&RuntimeCall::NominationPools(
			pallet_nomination_pools::Call::join { amount: 1000, pool_id: 1 }
		)));

		// - VoterList calls
		assert!(!ProxyType::StakingOperator.filter(&RuntimeCall::VoterList(
			pallet_bags_list::Call::rebag {
				dislocated: sp_runtime::MultiAddress::Id(AccountId::from([0u8; 32])),
			}
		)));

		// Verify Staking proxy allows everything that StakingOperator allows, plus more
		// Staking should allow bond_extra which StakingOperator doesn't
		assert!(ProxyType::Staking.filter(&RuntimeCall::Staking(
			pallet_staking_async::Call::bond_extra { max_additional: 1000 }
		)));

		// Staking should allow nominate which StakingOperator doesn't
		assert!(ProxyType::Staking.filter(&RuntimeCall::Staking(
			pallet_staking_async::Call::nominate { targets: vec![] }
		)));

		// Staking should also allow what StakingOperator allows
		assert!(ProxyType::Staking.filter(&RuntimeCall::Staking(
			pallet_staking_async::Call::validate {
				prefs: pallet_staking_async::ValidatorPrefs::default()
			}
		)));
		assert!(
			ProxyType::Staking.filter(&RuntimeCall::Staking(pallet_staking_async::Call::chill {}))
		);

		// Staking proxy allows StakingRcClient calls
		assert!(ProxyType::Staking.filter(&RuntimeCall::StakingRcClient(
			pallet_staking_async_rc_client::Call::set_keys {
				keys: Default::default(),
				proof: Default::default(),
				max_delivery_and_remote_execution_fee: None,
			}
		)));
		assert!(ProxyType::Staking.filter(&RuntimeCall::StakingRcClient(
			pallet_staking_async_rc_client::Call::purge_keys {
				max_delivery_and_remote_execution_fee: None,
			}
		)));

		// Staking proxy allows Session calls, so it can rotate the collator keys itself
		assert!(ProxyType::Staking.filter(&RuntimeCall::Session(pallet_session::Call::set_keys {
			keys: SessionKeys {
				aura: sp_consensus_aura::ed25519::AuthorityId::from(
					sp_core::ed25519::Public::from_raw([0u8; 32]),
				),
				authority_discovery: AuthorityDiscoveryId::from(
					sp_core::sr25519::Public::from_raw([0u8; 32]),
				),
			},
			proof: vec![],
		})));
		assert!(
			ProxyType::Staking.filter(&RuntimeCall::Session(pallet_session::Call::purge_keys {}))
		);

		// Staking proxy can add/remove StakingOperator proxies
		let delegate = sp_runtime::MultiAddress::Id(AccountId::from([1u8; 32]));
		assert!(ProxyType::Staking.filter(&RuntimeCall::Proxy(pallet_proxy::Call::add_proxy {
			delegate: delegate.clone(),
			proxy_type: ProxyType::StakingOperator,
			delay: 0,
		})));
		assert!(ProxyType::Staking.filter(&RuntimeCall::Proxy(pallet_proxy::Call::remove_proxy {
			delegate: delegate.clone(),
			proxy_type: ProxyType::StakingOperator,
			delay: 0,
		})));

		// But Staking proxy cannot add/remove other proxy types
		assert!(!ProxyType::Staking.filter(&RuntimeCall::Proxy(pallet_proxy::Call::add_proxy {
			delegate,
			proxy_type: ProxyType::Any,
			delay: 0,
		})));
	}

	#[test]
	fn epmb_manage_origin_good() {
		sp_io::TestExternalities::new(Default::default()).execute_with(|| {
			let call: RuntimeCall = pallet_election_provider_multi_block::Call::manage {
				op: pallet_election_provider_multi_block::ManagerOperation::ForceRotateRound
			}.into();

			// unsigned cannot call
			assert_noop!(call.clone().dispatch(RuntimeOrigin::none()), DispatchError::BadOrigin);

			// signed cannot call
			let alice = RuntimeOrigin::signed(AccountId::from([1u8; 32]));
			assert_noop!(call.clone().dispatch(alice), DispatchError::BadOrigin);

			// root could call
			hypothetically_ok!(call.clone().dispatch(RuntimeOrigin::root()));

			// try_successful_origin is feature gated
			#[cfg(feature = "runtime-benchmarks")]
			{
				// manager origin could call
				let manager: RuntimeOrigin = <Runtime as pallet_election_provider_multi_block::Config>::ManagerOrigin::try_successful_origin().unwrap();
				assert_eq!(&manager.caller, &RuntimeOrigin::root().caller, "This is just root and already tested above");
				hypothetically_ok!(call.clone().dispatch(manager));

				// admin origin could call
				let admin: RuntimeOrigin = <Runtime as pallet_election_provider_multi_block::Config>::AdminOrigin::try_successful_origin().unwrap();
				assert_eq!(&admin.caller, &RuntimeOrigin::root().caller, "This is just root and already tested above");
				hypothetically_ok!(call.dispatch(admin));
			}
		});
	}

	#[test]
	fn governance_and_nontransfer_proxy_allow_multi_asset_bounties() {
		use frame_support::traits::InstanceFilter;
		use sp_runtime::MultiAddress;

		let call =
			RuntimeCall::MultiAssetBounties(pallet_multi_asset_bounties::Call::propose_curator {
				parent_bounty_id: 0,
				child_bounty_id: Some(0),
				curator: MultiAddress::Id(AccountId::from([0u8; 32])),
			});

		assert!(
			ProxyType::Governance.filter(&call),
			"Governance proxy must allow MultiAssetBounties::propose_curator",
		);
		assert!(
			ProxyType::NonTransfer.filter(&call),
			"NonTransfer proxy must allow MultiAssetBounties::propose_curator",
		);
	}

	#[test]
	fn call_filter_blocks_reap_stash() {
		let call = RuntimeCall::Staking(pallet_staking_async::Call::reap_stash {
			stash: AccountId::from([0u8; 32]),
			num_slashing_spans: 0,
		});
		assert!(!AllExceptReapStash::contains(&call));
	}

	#[test]
	fn call_filter_permits_other_staking_calls() {
		let bond = RuntimeCall::Staking(pallet_staking_async::Call::bond {
			value: 1_000_000_000_000,
			payee: pallet_staking_async::RewardDestination::Stash,
		});
		let validate = RuntimeCall::Staking(pallet_staking_async::Call::validate {
			prefs: pallet_staking_async::ValidatorPrefs::default(),
		});
		let chill = RuntimeCall::Staking(pallet_staking_async::Call::chill {});
		let chill_other = RuntimeCall::Staking(pallet_staking_async::Call::chill_other {
			stash: AccountId::from([0u8; 32]),
		});

		assert!(AllExceptReapStash::contains(&bond));
		assert!(AllExceptReapStash::contains(&validate));
		assert!(AllExceptReapStash::contains(&chill));
		assert!(AllExceptReapStash::contains(&chill_other));
	}

	/// The nomination-pools `with_era` bound (`MaxUnbondingPools`) must stay pinned at its
	/// historical maximum (32) across the `AreNominatorsSlashable` fast-unbond flip. Otherwise
	/// oversized historical sub-pools would become undecodable, destroying per-era unbonding
	/// accounting on the next `unbond`. After the flip, the merge window
	/// (`MaxUnbondingPools - nominator_bonding_duration`) widens from 4 to 30 eras.
	#[test]
	fn nomination_pools_bound_survives_nominator_unslashable_flip() {
		use sp_staking::StakingInterface;

		sp_io::TestExternalities::new(Default::default()).execute_with(|| {
			let max_unbonding_pools =
				|| <Runtime as pallet_nomination_pools::Config>::MaxUnbondingPools::get();
			let merge_window = || {
				max_unbonding_pools() - <Staking as StakingInterface>::nominator_bonding_duration()
			};

			// Pre-flip: nominators slashable, so the nominator bonding duration is the full
			// `BondingDuration`. Set explicitly rather than relying on the storage default so the
			// test pins both flag states itself.
			pallet_staking_async::AreNominatorsSlashable::<Runtime>::put(true);
			assert_eq!(<Staking as StakingInterface>::nominator_bonding_duration(), 28);
			assert_eq!(max_unbonding_pools(), 32);
			assert_eq!(merge_window(), 4);

			// The flip: nominators become non-slashable, so the nominator bonding duration drops to
			// `NominatorFastUnbondDuration` (2). The bound must not move.
			pallet_staking_async::AreNominatorsSlashable::<Runtime>::put(false);
			assert_eq!(<Staking as StakingInterface>::nominator_bonding_duration(), 2);
			assert_eq!(max_unbonding_pools(), 32);
			assert_eq!(merge_window(), 30);
		});
	}

	#[test]
	fn technical_maintenance_sets_individuality_parameters() {
		use dynamic_params::individuality::*;
		use frame_support::traits::EnsureOriginWithArg;
		use pallet_custom_origins::Origin::{
			StakingAdmin, TechnicalMaintenance, WhitelistedCaller,
		};

		let keys = [
			RuntimeParametersKey::Individuality(PgasClaimAmount.into()),
			RuntimeParametersKey::Individuality(MaxClaimsPerPeriodPerPerson.into()),
			RuntimeParametersKey::Individuality(MaxClaimsPerPeriodPerLitePerson.into()),
			RuntimeParametersKey::Individuality(MaxPgasClaimRecordCleanupPerCall.into()),
			RuntimeParametersKey::Individuality(AliasProofValidityWindow.into()),
			RuntimeParametersKey::Individuality(DotnsPersonRegistrationAllowanceMax.into()),
			RuntimeParametersKey::Individuality(DotnsPersonRegistrationAllowanceRecovery.into()),
			RuntimeParametersKey::Individuality(AliasFee.into()),
			RuntimeParametersKey::Individuality(StaleAliasSweepInterval.into()),
			RuntimeParametersKey::Individuality(MaxStaleAliasBatch.into()),
		];

		for key in &keys {
			for origin in
				[RuntimeOrigin::root(), WhitelistedCaller.into(), TechnicalMaintenance.into()]
			{
				assert!(DynamicParameterOrigin::try_origin(origin, key).is_ok());
			}
			// A governance origin the router accepts for another module.
			assert!(DynamicParameterOrigin::try_origin(StakingAdmin.into(), key).is_err());
		}
	}

	#[test]
	fn technical_maintenance_sets_dotns_gateway_limits() {
		use frame_support::{assert_noop, assert_ok};
		use indiv_pallet_dotns_gateway::Limits;
		use pallet_custom_origins::Origin::{
			StakingAdmin, TechnicalMaintenance, WhitelistedCaller,
		};
		use sp_runtime::DispatchError::BadOrigin;

		sp_io::TestExternalities::new(Default::default()).execute_with(|| {
			let default_limits = individuality::DotnsDefaultLimits::get();
			let max_limits = individuality::DotnsMaxLimits::get();
			assert_eq!(Limits::<Runtime>::get(), default_limits);
			assert_ne!(default_limits, max_limits);

			for origin in
				[RuntimeOrigin::root(), WhitelistedCaller.into(), TechnicalMaintenance.into()]
			{
				Limits::<Runtime>::kill();
				assert_ok!(DotnsGateway::set_limits(origin, max_limits.clone()));
				assert_eq!(Limits::<Runtime>::get(), max_limits);
			}

			// A governance origin that manages another module.
			assert_noop!(DotnsGateway::set_limits(StakingAdmin.into(), default_limits), BadOrigin);

			// Only Root changes the calls that the maintainer account can make.
			let dest = sp_core::H160::repeat_byte(1);
			let selector = [1, 2, 3, 4];
			for origin in [WhitelistedCaller.into(), TechnicalMaintenance.into()] {
				assert_noop!(
					DotnsGateway::allow_maintainer_call(origin, dest, selector),
					BadOrigin
				);
			}
			assert_ok!(DotnsGateway::allow_maintainer_call(RuntimeOrigin::root(), dest, selector));
		});
	}

	#[test]
	fn only_root_or_fellowship_sets_scheduler_and_message_queue_parameters() {
		use dynamic_params::{message_queue::*, scheduler::*};
		use frame_support::traits::EnsureOriginWithArg;
		use pallet_custom_origins::Origin::{StakingAdmin, WhitelistedCaller};
		use xcm::latest::prelude::*;

		let keys = [
			RuntimeParametersKey::Scheduler(MaxScheduledPerBlock.into()),
			RuntimeParametersKey::Scheduler(MaximumWeight.into()),
			RuntimeParametersKey::MessageQueue(MaxOnInitWeight.into()),
			RuntimeParametersKey::MessageQueue(MaxOnIdleWeight.into()),
		];
		let fellowship_voice = FellowshipLocation::get()
			.pushed_with_interior(Plurality { id: BodyId::Technical, part: BodyPart::Voice })
			.unwrap();

		for key in &keys {
			for origin in
				[RuntimeOrigin::root(), pallet_xcm::Origin::Xcm(fellowship_voice.clone()).into()]
			{
				assert!(DynamicParameterOrigin::try_origin(origin, key).is_ok());
			}
			for origin in [WhitelistedCaller.into(), StakingAdmin.into()] {
				assert!(DynamicParameterOrigin::try_origin(origin, key).is_err());
			}
		}
	}
}
