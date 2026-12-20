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

//! # Asset Hub Kusama Runtime
//!
//! Asset Hub Kusama, formerly known as "Statemine", is the canary network for its Polkadot cousin.

#![cfg_attr(not(feature = "std"), no_std)]
#![recursion_limit = "512"]

// Make the WASM binary available.
#[cfg(feature = "std")]
include!(concat!(env!("OUT_DIR"), "/wasm_binary.rs"));

#[cfg(all(not(feature = "kusama-ahm"), feature = "on-chain-release-build"))]
compile_error!("Asset Hub migration requires the `kusama-ahm` feature");

extern crate alloc;

pub mod genesis_config_presets;
pub mod governance;
pub mod migrations;
pub mod staking;
pub mod treasury;
mod weights;
pub mod xcm_config;

use alloc::{borrow::Cow, vec, vec::Vec};
use assets_common::{
	foreign_creators::ForeignCreators,
	local_and_foreign_assets::{ForeignAssetReserveData, LocalFromLeft, TargetFromLeft},
	matching::FromSiblingParachain,
	AssetIdForTrustBackedAssetsConvert,
};
use authority_discovery_primitives::AuthorityId as AuthorityDiscoveryId;
use codec::{Decode, DecodeWithMemTracking, Encode, MaxEncodedLen};
use core::cmp::Ordering;
use cumulus_pallet_parachain_system::{RelayNumberMonotonicallyIncreases, RelaychainDataProvider};
use cumulus_primitives_core::{AggregateMessageOrigin, ParaId};
use frame_support::{
	construct_runtime,
	dispatch::DispatchClass,
	dynamic_params::{dynamic_pallet_params, dynamic_params},
	genesis_builder_helper::{build_state, get_preset},
	migrations::ForceUnstuckOnFailedMigration,
	ord_parameter_types, parameter_types,
	traits::{
		fungible::{self, HoldConsideration},
		fungibles,
		tokens::imbalance::{ResolveAssetTo, ResolveTo},
		AsEnsureOriginWithArg, ConstBool, ConstU128, ConstU32, ConstU64, ConstU8, EitherOf,
		EitherOfDiverse, EnsureOrigin, EnsureOriginWithArg, Equals, Everything, InstanceFilter,
		LinearStoragePrice, PrivilegeCmp, TransformOrigin, WithdrawReasons,
	},
	weights::{ConstantMultiplier, Weight},
	BoundedVec, PalletId,
};
use frame_system::{
	limits::{BlockLength, BlockWeights},
	pallet_prelude::BlockNumberFor,
	EnsureNone, EnsureRoot, EnsureSigned, EnsureSignedBy,
};
use governance::{pallet_custom_origins, FellowshipAdmin, GeneralAdmin, StakingAdmin, Treasurer};
use kusama_runtime_constants::time::{DAYS as RC_DAYS, HOURS as RC_HOURS, MINUTES as RC_MINUTES};
use pallet_asset_conversion_precompiles::AssetConversion as AssetConversionPrecompile;
use pallet_assets_precompiles::{
	Erc20TransferLogsCallback, ForeignAssetId, ForeignIdConfig, InlineIdConfig, ERC20,
};
use pallet_nfts::PalletFeatures;
use pallet_nomination_pools::PoolId;
use pallet_proxy::ProxyDefinition;
use pallet_vesting_precompiles::Vesting as VestingPrecompile;
use pallet_xcm::{EnsureXcm, IsVoiceOfBody};
use pallet_xcm_precompiles::XcmPrecompile;
use parachains_common::{
	message_queue::*, AccountId, AssetIdForTrustBackedAssets, AuraId, Balance, BlockNumber, Hash,
	Header, Nonce, Signature,
};
use polkadot_core_primitives::AccountIndex;
use polkadot_runtime_common::{claims as pallet_claims, BlockHashCount, SlowAdjustingFeeUpdate};
use sp_api::impl_runtime_apis;
use sp_core::{crypto::KeyTypeId, OpaqueMetadata};
#[cfg(any(feature = "std", test))]
pub use sp_runtime::BuildStorage;
use sp_runtime::{
	generic, impl_opaque_keys,
	traits::{
		AccountIdConversion, AccountIdLookup, BlakeTwo256, Block as BlockT, Convert, ConvertInto,
		Get, Verify,
	},
	transaction_validity::{TransactionSource, TransactionValidity},
	ApplyExtrinsicResult, Debug, FixedU128, Perbill, Permill, Perquintill,
};
use sp_version::RuntimeVersion;
use system_parachains_constants::{
	async_backing::{
		AVERAGE_ON_INITIALIZE_RATIO, HOURS, MAXIMUM_BLOCK_WEIGHT, NORMAL_DISPATCH_RATIO,
	},
	kusama::{
		consensus::{
			elastic_scaling::{
				BLOCK_PROCESSING_VELOCITY, RELAY_PARENT_OFFSET, UNINCLUDED_SEGMENT_CAPACITY,
			},
			MAX_AURA_AUTHORITIES, RELAY_CHAIN_SLOT_DURATION_MILLIS,
		},
		currency::*,
		fee::WeightToFee as KsmWeightToFee,
		fellowship::IsFellowshipVoice,
	},
};
use weights::{BlockExecutionWeight, ExtrinsicBaseWeight, InMemoryDbWeight};
use xcm::{
	latest::prelude::*, Version as XcmVersion, VersionedAsset, VersionedAssetId, VersionedAssets,
	VersionedLocation, VersionedXcm,
};
use xcm_config::{
	ForeignAssetsConvertedConcreteId, KsmLocation, LocationToAccountId,
	PoolAssetsConvertedConcreteId, RelayChainLocation, StakingPot,
	TrustBackedAssetsConvertedConcreteId, TrustBackedAssetsPalletLocation,
};
use xcm_runtime_apis::{
	dry_run::{CallDryRunEffects, Error as XcmDryRunApiError, XcmDryRunEffects},
	fees::Error as XcmPaymentApiError,
};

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
	// Note: "statemine" is the legacy name for this chain. It has been renamed to
	// "asset-hub-kusama". Many wallets/tools depend on the `spec_name`, so it remains "statemine"
	// for the time being. Wallets/tools should update to treat "asset-hub-kusama" equally.
	spec_name: Cow::Borrowed("statemine"),
	impl_name: Cow::Borrowed("statemine"),
	authoring_version: 1,
	spec_version: 2_007_002,
	impl_version: 0,
	apis: RUNTIME_API_VERSIONS,
	transaction_version: 15,
	system_version: 1,
};

/// Asset Hub Kusama uses a 24s Aura slot duration.
pub const SLOT_DURATION: u64 = 24_000;

parameter_types! {
	pub const Version: RuntimeVersion = VERSION;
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
	pub const SS58Prefix: u8 = 2;
}

impl pallet_authority_discovery::Config for Runtime {
	type MaxAuthorities = ConstU32<MAX_AURA_AUTHORITIES>;
}

// Configure FRAME pallets to include in runtime.
impl frame_system::Config for Runtime {
	type BaseCallFilter = Everything;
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
	type MaxConsumers = ConstU32<256>;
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
	type EventHandler = (CollatorSelection,);
}

parameter_types! {
	// This comes from system_parachains_constants::kusama::currency and is the ED for all system
	// parachains. For Asset Hub in particular, we set it to 1/10th of the amount.
	pub const ExistentialDeposit: Balance = SYSTEM_PARA_EXISTENTIAL_DEPOSIT / 10;
}

impl pallet_balances::Config for Runtime {
	type MaxLocks = ConstU32<50>;
	/// The type for recording an account's balance.
	type Balance = Balance;
	/// The ubiquitous event type.
	type RuntimeEvent = RuntimeEvent;
	type DustRemoval = ();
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
	pub const TransactionByteFee: Balance = system_parachains_constants::kusama::fee::TRANSACTION_BYTE_FEE;
}

impl pallet_transaction_payment::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type OnChargeTransaction =
		pallet_transaction_payment::FungibleAdapter<Balances, ResolveTo<StakingPot, Balances>>;
	// The two generic parameters of `BlockRatioFee` define a rational number that defines the
	// ref_time to fee mapping. The numbers chosen here are exactly the same as the one from the
	// `WeightToFeePolynomial` that was used before:
	// - The numerator is `currency::CENTS` = 1_000_000_000_000 / 30 / 100 = 333_333_333
	// - The denominator is `100 * Balance::from(ExtrinsicBaseWeight::get().ref_time())`
	//   - which is 100 * 1_000 * 108_157 = 10_815_700_000
	type WeightToFee = KsmWeightToFee<Self>;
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
	type Freezer = ();
	type Holder = ();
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

ord_parameter_types! {
	pub const AssetConversionOrigin: sp_runtime::AccountId32 =
		AccountIdConversion::<sp_runtime::AccountId32>::into_account_truncating(&AssetConversionPalletId::get());
}

pub type PoolAssetsInstance = pallet_assets::Instance3;
impl pallet_assets::Config<PoolAssetsInstance> for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Balance = Balance;
	type RemoveItemsLimit = ConstU32<1000>;
	type AssetId = u32;
	type AssetIdParameter = u32;
	type Currency = Balances;
	type CreateOrigin =
		AsEnsureOriginWithArg<EnsureSignedBy<AssetConversionOrigin, sp_runtime::AccountId32>>;
	type ForceOrigin = AssetsForceOrigin;
	// Deposits are zero because creation/admin is limited to Asset Conversion pallet.
	type AssetDeposit = ConstU128<0>;
	type AssetAccountDeposit = AssetAccountDeposit;
	type MetadataDepositBase = ConstU128<0>;
	type MetadataDepositPerByte = ConstU128<0>;
	type ApprovalDeposit = ExistentialDeposit;
	type StringLimit = ConstU32<50>;
	type Freezer = ();
	type Holder = ();
	type Extra = ();
	type WeightInfo = weights::pallet_assets_pool::WeightInfo<Runtime>;
	type CallbackHandle = Erc20TransferLogsCallback<
		Runtime,
		InlineIdConfig<{ POOL_ASSETS_PRECOMPILE }>,
		PoolAssetsInstance,
	>;
	type AssetIdAllocator = ();
	type ReserveData = ();
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = ();
}

/// Union fungibles implementation for `Assets` and `ForeignAssets`.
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
	TargetFromLeft<KsmLocation, Location>,
	Location,
	AccountId,
>;

pub type PoolIdToAccountId =
	pallet_asset_conversion::AccountIdConverterNoSeed<(Location, Location)>;

impl pallet_asset_conversion::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Balance = Balance;
	type HigherPrecisionBalance = sp_core::U256;
	type AssetKind = Location;
	type Assets = NativeAndAssets;
	type PoolId = (Self::AssetKind, Self::AssetKind);
	type PoolLocator = pallet_asset_conversion::WithFirstAsset<
		KsmLocation,
		AccountId,
		Self::AssetKind,
		PoolIdToAccountId,
	>;
	type PoolAssetId = u32;
	type PoolAssets = PoolAssets;
	type PoolSetupFee = PoolSetupFee;
	type PoolSetupFeeAsset = KsmLocation;
	type PoolSetupFeeTarget = ResolveAssetTo<xcm_config::TreasuryAccount, Self::Assets>;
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
		KsmLocation,
		parachain_info::Pallet<Runtime>,
		xcm_config::TrustBackedAssetsPalletIndex,
		Location,
	>;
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
			xcm_config::bridging::to_polkadot::PolkadotOrEthereumAssetFromAssetHubPolkadot,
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
	pub const DepositBase: Balance = system_para_deposit(1, 88);
	// Additional storage item size of 32 bytes.
	pub const DepositFactor: Balance = system_para_deposit(0, 32);
	pub const MaxSignatories: u32 = 100;
}

impl pallet_multisig::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type RuntimeCall = RuntimeCall;
	type Currency = Balances;
	type DepositBase = DepositBase;
	type DepositFactor = DepositFactor;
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
	PartialEq,
	Ord,
	PartialOrd,
	Encode,
	Decode,
	DecodeWithMemTracking,
	Debug,
	MaxEncodedLen,
	scale_info::TypeInfo,
	Default,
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
	/// Society pallet.
	Society,
	/// System remarks.
	Spokesperson,
	/// Operator proxy for validators. Can perform operational tasks: validating, chilling,
	/// kicking, and managing session keys. Cannot bond/unbond funds, change reward
	/// destinations, or nominate.
	///
	/// Contains `Staking` (validate, chill, kick), `StakingRcClient` (set_keys, purge_keys),
	/// and `Utility` batching calls (batch, batch_all, force_batch).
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

macro_rules! nft_fractionalization_calls {
	() => {
		pallet_nft_fractionalization::Call::fractionalize { .. } |
			pallet_nft_fractionalization::Call::unify { .. }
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

macro_rules! society_calls {
	() => {
		pallet_society::Call::bid { .. } |
			pallet_society::Call::unbid { .. } |
			pallet_society::Call::vouch { .. } |
			pallet_society::Call::unvouch { .. } |
			pallet_society::Call::vote { .. } |
			pallet_society::Call::defender_vote { .. } |
			pallet_society::Call::payout { .. } |
			pallet_society::Call::waive_repay { .. } |
			pallet_society::Call::found_society { .. } |
			pallet_society::Call::dissolve { .. } |
			pallet_society::Call::judge_suspended_member { .. } |
			pallet_society::Call::set_parameters { .. } |
			pallet_society::Call::punish_skeptic { .. } |
			pallet_society::Call::claim_membership { .. } |
			pallet_society::Call::bestow_membership { .. } |
			pallet_society::Call::kick_candidate { .. } |
			pallet_society::Call::resign_candidacy { .. } |
			pallet_society::Call::drop_candidate { .. } |
			pallet_society::Call::cleanup_candidacy { .. } |
			pallet_society::Call::cleanup_challenge { .. } |
			pallet_society::Call::poke_deposit { .. } |
			pallet_society::Call::kick_member { .. }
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
			ProxyType::NonTransfer => matches!(
				c,
				RuntimeCall::System(frame_system_calls!()) |
				// Not on AH RuntimeCall::Babe(..) |
				RuntimeCall::Timestamp(timestamp_calls!()) |
				RuntimeCall::CollatorSelection(collator_selection_calls!()) |
				RuntimeCall::Indices(pallet_indices::Call::claim {..}) |
				RuntimeCall::Indices(pallet_indices::Call::free {..}) |
				RuntimeCall::Indices(pallet_indices::Call::freeze {..}) |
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
				// Not on AH RuntimeCall::FellowshipCollective(..) |
				// Not on AH RuntimeCall::FellowshipReferenda(..) |
				RuntimeCall::Whitelist(whitelist_calls!()) |
				RuntimeCall::Claims(claims_calls!()) |
				RuntimeCall::Utility(utility_calls!()) |
				RuntimeCall::Society(society_calls!()) |
				RuntimeCall::Recovery(pallet_recovery::Call::set_friend_groups {..}) |
				RuntimeCall::Recovery(pallet_recovery::Call::initiate_attempt {..}) |
				RuntimeCall::Recovery(pallet_recovery::Call::approve_attempt {..}) |
				RuntimeCall::Recovery(pallet_recovery::Call::finish_attempt {..}) |
				RuntimeCall::Recovery(pallet_recovery::Call::cancel_attempt {..}) |
				RuntimeCall::Recovery(pallet_recovery::Call::slash_attempt {..}) |
				// Specifically omitting Recovery `create_recovery`, `initiate_recovery`
				RuntimeCall::Vesting(pallet_vesting::Call::vest {..}) |
				RuntimeCall::Vesting(pallet_vesting::Call::vest_other {..}) |
				// Specifically omitting Vesting `vested_transfer`, and `force_vested_transfer`
				RuntimeCall::Scheduler(scheduler_calls!()) |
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
					// OpenGov calls
					RuntimeCall::ConvictionVoting(conviction_voting_calls!()) |
					RuntimeCall::Referenda(referenda_calls!()) |
					// Not on AH RuntimeCall::FellowshipCollective(..) |
					// Not on AH RuntimeCall::FellowshipReferenda(..) |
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
				) | RuntimeCall::Utility(pallet_utility::Call::batch { .. }) |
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
			ProxyType::Auction => false, // Only for remote proxy
			ProxyType::Society => matches!(c, RuntimeCall::Society(society_calls!())),
			ProxyType::Spokesperson => matches!(
				c,
				RuntimeCall::System(frame_system::Call::remark { .. }) |
					RuntimeCall::System(frame_system::Call::remark_with_event { .. })
			),
			ProxyType::ParaRegistration => false, // Only for remote proxy
			// AH specific proxy types that are not on the Relay:
			ProxyType::Assets => {
				matches!(
					c,
					RuntimeCall::Assets(assets_calls!()) |
						RuntimeCall::Utility(utility_calls!()) |
						RuntimeCall::Multisig(multisig_calls!()) |
						RuntimeCall::NftFractionalization(nft_fractionalization_calls!()) |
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
				ProxyType::ParaRegistration |
				ProxyType::Society |
				ProxyType::Spokesperson,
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
	type OnSystemEvent = RemoteProxyRelayChain;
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
	type MessageProcessor =
		pallet_message_queue::mock_helpers::NoopMessageProcessor<AggregateMessageOrigin>;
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
	// Fellows pluralistic body.
	pub const FellowsBodyId: BodyId = BodyId::Technical;
	/// The asset ID for the asset that we use to pay for message delivery fees.
	pub FeeAssetId: AssetId = AssetId(KsmLocation::get());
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
	type ControllerOrigin = EitherOfDiverse<EnsureRoot<AccountId>, EnsureXcm<IsFellowshipVoice>>;
	type ControllerOriginConverter = xcm_config::XcmOriginToTransactDispatchOrigin;
	type WeightInfo = weights::cumulus_pallet_xcmp_queue::WeightInfo<Runtime>;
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
	type ShouldEndSession = pallet_session::PeriodicSessions<Period, Offset>;
	type NextSessionRotation = pallet_session::PeriodicSessions<Period, Offset>;
	type SessionManager = CollatorSelection;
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

parameter_types! {
	pub const PotId: PalletId = PalletId(*b"PotStake");
	pub const SessionLength: BlockNumber = 6 * HOURS;
	// StakingAdmin pluralistic body.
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

impl pallet_collator_selection::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type UpdateOrigin = CollatorSelectionUpdateOrigin;
	type PotId = PotId;
	type MaxCandidates = ConstU32<100>;
	type MinEligibleCollators = ConstU32<4>;
	type MaxInvulnerables = ConstU32<20>;
	// should be a multiple of session or things will get inconsistent
	type KickThreshold = Period;
	type ValidatorId = <Self as frame_system::Config>::AccountId;
	type ValidatorIdOf = pallet_collator_selection::IdentityCollator;
	type ValidatorRegistration = Session;
	type WeightInfo = weights::pallet_collator_selection::WeightInfo<Runtime>;
}

impl pallet_asset_conversion_tx_payment::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type AssetId = Location;
	type OnChargeAssetTransaction = pallet_asset_conversion_tx_payment::SwapAssetAdapter<
		KsmLocation,
		NativeAndAssets,
		AssetConversion,
		ResolveAssetTo<StakingPot, NativeAndAssets>,
	>;
	type WeightInfo = weights::pallet_asset_conversion_tx_payment::WeightInfo<Self>;

	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = AssetConversionTxHelper;
}

parameter_types! {
	pub const UniquesCollectionDeposit: Balance = UNITS / 10; // 1 / 10 UNIT deposit to create a collection
	pub const UniquesItemDeposit: Balance = UNITS / 1_000; // 1 / 1000 UNIT deposit to mint an item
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
	type KeyLimit = ConstU32<32>;
	type ValueLimit = ConstU32<64>;
	type WeightInfo = weights::pallet_uniques::WeightInfo<Runtime>;
	#[cfg(feature = "runtime-benchmarks")]
	type Helper = ();
	type CreateOrigin = AsEnsureOriginWithArg<EnsureSigned<AccountId>>;
	type Locker = ();
}

parameter_types! {
	pub const NftFractionalizationPalletId: PalletId = PalletId(*b"fraction");
	pub NewAssetSymbol: BoundedVec<u8, AssetsStringLimit> = (*b"FRAC").to_vec().try_into().unwrap();
	pub NewAssetName: BoundedVec<u8, AssetsStringLimit> = (*b"Frac").to_vec().try_into().unwrap();
}

impl pallet_nft_fractionalization::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Deposit = AssetDeposit;
	type Currency = Balances;
	type NewAssetSymbol = NewAssetSymbol;
	type NewAssetName = NewAssetName;
	type StringLimit = AssetsStringLimit;
	type NftCollectionId = <Self as pallet_nfts::Config>::CollectionId;
	type NftId = <Self as pallet_nfts::Config>::ItemId;
	type AssetBalance = <Self as pallet_balances::Config>::Balance;
	type AssetId = <Self as pallet_assets::Config<TrustBackedAssetsInstance>>::AssetId;
	type Assets = Assets;
	type Nfts = Nfts;
	type PalletId = NftFractionalizationPalletId;
	type WeightInfo = weights::pallet_nft_fractionalization::WeightInfo<Runtime>;
	type RuntimeHoldReason = RuntimeHoldReason;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = ();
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

/// XCM router instance to BridgeHub with bridging capabilities for `Polkadot` global
/// consensus with dynamic fees and back-pressure.
pub type ToPolkadotXcmRouterInstance = pallet_xcm_bridge_hub_router::Instance1;
impl pallet_xcm_bridge_hub_router::Config<ToPolkadotXcmRouterInstance> for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type WeightInfo = weights::pallet_xcm_bridge_hub_router::WeightInfo<Runtime>;

	type UniversalLocation = xcm_config::UniversalLocation;
	type BridgedNetworkId = xcm_config::bridging::to_polkadot::PolkadotNetwork;
	type Bridges = xcm_config::bridging::NetworkExportTable;
	type DestinationVersion = PolkadotXcm;

	type SiblingBridgeHubLocation = xcm_config::bridging::SiblingBridgeHub;
	type BridgeHubOrigin =
		EitherOfDiverse<EnsureRoot<AccountId>, EnsureXcm<Equals<Self::SiblingBridgeHubLocation>>>;
	type ToBridgeHubSender = XcmpQueue;

	type ByteFee = xcm_config::bridging::XcmBridgeHubRouterByteFee;
	type FeeAsset = xcm_config::bridging::XcmBridgeHubRouterFeeAssetId;
	type UnpaidExport = frame_support::traits::ConstBool<true>;
	type LocalXcmChannelManager =
		cumulus_pallet_xcmp_queue::bridging::InAndOutXcmpChannelStatusProvider<Runtime>;
}

/// Converts from the relay chain proxy type to the local proxy type.
pub struct RelayChainToLocalProxyTypeConverter;

impl
	Convert<
		ProxyDefinition<AccountId, kusama_runtime_constants::proxy::ProxyType, BlockNumber>,
		Option<ProxyDefinition<AccountId, ProxyType, BlockNumber>>,
	> for RelayChainToLocalProxyTypeConverter
{
	fn convert(
		a: ProxyDefinition<AccountId, kusama_runtime_constants::proxy::ProxyType, BlockNumber>,
	) -> Option<ProxyDefinition<AccountId, ProxyType, BlockNumber>> {
		let proxy_type = match a.proxy_type {
			kusama_runtime_constants::proxy::ProxyType::Any => ProxyType::Any,
			kusama_runtime_constants::proxy::ProxyType::NonTransfer => ProxyType::NonTransfer,
			kusama_runtime_constants::proxy::ProxyType::CancelProxy => ProxyType::CancelProxy,
			// Proxy types that are not supported on AH.
			kusama_runtime_constants::proxy::ProxyType::Governance |
			kusama_runtime_constants::proxy::ProxyType::Staking |
			kusama_runtime_constants::proxy::ProxyType::Auction |
			kusama_runtime_constants::proxy::ProxyType::Spokesperson |
			kusama_runtime_constants::proxy::ProxyType::NominationPools |
			kusama_runtime_constants::proxy::ProxyType::Society |
			kusama_runtime_constants::proxy::ProxyType::ParaRegistration => return None,
		};

		Some(ProxyDefinition {
			delegate: a.delegate,
			proxy_type,
			// Delays are currently not supported by the remote proxy pallet, but should be
			// converted in the future to the block time used by the local proxy pallet.
			delay: a.delay,
		})
	}
}

impl pallet_remote_proxy::Config for Runtime {
	// The time between creating a proof and using the proof in a transaction.
	type MaxStorageRootsToKeep = ConstU32<{ RC_MINUTES }>;
	type RemoteProxy = kusama_runtime_constants::proxy::RemoteProxyInterface<
		ProxyType,
		RelayChainToLocalProxyTypeConverter,
	>;
	type WeightInfo = weights::pallet_remote_proxy::WeightInfo<Runtime>;
}

parameter_types! {
	pub const DepositPerItem: Balance = system_para_deposit(1, 0);
	pub const DepositPerChildTrieItem: Balance = system_para_deposit(1, 0) / 100;
	pub const DepositPerByte: Balance = system_para_deposit(0, 1);
	pub CodeHashLockupDepositPercent: Perbill = Perbill::from_percent(30);
	pub const MaxEthExtrinsicWeight: FixedU128 = FixedU128::from_rational(5, 10);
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
	);
	type AddressMapper = pallet_revive::AccountId32Mapper<Self>;
	type RuntimeMemory = ConstU32<{ 128 * 1024 * 1024 }>;
	type PVFMemory = ConstU32<{ 512 * 1024 * 1024 }>;
	type UploadOrigin = EnsureSigned<Self::AccountId>;
	type InstantiateOrigin = EnsureSigned<Self::AccountId>;
	type RuntimeHoldReason = RuntimeHoldReason;
	type CodeHashLockupDepositPercent = CodeHashLockupDepositPercent;
	type ChainId = ConstU64<420_420_418>;
	type NativeToEthRatio = ConstU32<1_000_000>; // 10^(18 - 12) Eth is 10^18, Native is 10^12.
	type FindAuthor = <Runtime as pallet_authorship::Config>::FindAuthor;
	type AllowEVMBytecode = ConstBool<true>;
	type FeeInfo = pallet_revive::evm::fees::Info<Address, Signature, EthExtraImpl>;
	type Deposit = ();
	type MaxEthExtrinsicWeight = MaxEthExtrinsicWeight;
	// Must be set to `false` in a live chain
	type DebugEnabled = ConstBool<false>;
	type AutoMap = ConstBool<true>;
	type GasScale = ConstU32<100_000>;
	type OnBurn = ();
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

parameter_types! {
	pub PalletClaimsPrefix: &'static [u8] = b"Pay KSMs to the Kusama account:";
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
	/// https://assethub-kusama.subscan.io/event/11150168-6
	pub MigrationStartBlock: BlockNumberFor<Runtime> = 11_150_168u32;
	/// https://assethub-kusama.subscan.io/event/11151931-7
	pub MigrationEndBlock: BlockNumberFor<Runtime> = 11_151_931u32;
}

impl pallet_ah_ops::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type Fungibles = NativeAndAssets;
	type RcBlockNumberProvider = RelaychainDataProvider<Runtime>;
	type WeightInfo = weights::pallet_ah_ops::WeightInfo<Runtime>;
	type MigrationCompletion = ConstBool<true>;
	type TreasuryPreMigrationAccount = xcm_config::PreMigrationRelayTreasuryPalletAccount;
	type TreasuryPostMigrationAccount = xcm_config::PostMigrationTreasuryAccount;
	type MigrationStartBlock = MigrationStartBlock;
	type MigrationEndBlock = MigrationEndBlock;
	type AssetId = Location;
	type RelevantAssets = ();
	type MigrateOrigin = EnsureNone<AccountId>;
}

parameter_types! {
	pub const RecoverySecurityDeposit: Balance = 500 * CENTS;
	pub const RecoveryDepositBase: Balance = system_para_deposit(1, 0);
	pub const RecoveryByteDeposit: Balance = system_para_deposit(0, 1);
	pub const RecoveryFriendGroupsHoldReason: RuntimeHoldReason =
		RuntimeHoldReason::Recovery(pallet_recovery::HoldReason::FriendGroupsStorage);
	pub const RecoveryAttemptHoldReason: RuntimeHoldReason =
		RuntimeHoldReason::Recovery(pallet_recovery::HoldReason::AttemptStorage);
	pub const RecoveryInheritorHoldReason: RuntimeHoldReason =
		RuntimeHoldReason::Recovery(pallet_recovery::HoldReason::InheritorStorage);
}

impl pallet_recovery::Config for Runtime {
	type RuntimeCall = RuntimeCall;
	type RuntimeHoldReason = RuntimeHoldReason;
	// Benchmarks for `finish_attempt` / `cancel_attempt` advance `frame_system`'s block number,
	// which does not move `RelaychainDataProvider`, causing `NotYetInheritable` /
	// `NotYetCancelable`. Use `frame_system` under the benchmarking feature so the time-delay
	// guards can be satisfied.
	#[cfg(not(feature = "runtime-benchmarks"))]
	type BlockNumberProvider = RelaychainDataProvider<Runtime>;
	#[cfg(feature = "runtime-benchmarks")]
	type BlockNumberProvider = frame_system::Pallet<Runtime>;
	type Currency = Balances;
	type FriendGroupsConsideration = HoldConsideration<
		AccountId,
		Balances,
		RecoveryFriendGroupsHoldReason,
		LinearStoragePrice<RecoveryDepositBase, RecoveryByteDeposit, Balance>,
	>;
	type AttemptConsideration = HoldConsideration<
		AccountId,
		Balances,
		RecoveryAttemptHoldReason,
		LinearStoragePrice<RecoveryDepositBase, RecoveryByteDeposit, Balance>,
	>;
	type InheritorConsideration = HoldConsideration<
		AccountId,
		Balances,
		RecoveryInheritorHoldReason,
		LinearStoragePrice<RecoveryDepositBase, RecoveryByteDeposit, Balance>,
	>;
	type SecurityDeposit = RecoverySecurityDeposit;
	type Slash = (); // burn
	type MaxFriendsPerConfig = ConstU32<9>;
	type WeightInfo = weights::pallet_recovery::WeightInfo<Runtime>;
}

/// Defines what origin can modify which dynamic parameters.
pub struct DynamicParameterOrigin;
impl EnsureOriginWithArg<RuntimeOrigin, RuntimeParametersKey> for DynamicParameterOrigin {
	type Success = ();

	fn try_origin(
		origin: RuntimeOrigin,
		key: &RuntimeParametersKey,
	) -> Result<Self::Success, RuntimeOrigin> {
		use crate::RuntimeParametersKey::*;

		match key {
			Treasury(_) =>
				EitherOf::<EnsureRoot<AccountId>, GeneralAdmin>::ensure_origin(origin.clone()),
			StakingElection(_) =>
				EitherOf::<EnsureRoot<AccountId>, StakingAdmin>::ensure_origin(origin.clone()),
			Issuance(_) => <EnsureRoot<AccountId> as EnsureOrigin<RuntimeOrigin>>::ensure_origin(
				origin.clone(),
			),
			// technical params, can be controlled by the fellowship voice.
			Scheduler(_) | MessageQueue(_) => EitherOfDiverse::<
				EnsureRoot<AccountId>,
				EnsureXcm<IsFellowshipVoice>,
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

	/// Parameters used to calculate staking era payouts.
	#[dynamic_pallet_params]
	#[codec(index = 0)]
	pub mod issuance {
		/// Minimum issuance rate used to calculate era payouts.
		#[codec(index = 0)]
		pub static MinInflation: Perquintill = Perquintill::from_rational(25u64, 1000);

		/// Maximum issuance rate used to calculate era payouts.
		#[codec(index = 1)]
		pub static MaxInflation: Perquintill = Perquintill::from_percent(10);

		/// Ideal stake ratio used to calculate era payouts.
		#[codec(index = 2)]
		pub static IdealStake: Perquintill = Perquintill::from_percent(75);

		/// Falloff used to calculate era payouts.
		#[codec(index = 3)]
		pub static Falloff: Perquintill = Perquintill::from_percent(5);
	}

	/// Parameters used by `pallet-treasury` to handle the burn process.
	#[dynamic_pallet_params]
	#[codec(index = 1)]
	pub mod treasury {
		#[codec(index = 0)]
		pub static BurnPortion: Permill = Permill::from_percent(0);

		#[codec(index = 1)]
		pub static BurnDestination: crate::treasury::BurnDestinationAccount = Default::default();
	}

	/// Parameters used to `election-provider-multi-block` and friends.
	#[dynamic_pallet_params]
	#[codec(index = 2)]
	pub mod staking_election {
		/// 10m worth of local 6s blocks for signed phase.
		#[codec(index = 0)]
		pub static SignedPhase: BlockNumber =
			10 * system_parachains_constants::async_backing::MINUTES;

		/// Allow up to 16 signed solutions to be submitted.
		#[codec(index = 1)]
		pub static MaxSignedSubmissions: u32 = 16;

		/// 5m for unsigned phase...
		#[codec(index = 2)]
		pub static UnsignedPhase: BlockNumber =
			5 * system_parachains_constants::async_backing::MINUTES;

		/// .. in which we try and mine a 4-page solution.
		#[codec(index = 3)]
		pub static MinerPages: u32 = 4;

		/// Kusama allows up to 12_500 active nominators (aka. electing voters).
		#[codec(index = 4)]
		pub static MaxElectingVoters: u32 = 12_500;

		/// An upper bound on the number of anticipated kusama "validator candidates".
		///
		/// At the time of writing, Kusama has 1000 active validators, and ~2k validator candidates.
		///
		/// Safety note: This increases the weight of `on_initialize_into_snapshot_msp` weight.
		///
		/// Should always be equal to `staking.maxValidatorsCount`.
		#[codec(index = 5)]
		pub static TargetSnapshotPerBlock: u32 = 2_500;

		/// This is the upper bound on how much we are willing to inflate per era. We also emit a
		/// warning event in case an era is longer than this amount.
		///
		/// Under normal conditions, this upper bound is never needed, and eras would be 6h each
		/// exactly. Yet, since this is the first deployment of pallet-staking-async, there might be
		/// misconfiguration, so we allow up to 3h more in each era.
		#[codec(index = 6)]
		pub static MaxEraDuration: u64 = 9 * (1000 * 60 * 60);
	}

	/// Parameters about the scheduler pallet.
	#[dynamic_pallet_params]
	#[codec(index = 3)]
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
	#[codec(index = 4)]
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
}

#[cfg(feature = "runtime-benchmarks")]
impl Default for RuntimeParameters {
	fn default() -> Self {
		RuntimeParameters::Issuance(dynamic_params::issuance::Parameters::MinInflation(
			dynamic_params::issuance::MinInflation,
			Some(Perquintill::from_rational(25u64, 1000u64)),
		))
	}
}

parameter_types! {
	pub const SocietyPalletId: PalletId = PalletId(*b"py/socie");
}

impl pallet_society::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type Randomness = system_parachains_common::randomness::RelayChainOneEpochAgoWithoutBlockNumber<
		Runtime,
		cumulus_primitives_core::relay_chain::BlockNumber,
	>;
	type GraceStrikes = ConstU32<10>;
	type PeriodSpend = ConstU128<{ 500 * QUID }>;
	type VotingPeriod = ConstU32<{ 5 * RC_DAYS }>;
	type ClaimPeriod = ConstU32<{ 2 * RC_DAYS }>;
	type MaxLockDuration = ConstU32<{ 36 * 30 * RC_DAYS }>;
	type FounderSetOrigin = EnsureRoot<AccountId>;
	type ChallengePeriod = ConstU32<{ 7 * RC_DAYS }>;
	type MaxPayouts = ConstU32<8>;
	type MaxBids = ConstU32<512>;
	type PalletId = SocietyPalletId;
	type WeightInfo = weights::pallet_society::WeightInfo<Runtime>;
	type BlockNumberProvider = RelaychainDataProvider<Runtime>;
}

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
		MultiBlockMigrations: pallet_migrations = 5,
		Preimage: pallet_preimage = 6,
		Scheduler: pallet_scheduler = 7,
		Parameters: pallet_parameters = 8,
		WeightReclaim: cumulus_pallet_weight_reclaim = 9,

		// Monetary stuff.
		Balances: pallet_balances = 10,
		TransactionPayment: pallet_transaction_payment = 11,
		AssetTxPayment: pallet_asset_conversion_tx_payment = 13,
		Vesting: pallet_vesting = 14,
		Claims: pallet_claims = 15,

		// Collator support. the order of these 5 are important and shall not change.
		Authorship: pallet_authorship = 20,
		CollatorSelection: pallet_collator_selection = 21,
		Session: pallet_session = 22,
		Aura: pallet_aura = 23,
		AuraExt: cumulus_pallet_aura_ext = 24,
		AuthorityDiscovery: pallet_authority_discovery = 25,

		// XCM helpers.
		XcmpQueue: cumulus_pallet_xcmp_queue = 30,
		PolkadotXcm: pallet_xcm = 31,
		CumulusXcm: cumulus_pallet_xcm = 32,
		// DmpQueue = 33
		ToPolkadotXcmRouter: pallet_xcm_bridge_hub_router::<Instance1> = 34,
		MessageQueue: pallet_message_queue = 35,

		// Handy utilities.
		Utility: pallet_utility = 40,
		Multisig: pallet_multisig = 41,
		Proxy: pallet_proxy = 42,
		RemoteProxyRelayChain: pallet_remote_proxy = 43,
		Indices: pallet_indices = 44,

		// The main stage.
		Assets: pallet_assets::<Instance1> = 50,
		Uniques: pallet_uniques = 51,
		Nfts: pallet_nfts = 52,
		ForeignAssets: pallet_assets::<Instance2> = 53,
		NftFractionalization: pallet_nft_fractionalization = 54,

		PoolAssets: pallet_assets::<Instance3> = 55,
		AssetConversion: pallet_asset_conversion = 56,
		Recovery: pallet_recovery = 57,
		Society: pallet_society = 58,

		Revive: pallet_revive = 60,

		AssetsPrecompiles: pallet_assets_precompiles::pallet = 61,
		AssetsPrecompilesPermit: pallet_assets_precompiles::permit::pallet = 62,
		VestingPrecompiles: pallet_vesting_precompiles::pallet = 63,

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

		// OpenGov stuff
		Treasury: pallet_treasury = 90,
		ConvictionVoting: pallet_conviction_voting = 91,
		Referenda: pallet_referenda = 92,
		Origins: pallet_custom_origins = 93,
		Whitelist: pallet_whitelist = 94,
		Bounties: pallet_bounties = 95,
		ChildBounties: pallet_child_bounties = 96,
		AssetRate: pallet_asset_rate = 97,
		MultiAssetBounties: pallet_multi_asset_bounties = 98,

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
/// The TransactionExtension to the basic transaction logic.
pub type TxExtension = cumulus_pallet_weight_reclaim::StorageWeightReclaim<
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

/// Default extensions applied to Ethereum transactions.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EthExtraImpl;

impl pallet_revive::evm::runtime::EthExtra for EthExtraImpl {
	type Config = Runtime;
	type ExtensionV0 = TxExtension;
	type ExtensionOtherVersions = sp_runtime::traits::InvalidVersion;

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

		let token_native = Box::new(KsmLocation::get());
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
	use kusama_runtime_constants::system_parachain::PeopleParaId;
	use system_parachains_constants::kusama::locations::PeopleLocation;

	frame_benchmarking::define_benchmarks!(
		[frame_system, SystemBench::<Runtime>]
		[frame_system_extensions, SystemExtensionsBench::<Runtime>]
		[pallet_assets, Local]
		[pallet_assets, Foreign]
		[pallet_assets, Pool]
		[pallet_assets_precompiles, AssetsPrecompiles]
		[pallet_asset_conversion, AssetConversion]
		[pallet_asset_conversion_tx_payment, AssetTxPayment]
		[pallet_balances, Balances]
		[pallet_indices, Indices]
		[pallet_message_queue, MessageQueue]
		[pallet_migrations, MultiBlockMigrations]
		[pallet_multisig, Multisig]
		[pallet_nft_fractionalization, NftFractionalization]
		[pallet_nfts, Nfts]
		[pallet_nomination_pools, NominationPoolsBench::<Runtime>]
		[pallet_parameters, Parameters]
		[pallet_preimage, Preimage]
		[pallet_proxy, Proxy]
		[pallet_remote_proxy, RemoteProxyRelayChain]
		[pallet_scheduler, Scheduler]
		[pallet_revive, Revive]
		[pallet_session, SessionBench::<Runtime>]
		[pallet_uniques, Uniques]
		[pallet_utility, Utility]
		[pallet_vesting, Vesting]
		[pallet_vesting_precompiles, VestingPrecompiles]
		[pallet_timestamp, Timestamp]
		[pallet_treasury, Treasury]
		[pallet_transaction_payment, TransactionPayment]
		[pallet_collator_selection, CollatorSelection]
		[cumulus_pallet_parachain_system, ParachainSystem]
		[cumulus_pallet_weight_reclaim, WeightReclaim]
		[cumulus_pallet_xcmp_queue, XcmpQueue]
		[pallet_conviction_voting, ConvictionVoting]
		[pallet_referenda, Referenda]
		[pallet_whitelist, Whitelist]
		[pallet_bounties, Bounties]
		[pallet_child_bounties, ChildBounties]
		[pallet_multi_asset_bounties, MultiAssetBounties]
		[pallet_asset_rate, AssetRate]
		[pallet_indices, Indices]
		[pallet_recovery, Recovery]
		[polkadot_runtime_common::claims, Claims]
		[pallet_ah_ops, AhOps]
		[pallet_society, Society]
		// XCM
		[pallet_xcm, PalletXcmExtrinsicsBenchmark::<Runtime>]
		// Bridges
		[pallet_xcm_bridge_hub_router, ToPolkadot]
		// NOTE: Make sure you point to the individual modules below.
		[pallet_xcm_benchmarks::fungible, XcmBalances]
		[pallet_xcm_benchmarks::generic, XcmGeneric]

		// Staking
		[pallet_staking_async, Staking]
		[pallet_staking_async_rc_client, StakingRcClientBench::<Runtime>]
		[pallet_bags_list, VoterList]
		// DelegatedStaking has no calls
		[pallet_election_provider_multi_block, MultiBlockElection]
		[pallet_election_provider_multi_block::verifier, MultiBlockElectionVerifier]
		[pallet_election_provider_multi_block::unsigned, MultiBlockElectionUnsigned]
		[pallet_election_provider_multi_block::signed, MultiBlockElectionSigned]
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
	use xcm_config::{KsmLocation, MaxAssetsIntoHolding};

	parameter_types! {
		pub ExistentialDepositAsset: Option<Asset> = Some((
			KsmLocation::get(),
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
			// Must be >= 2 * KeyDeposit (1 KSM) since we bond half.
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
				AssetId(KsmLocation::get()),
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
			Asset { fun: Fungible(UNITS), id: AssetId(KsmLocation::get()) },
		));
		// AssetHubKusama trusts AssetHubPolkadot as reserve for DOTs
		pub TrustedReserve: Option<(Location, Asset)> = Some({
			use frame_support::traits::tokens::fungible::{Inspect, Mutate};
			let dot_id = xcm_config::bridging::to_polkadot::DotLocation::get();
			let dot = Asset::from((dot_id.clone(), 1000000000000_u128));
			let reserve = xcm_config::bridging::to_polkadot::AssetHubPolkadot::get();
			let (account, _) = pallet_xcm_benchmarks::account_and_location::<Runtime>(1);
			assert_ok!(<Balances as Mutate<_>>::mint_into(
				&account,
				<Balances as Inspect<_>>::minimum_balance(),
			));
			// register foreign DOTs
			assert_ok!(ForeignAssets::force_create(
				RuntimeOrigin::root(),
				dot_id.clone(),
				account.clone().into(),
				true,
				1u128,
			));
			let reserves = ForeignAssetReserveData { reserve, teleportable: false };
			// set trusted reserve
			assert_ok!(ForeignAssets::set_reserves(
				RuntimeOrigin::signed(account),
				dot_id.clone(),
				vec![reserves.clone()].try_into().unwrap(),
			));
			(reserves.reserve, dot)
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
			let assets: XcmAssets = (AssetId(KsmLocation::get()), 1_000 * UNITS).into();
			let ticket = Location { parents: 0, interior: Here };
			Ok((origin, ticket, assets))
		}

		fn worst_case_for_trader() -> Result<(Asset, WeightLimit), BenchmarkError> {
			Ok((
				Asset { id: AssetId(KsmLocation::get()), fun: Fungible(1_000 * UNITS) },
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

	impl XcmBridgeHubRouterConfig<ToPolkadotXcmRouterInstance> for Runtime {
		fn make_congested() {
			cumulus_pallet_xcmp_queue::bridging::suspend_channel_for_benchmarks::<Runtime>(
				xcm_config::bridging::SiblingBridgeHubParaId::get().into(),
			);
		}

		fn ensure_bridged_target_destination() -> Result<Location, BenchmarkError> {
			ParachainSystem::open_outbound_hrmp_channel_for_benchmarks_or_tests(
				xcm_config::bridging::SiblingBridgeHubParaId::get().into(),
			);
			let bridged_asset_hub = xcm_config::bridging::to_polkadot::AssetHubPolkadot::get();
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
	pub type ToPolkadot = XcmBridgeHubRouterBench<Runtime, ToPolkadotXcmRouterInstance>;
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

	impl pallet_asset_conversion::AssetConversionApi<
		Block,
		Balance,
		Location,
	> for Runtime
	{
		fn quote_price_exact_tokens_for_tokens(asset1: Location, asset2: Location, amount: Balance, include_fee: bool) -> Option<Balance> {
			AssetConversion::quote_price_exact_tokens_for_tokens(asset1, asset2, amount, include_fee)
		}

		fn quote_price_tokens_for_exact_tokens(asset1: Location, asset2: Location, amount: Balance, include_fee: bool) -> Option<Balance> {
			AssetConversion::quote_price_tokens_for_exact_tokens(asset1, asset2, amount, include_fee)
		}

		fn get_reserves(asset1: Location, asset2: Location) -> Option<(Balance, Balance)> {
			AssetConversion::get_reserves(asset1, asset2).ok()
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
			let native_asset = KsmLocation::get();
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
						vec![convert_balance::<KsmLocation, Balance>(balance)?]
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

	impl cumulus_primitives_core::GetParachainInfo<Block> for Runtime {
		fn parachain_id() -> ParaId {
			ParachainInfo::parachain_id()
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

	type WeightToFee = KsmWeightToFee<Runtime>;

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
		let fee: Balance = WeightToFee::weight_to_fee(&Weight::from_parts(10_000, 0));
		assert!(!fee.is_zero(), "Charges for ref time");

		let fee: Balance = WeightToFee::weight_to_fee(&Weight::from_parts(0, 10_000));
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
	fn test_transasction_byte_fee_is_one_tenth_of_relay() {
		let relay_tbf = kusama_runtime_constants::fee::TRANSACTION_BYTE_FEE;
		let parachain_tbf = TransactionByteFee::get();
		assert_eq!(relay_tbf / 10, parachain_tbf);
	}

	#[test]
	fn create_foreign_asset_deposit_is_equal_to_asset_hub_foreign_asset_pallet_deposit() {
		assert_eq!(
			bp_asset_hub_kusama::CreateForeignAssetDeposit::get(),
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
			RuntimeCall::Society(pallet_society::Call::unbid {}),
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
			ProxyType::Society,
			ProxyType::Spokesperson,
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

		// - Session calls: set and purge keys
		assert!(!ProxyType::StakingOperator.filter(&RuntimeCall::Session(
			pallet_session::Call::set_keys {
				keys: SessionKeys {
					aura: sp_consensus_aura::sr25519::AuthorityId::from(
						sp_core::sr25519::Public::from_raw([0u8; 32]),
					),
					authority_discovery: AuthorityDiscoveryId::from(
						sp_core::sr25519::Public::from_raw([0u8; 32]),
					),
				},
				proof: vec![],
			}
		)));
		assert!(!ProxyType::StakingOperator
			.filter(&RuntimeCall::Session(pallet_session::Call::purge_keys {})));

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
	fn only_root_or_fellowship_sets_scheduler_and_message_queue_parameters() {
		use dynamic_params::{message_queue::*, scheduler::*};
		use pallet_custom_origins::Origin::{StakingAdmin, WhitelistedCaller};
		use xcm::latest::prelude::*;

		let keys = [
			RuntimeParametersKey::Scheduler(MaxScheduledPerBlock.into()),
			RuntimeParametersKey::Scheduler(MaximumWeight.into()),
			RuntimeParametersKey::MessageQueue(MaxOnInitWeight.into()),
			RuntimeParametersKey::MessageQueue(MaxOnIdleWeight.into()),
		];
		let fellowship_voice =
			Location::new(1, [Plurality { id: BodyId::Technical, part: BodyPart::Voice }]);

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
