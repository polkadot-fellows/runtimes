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

//! The Polkadot runtime. This can be compiled with `#[no_std]`, ready for Wasm.

#![cfg_attr(not(feature = "std"), no_std)]
// `construct_runtime!` does a lot of recursion and requires us to increase the limit to 256.
#![recursion_limit = "512"]

extern crate alloc;

use alloc::{
	collections::{BTreeMap, VecDeque},
	vec,
	vec::Vec,
};
use authority_discovery_primitives::AuthorityId as AuthorityDiscoveryId;
use beefy_primitives::{
	ecdsa_crypto::{AuthorityId as BeefyId, Signature as BeefySignature},
	mmr::{BeefyDataProvider, MmrLeafVersion},
	OpaqueKeyOwnershipProof,
};
use codec::{Decode, DecodeWithMemTracking, Encode, MaxEncodedLen};
use core::cmp::Ordering;
use frame_support::{
	construct_runtime,
	dynamic_params::{dynamic_pallet_params, dynamic_params},
	genesis_builder_helper::{build_state, get_preset},
	parameter_types,
	traits::{
		fungible::HoldConsideration, tokens::UnityOrOuterConversion, ConstU32, ConstU8, ConstUint,
		Contains, EitherOf, EitherOfDiverse, EnsureOrigin, EnsureOriginWithArg, FromContains, Get,
		InstanceFilter, KeyOwnerProofSystem, LinearStoragePrice, PrivilegeCmp, ProcessMessage,
		ProcessMessageError, WithdrawReasons,
	},
	weights::{
		constants::{WEIGHT_PROOF_SIZE_PER_KB, WEIGHT_REF_TIME_PER_MICROS},
		ConstantMultiplier, WeightMeter,
	},
	PalletId,
};
pub use frame_system::Call as SystemCall;
use frame_system::EnsureRoot;
pub use pallet_balances::Call as BalancesCall;
use pallet_grandpa::{fg_primitives, AuthorityId as GrandpaId};
use pallet_session::historical as session_historical;
use pallet_staking::UseValidatorsMap;
pub use pallet_timestamp::Call as TimestampCall;
use pallet_transaction_payment::{FeeDetails, FungibleAdapter, RuntimeDispatchInfo};
use pallet_xcm::{EnsureXcm, IsVoiceOfBody};
use polkadot_primitives::{
	async_backing::Constraints, slashing, AccountId, AccountIndex, ApprovalVotingParams, Balance,
	BlockNumber, CandidateEvent, CandidateHash,
	CommittedCandidateReceiptV2 as CommittedCandidateReceipt, CoreIndex, CoreState, DisputeState,
	ExecutorParams, GroupRotationInfo, Hash, Id as ParaId, InboundDownwardMessage,
	InboundHrmpMessage, Moment, NodeFeatures, Nonce, OccupiedCoreAssumption,
	PersistedValidationData, ScrapedOnChainVotes, SessionInfo, Signature, ValidationCode,
	ValidationCodeHash, ValidatorId, ValidatorIndex, PARACHAIN_KEY_TYPE_ID,
};
use polkadot_runtime_common::{
	auctions, claims, crowdloan, impl_runtime_weights,
	impls::{
		ContainsParts as ContainsLocationParts, LocatableAssetConverter, ToAuthor,
		VersionedLocatableAsset, VersionedLocationConverter,
	},
	paras_registrar, prod_or_fast, slots,
	traits::OnSwap,
	BlockHashCount, BlockLength, CurrencyToVote, SlowAdjustingFeeUpdate,
};
use sp_runtime::traits::Convert;

use pallet_staking_async_ah_client as ah_client;
use pallet_staking_async_rc_client as rc_client;
use runtime_parachains::{
	configuration as parachains_configuration,
	configuration::ActiveConfigHrmpChannelSizeAndCapacityRatio,
	coretime, disputes as parachains_disputes,
	disputes::slashing as parachains_slashing,
	dmp as parachains_dmp, hrmp as parachains_hrmp, inclusion as parachains_inclusion,
	inclusion::{AggregateMessageOrigin, UmpQueueId},
	initializer as parachains_initializer, on_demand as parachains_on_demand,
	origin as parachains_origin, paras as parachains_paras,
	paras_inherent as parachains_paras_inherent, reward_points as parachains_reward_points,
	runtime_api_impl::{
		v13 as parachains_runtime_api_impl, vstaging as parachains_staging_runtime_api_impl,
	},
	scheduler as parachains_scheduler, session_info as parachains_session_info,
	shared as parachains_shared,
};
use sp_core::{OpaqueMetadata, H256};
#[cfg(any(feature = "std", test))]
pub use sp_runtime::BuildStorage;
use sp_runtime::{
	generic, impl_opaque_keys,
	traits::{
		AccountIdConversion, AccountIdLookup, BlakeTwo256, Block as BlockT, ConvertInto,
		IdentityLookup, Keccak256, OpaqueKeys, SaturatedConversion, Verify,
	},
	transaction_validity::{TransactionPriority, TransactionSource, TransactionValidity},
	ApplyExtrinsicResult, Debug, FixedU128, KeyTypeId, OpaqueValue, Perbill, Percent, Permill,
};
use sp_staking::{EraIndex, SessionIndex};
use sp_version::RuntimeVersion;
use xcm::prelude::*;
use xcm_builder::PayOverXcm;
use xcm_config::{AssetHubLocation, GeneralAdminBodyId, StakingAdminBodyId};
use xcm_runtime_apis::{
	dry_run::{CallDryRunEffects, Error as XcmDryRunApiError, XcmDryRunEffects},
	fees::Error as XcmPaymentApiError,
};

/// Constant values used within the runtime.
use polkadot_runtime_constants::{
	currency::*, fee::*, proxy::ProxyType, system_parachain, time::*, TREASURY_PALLET_ID,
};

// AHM v2 migration wiring. Kept out of the on-chain build.
#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
mod ahm_v2;

// Weights used in the runtime.
mod weights;

mod bag_thresholds;
// Genesis preset configurations.
pub mod genesis_config_presets;
pub mod governance;
use governance::{
	pallet_custom_origins, AuctionAdmin, FellowshipAdmin, GeneralAdmin, LeaseAdmin, StakingAdmin,
	Treasurer, TreasurySpender,
};
pub mod impls;
pub mod xcm_config;

/// Default logging target.
pub const LOG_TARGET: &str = "runtime::polkadot";

impl_runtime_weights!(polkadot_runtime_constants);

// Make the WASM binary available.
#[cfg(feature = "std")]
include!(concat!(env!("OUT_DIR"), "/wasm_binary.rs"));

#[cfg(all(not(feature = "polkadot-ahm"), feature = "on-chain-release-build"))]
compile_error!("Asset Hub migration requires the `polkadot-ahm` feature");

// Polkadot version identifier;
/// Runtime version (Polkadot).
#[sp_version::runtime_version]
pub const VERSION: RuntimeVersion = RuntimeVersion {
	spec_name: alloc::borrow::Cow::Borrowed("polkadot"),
	impl_name: alloc::borrow::Cow::Borrowed("parity-polkadot"),
	authoring_version: 0,
	spec_version: 2_007_002,
	impl_version: 0,
	apis: RUNTIME_API_VERSIONS,
	transaction_version: 26,
	system_version: 1,
};

/// The BABE epoch configuration at genesis.
pub const BABE_GENESIS_EPOCH_CONFIG: babe_primitives::BabeEpochConfiguration =
	babe_primitives::BabeEpochConfiguration {
		c: PRIMARY_PROBABILITY,
		allowed_slots: babe_primitives::AllowedSlots::PrimaryAndSecondaryVRFSlots,
	};

parameter_types! {
	pub const Version: RuntimeVersion = VERSION;
	pub const SS58Prefix: u8 = 0;
}

/// Pallets that are blocked for user calls after the AHM.
pub struct PostAhmFilter;
impl Contains<RuntimeCall> for PostAhmFilter {
	fn contains(call: &RuntimeCall) -> bool {
		use RuntimeCall::*;
		match call {
			Scheduler(..) | Indices(..) | Staking(..) | Treasury(..) | ConvictionVoting(..) |
			Referenda(..) | Claims(..) | Vesting(..) | Bounties(..) | ChildBounties(..) |
			VoterList(..) | NominationPools(..) | FastUnstake(..) | Slots(..) | Auctions(..) |
			AssetRate(..) => false,

			// Session keys are managed via Asset Hub post-AHM (forwarded to the relay through
			// `ah_client::set_keys_from_ah`); the direct relay extrinsics are disabled.
			Session(
				pallet_session::Call::<Runtime>::set_keys { .. } |
				pallet_session::Call::<Runtime>::purge_keys { .. },
			) => false,

			// Crowdloan: only dissolve, refund, and withdraw are allowed.
			Crowdloan(
				crowdloan::Call::<Runtime>::dissolve { .. } |
				crowdloan::Call::<Runtime>::refund { .. } |
				crowdloan::Call::<Runtime>::withdraw { .. },
			) => true,
			Crowdloan(..) => false,

			Coretime(coretime::Call::<Runtime>::request_revenue_at { .. }) => true,

			// Everything else is allowed.
			_ => true,
		}
	}
}

parameter_types! {
	/// Maximum length of block. Up to 5 MiB.
	///
	/// `max_header_size` caps the pre-runtime digest and header overhead checked at block
	/// initialization.
	pub RuntimeBlockLength: limits::BlockLength = limits::BlockLength::builder()
		.max_length(5 * 1024 * 1024)
		.modify_max_length_for_class(DispatchClass::Normal, |m| {
			*m = NORMAL_DISPATCH_RATIO * *m
		})
		.max_header_size(100 * 1024)
		.build();
}

impl frame_system::Config for Runtime {
	#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
	type BaseCallFilter = frame_support::traits::InsideBoth<PostAhmFilter, Rc2Migrator>;
	#[cfg(not(all(feature = "ahm-v2", not(feature = "on-chain-release-build"))))]
	type BaseCallFilter = PostAhmFilter;
	type BlockWeights = BlockWeights;
	type BlockLength = RuntimeBlockLength;
	type RuntimeOrigin = RuntimeOrigin;
	type RuntimeCall = RuntimeCall;
	type Nonce = Nonce;
	type Hash = Hash;
	type Hashing = BlakeTwo256;
	type AccountId = AccountId;
	type Lookup = AccountIdLookup<AccountId, ()>;
	type Block = Block;
	type RuntimeEvent = RuntimeEvent;
	type RuntimeTask = RuntimeTask;
	type BlockHashCount = BlockHashCount;
	type DbWeight = RocksDbWeight;
	type Version = Version;
	type PalletInfo = PalletInfo;
	type AccountData = pallet_balances::AccountData<Balance>;
	type OnNewAccount = ();
	type OnKilledAccount = ();
	type SystemWeightInfo = weights::frame_system::WeightInfo<Runtime>;
	type ExtensionsWeightInfo = weights::frame_system_extensions::WeightInfo<Runtime>;
	type SS58Prefix = SS58Prefix;
	type OnSetCode = ();
	type MaxConsumers = frame_support::traits::ConstU32<16>;
	type SingleBlockMigrations = migrations::SingleBlockMigrations;
	type MultiBlockMigrator = MultiBlockMigrations;
	type PreInherents = ();
	type PostInherents = ();
	type PostTransactions = ();
}

parameter_types! {
	pub MbmServiceWeight: Weight = Perbill::from_percent(80) * BlockWeights::get().max_block;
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
	type FailedMigrationHandler = frame_support::migrations::ForceUnstuckOnFailedMigration;
	type MaxServiceWeight = MbmServiceWeight;
	type WeightInfo = weights::pallet_migrations::WeightInfo<Runtime>;
}

parameter_types! {
	pub MaximumSchedulerWeight: Weight = Perbill::from_percent(80) *
		BlockWeights::get().max_block;
	pub ZeroWeight: Weight = Weight::zero();
	pub const MaxScheduledPerBlock: u32 = 50;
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
	type MaximumWeight = MaximumSchedulerWeight;
	// The goal of having ScheduleOrigin include AuctionAdmin is to allow the auctions track of
	// OpenGov to schedule periodic auctions.
	// Also allow Treasurer to schedule recurring payments.
	type ScheduleOrigin = EitherOf<EitherOf<EnsureRoot<AccountId>, AuctionAdmin>, Treasurer>;
	type MaxScheduledPerBlock = MaxScheduledPerBlock;
	type WeightInfo = weights::pallet_scheduler::WeightInfo<Runtime>;
	type OriginPrivilegeCmp = OriginPrivilegeCmp;
	type Preimages = Preimage;
	type BlockNumberProvider = System;
}

parameter_types! {
	pub const PreimageBaseDeposit: Balance = deposit(2, 64);
	pub const PreimageByteDeposit: Balance = deposit(0, 1);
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
	pub EpochDuration: u64 = prod_or_fast!(
		EPOCH_DURATION_IN_SLOTS as u64,
		2 * MINUTES as u64,
		"DOT_EPOCH_DURATION"
	);
	pub const ExpectedBlockTime: Moment = MILLISECS_PER_BLOCK;
	pub ReportLongevity: u64 =
		BondingDuration::get() as u64 * SessionsPerEra::get() as u64 * EpochDuration::get();
}

impl pallet_babe::Config for Runtime {
	type EpochDuration = EpochDuration;
	type ExpectedBlockTime = ExpectedBlockTime;

	// session module is the trigger
	type EpochChangeTrigger = pallet_babe::ExternalTrigger;

	type DisabledValidators = Session;

	type WeightInfo = ();

	type MaxAuthorities = MaxAuthorities;
	type MaxNominators = MaxNominators;

	type KeyOwnerProof =
		<Historical as KeyOwnerProofSystem<(KeyTypeId, pallet_babe::AuthorityId)>>::Proof;

	type EquivocationReportSystem =
		pallet_babe::EquivocationReportSystem<Self, Offences, Historical, ReportLongevity>;
}

parameter_types! {
	pub const IndexDeposit: Balance = 10 * DOLLARS;
}

impl pallet_indices::Config for Runtime {
	type AccountIndex = AccountIndex;
	type Currency = Balances;
	type Deposit = IndexDeposit;
	type RuntimeEvent = RuntimeEvent;
	type WeightInfo = weights::pallet_indices::WeightInfo<Runtime>;
}

parameter_types! {
	pub const ExistentialDeposit: Balance = EXISTENTIAL_DEPOSIT;
	pub const MaxLocks: u32 = 50;
	pub const MaxReserves: u32 = 50;
}

impl pallet_balances::Config for Runtime {
	type Balance = Balance;
	type DustRemoval = AccumulateForward;
	type RuntimeEvent = RuntimeEvent;
	type ExistentialDeposit = ExistentialDeposit;
	type AccountStore = System;
	type MaxLocks = MaxLocks;
	type MaxReserves = MaxReserves;
	type ReserveIdentifier = [u8; 8];
	type WeightInfo = weights::pallet_balances::WeightInfo<Runtime>;
	type RuntimeHoldReason = RuntimeHoldReason;
	type RuntimeFreezeReason = RuntimeFreezeReason;
	type DoneSlashHandler = ();
}

parameter_types! {
	pub const AccumulateForwardPalletId: PalletId =
		polkadot_runtime_constants::account::ACCUMULATE_FORWARD_PALLET_ID;
	pub const ForwardPeriod: BlockNumber = HOURS;
	pub const MinForwardAmount: Balance = 10 * UNITS;
}

impl pallet_accumulate_and_forward::Config for Runtime {
	type Currency = Balances;
	type PalletId = AccumulateForwardPalletId;
	type Forwarder = xcm_builder::TeleportForwarderForAccountId32<
		xcm_config::XcmConfig,
		AssetHubLocation,
		xcm_config::TokenLocation,
		polkadot_runtime_constants::xcm::DapStagingLocation,
	>;
	type TransferPeriod = ForwardPeriod;
	type MinTransferAmount = MinForwardAmount;
	type BlockNumberProvider = System;
	type WeightInfo = weights::pallet_accumulate_and_forward::WeightInfo<Runtime>;
}

parameter_types! {
	pub BeefySetIdSessionEntries: u32 = BondingDuration::get() * SessionsPerEra::get();
}

impl pallet_beefy::Config for Runtime {
	type BeefyId = BeefyId;
	type MaxAuthorities = MaxAuthorities;
	type MaxNominators = MaxNominators;
	type MaxSetIdSessionEntries = BeefySetIdSessionEntries;
	type OnNewValidatorSet = BeefyMmrLeaf;
	type AncestryHelper = BeefyMmrLeaf;
	type WeightInfo = ();
	type KeyOwnerProof = <Historical as KeyOwnerProofSystem<(KeyTypeId, BeefyId)>>::Proof;
	type EquivocationReportSystem =
		pallet_beefy::EquivocationReportSystem<Self, Offences, Historical, ReportLongevity>;
}

impl pallet_mmr::Config for Runtime {
	const INDEXING_PREFIX: &'static [u8] = mmr::INDEXING_PREFIX;
	type Hashing = Keccak256;
	type OnNewRoot = pallet_beefy_mmr::DepositBeefyDigest<Runtime>;
	type WeightInfo = ();
	type LeafData = pallet_beefy_mmr::Pallet<Runtime>;
	type BlockHashProvider = pallet_mmr::DefaultBlockHashProvider<Runtime>;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = parachains_paras::benchmarking::mmr_setup::MmrSetup<Runtime>;
}

/// MMR helper types.
mod mmr {
	use super::Runtime;
	pub use pallet_mmr::primitives::*;

	pub type Leaf = <<Runtime as pallet_mmr::Config>::LeafData as LeafDataProvider>::LeafData;
	pub type Hashing = <Runtime as pallet_mmr::Config>::Hashing;
	pub type Hash = <Hashing as sp_runtime::traits::Hash>::Output;
}

parameter_types! {
	/// Version of the produced MMR leaf.
	///
	/// The version consists of two parts;
	/// - `major` (3 bits)
	/// - `minor` (5 bits)
	///
	/// `major` should be updated only if decoding the previous MMR Leaf format from the payload
	/// is not possible (i.e. backward incompatible change).
	/// `minor` should be updated if fields are added to the previous MMR Leaf, which given SCALE
	/// encoding does not prevent old leafs from being decoded.
	///
	/// Hence we expect `major` to be changed really rarely (think never).
	/// See [`MmrLeafVersion`] type documentation for more details.
	pub LeafVersion: MmrLeafVersion = MmrLeafVersion::new(0, 0);
}

/// Parathreads whitelisted to be added to the beefy mmr leaf parachains header root
const BEEFY_WHITELISTED_PARATHREADS: &[ParaId] = &[
	// Hyperbridge
	ParaId::new(3367),
];

/// A BEEFY data provider that merkelizes all the parachain heads at the current block
/// (sorted by their parachain id).
pub struct ParaHeadsRootProvider;
impl BeefyDataProvider<H256> for ParaHeadsRootProvider {
	fn extra_data() -> H256 {
		let mut para_heads = Paras::sorted_para_heads();

		for id in BEEFY_WHITELISTED_PARATHREADS {
			let raw_id = u32::from(*id);
			if let Err(pos) = para_heads.binary_search_by_key(&raw_id, |(id, _)| *id) {
				// Apply the same sanity bound as `sorted_para_heads`.
				if let Some(head) = parachains_paras::Heads::<Runtime>::get(id)
					.filter(|head| head.0.len() >= parachains_paras::MIN_PARA_HEAD_LEN)
				{
					para_heads.insert(pos, (raw_id, head.0));
				}
			}
		}

		binary_merkle_tree::merkle_root::<mmr::Hashing, _>(
			para_heads.into_iter().map(|pair| pair.encode()),
		)
	}
}

impl pallet_beefy_mmr::Config for Runtime {
	type LeafVersion = LeafVersion;
	type BeefyAuthorityToMerkleLeaf = pallet_beefy_mmr::BeefyEcdsaToEthereum;
	type LeafExtra = H256;
	type BeefyDataProvider = ParaHeadsRootProvider;
	type WeightInfo = weights::pallet_beefy_mmr::WeightInfo<Runtime>;
}

parameter_types! {
	pub const TransactionByteFee: Balance = polkadot_runtime_constants::fee::TRANSACTION_BYTE_FEE;
	/// This value increases the priority of `Operational` transactions by adding
	/// a "virtual tip" that's equal to the `OperationalFeeMultiplier * final_fee`.
	pub const OperationalFeeMultiplier: u8 = 5;
	/// Share of fees for the DAP; the rest and all tips go to the block author.
	pub const AccumulateForwardFeePercent: Percent = Percent::from_percent(80);
}

/// Splits fees between the DAP, via the accumulation account, and the block author.
type DealWithFeesAccumulate = pallet_accumulate_and_forward::DealWithFeesSplit<
	Runtime,
	AccumulateForwardFeePercent,
	ToAuthor<Runtime>,
>;

/// Splits XCM execution fees the same way as transaction fees.
///
/// TODO: remove once `DealWithFeesSplit` handles single payments upstream; its default
/// `on_unbalanced` burns the XCM trader's fee. Fixed by
/// <https://github.com/paritytech/polkadot-sdk/pull/14256> (issue
/// <https://github.com/paritytech/polkadot-sdk/issues/14255>). Once a release with the fix is
/// in, switch the XCM trader to `DealWithFeesAccumulate` and drop this wrapper.
pub struct DealWithXcmFeesAccumulate;

impl
	frame_support::traits::OnUnbalanced<
		frame_support::traits::fungible::Credit<AccountId, Balances>,
	> for DealWithXcmFeesAccumulate
{
	fn on_nonzero_unbalanced(fee: frame_support::traits::fungible::Credit<AccountId, Balances>) {
		DealWithFeesAccumulate::on_unbalanceds(core::iter::once(fee));
	}
}

impl pallet_transaction_payment::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type OnChargeTransaction = FungibleAdapter<Balances, DealWithFeesAccumulate>;
	type OperationalFeeMultiplier = OperationalFeeMultiplier;
	type WeightToFee = WeightToFee;
	type LengthToFee = ConstantMultiplier<Balance, TransactionByteFee>;
	type FeeMultiplierUpdate = SlowAdjustingFeeUpdate<Self>;
	type WeightInfo = weights::pallet_transaction_payment::WeightInfo<Runtime>;
}

#[cfg(feature = "runtime-benchmarks")]
impl pallet_transaction_payment::BenchmarkConfig for Runtime {}

parameter_types! {
	pub const MinimumPeriod: u64 = SLOT_DURATION / 2;
}
impl pallet_timestamp::Config for Runtime {
	type Moment = u64;
	type OnTimestampSet = Babe;
	type MinimumPeriod = MinimumPeriod;
	type WeightInfo = weights::pallet_timestamp::WeightInfo<Runtime>;
}

impl pallet_authorship::Config for Runtime {
	type FindAuthor = pallet_session::FindAccountFromAuthorIndex<Self, Babe>;
	type EventHandler = StakingAhClient;
}

impl_opaque_keys! {
	pub struct SessionKeys {
		pub grandpa: Grandpa,
		pub babe: Babe,
		pub para_validator: Initializer,
		pub para_assignment: ParaSessionInfo,
		pub authority_discovery: AuthorityDiscovery,
		pub beefy: Beefy,
	}
}

impl pallet_session::Config for Runtime {
	type Currency = Balances;
	type RuntimeEvent = RuntimeEvent;
	type ValidatorId = AccountId;
	type ValidatorIdOf = ConvertInto;
	type ShouldEndSession = Babe;
	type NextSessionRotation = Babe;
	type SessionManager = session_historical::NoteHistoricalRoot<Self, StakingAhClient>;
	type SessionHandler = <SessionKeys as OpaqueKeys>::KeyTypeIdProviders;
	type Keys = SessionKeys;
	type WeightInfo = weights::pallet_session::WeightInfo<Runtime>;
	type DisablingStrategy = pallet_session::disabling::UpToLimitWithReEnablingDisablingStrategy;
	// `set_keys`/`purge_keys` are disabled on the relay post-AHM via `PostAhmFilter`; session keys
	// are now managed on Asset Hub, so no deposit is taken here.
	type KeyDeposit = ();
}

impl pallet_session::historical::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type FullIdentification = pallet_staking::Exposure<AccountId, Balance>;
	type FullIdentificationOf = pallet_staking::DefaultExposureOf<Runtime>;
}

parameter_types! {
	pub const MaxElectingVoters: u32 = 22_500;
	/// Setup election pallet to support maximum winners upto 1200. This will mean Staking Pallet
	/// cannot have active validators higher than this count.
	pub const MaxActiveValidators: u32 = 1200;
	// One page only, fill the whole page with the `MaxActiveValidators`.
	pub const MaxWinnersPerPage: u32 = MaxActiveValidators::get();
	// Unbounded, thus the max backers per winner maps to the max electing voters limit.
	pub const MaxBackersPerWinner: u32 = MaxElectingVoters::get();
}

parameter_types! {
	pub const BagThresholds: &'static [u64] = &bag_thresholds::THRESHOLDS;
}

type VoterBagsListInstance = pallet_bags_list::Instance1;
impl pallet_bags_list::Config<VoterBagsListInstance> for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type ScoreProvider = Staking;
	type WeightInfo = weights::pallet_bags_list::WeightInfo<Runtime>;
	type BagThresholds = BagThresholds;
	type Score = sp_npos_elections::VoteWeight;
	#[cfg(feature = "runtime-benchmarks")]
	type MaxAutoRebagPerBlock = ConstU32<10>;
	#[cfg(not(feature = "runtime-benchmarks"))]
	type MaxAutoRebagPerBlock = ();
}

/// Defines how much should the inflation be for an era given its duration.
pub struct EraPayout;
impl pallet_staking::EraPayout<Balance> for EraPayout {
	fn era_payout(
		_total_staked: Balance,
		_total_issuance: Balance,
		era_duration_millis: u64,
	) -> (Balance, Balance) {
		const MILLISECONDS_PER_YEAR: u64 = (1000 * 3600 * 24 * 36525) / 100;
		// A normal-sized era will have 1 / 365.25 here:
		let relative_era_len =
			FixedU128::from_rational(era_duration_millis.into(), MILLISECONDS_PER_YEAR.into());

		// TI at the time of execution of [Referendum 1139](https://polkadot.subsquare.io/referenda/1139), block hash: `0x39422610299a75ef69860417f4d0e1d94e77699f45005645ffc5e8e619950f9f`.
		let fixed_total_issuance: i128 = 15_011_657_390_566_252_333;
		let fixed_inflation_rate = FixedU128::from_rational(8, 100);
		let yearly_emission = fixed_inflation_rate.saturating_mul_int(fixed_total_issuance);

		let era_emission = relative_era_len.saturating_mul_int(yearly_emission);
		// 15% to treasury, as per ref 1139.
		let to_treasury = FixedU128::from_rational(15, 100).saturating_mul_int(era_emission);
		let to_stakers = era_emission.saturating_sub(to_treasury);

		(to_stakers.saturated_into(), to_treasury.saturated_into())
	}
}

parameter_types! {
	// Six sessions in an era (24 hours).
	pub const SessionsPerEra: SessionIndex = prod_or_fast!(6, 1);

	// 28 eras for unbonding (28 days).
	pub BondingDuration: EraIndex = prod_or_fast!(
		28,
		28,
		"DOT_BONDING_DURATION"
	);
	pub SlashDeferDuration: EraIndex = prod_or_fast!(
		27,
		27,
		"DOT_SLASH_DEFER_DURATION"
	);
	pub const MaxExposurePageSize: u32 = 512;
	// Note: this is not really correct as Max Nominators is (MaxExposurePageSize * page_count) but
	// this is an unbounded number. We just set it to a reasonably high value, 1 full page
	// of nominators.
	pub const MaxNominators: u32 = 512;
	pub const OffendingValidatorsThreshold: Perbill = Perbill::from_percent(17);
	pub const MaxNominations: u32 = 16;
}

impl pallet_staking::Config for Runtime {
	type OldCurrency = Balances;
	type Currency = Balances;
	type CurrencyBalance = Balance;
	type RuntimeHoldReason = RuntimeHoldReason;
	type UnixTime = Timestamp;
	type CurrencyToVote = CurrencyToVote;
	type RewardRemainder = AccumulateForward;
	type RuntimeEvent = RuntimeEvent;
	type Slash = AccumulateForward;
	type Reward = ();
	type SessionsPerEra = SessionsPerEra;
	type BondingDuration = BondingDuration;
	type SlashDeferDuration = SlashDeferDuration;
	type AdminOrigin = EitherOfDiverse<
		EitherOf<EnsureRoot<Self::AccountId>, StakingAdmin>,
		EnsureXcm<IsVoiceOfBody<AssetHubLocation, StakingAdminBodyId>>,
	>;
	type SessionInterface = Self;
	type EraPayout = EraPayout;
	type MaxExposurePageSize = MaxExposurePageSize;
	type NextNewSession = Session;
	// Asset Hub runs the staking elections.
	type ElectionProvider = frame_election_provider_support::NoElection<(
		AccountId,
		BlockNumber,
		Staking,
		MaxWinnersPerPage,
		MaxBackersPerWinner,
	)>;
	type GenesisElectionProvider = Self::ElectionProvider;
	type VoterList = VoterList;
	type TargetList = UseValidatorsMap<Self>;
	type MaxValidatorSet = MaxActiveValidators;
	type NominationsQuota = pallet_staking::FixedNominationsQuota<{ MaxNominations::get() }>;
	type MaxUnlockingChunks = ConstU32<32>;
	type HistoryDepth = ConstU32<84>;
	type MaxControllersInDeprecationBatch = ConstU32<5314>;
	type BenchmarkingConfig = polkadot_runtime_common::StakingBenchmarkingConfig;
	type EventListeners = (NominationPools, DelegatedStaking);
	type WeightInfo = weights::pallet_staking::WeightInfo<Runtime>;
	type Filter = pallet_nomination_pools::AllPoolMembers<Runtime>;
}

impl pallet_fast_unstake::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type BatchSize = frame_support::traits::ConstU32<16>;
	type Deposit = frame_support::traits::ConstU128<{ UNITS }>;
	type ControlOrigin = EnsureRoot<AccountId>;
	type Staking = Staking;
	type MaxErasToCheckPerBlock = ConstU32<1>;
	// Bug in fast-unstake pallet; its benchmark cannot run when on_idle does not have weight.
	#[cfg(feature = "runtime-benchmarks")]
	type WeightInfo = weights::pallet_fast_unstake::WeightInfo<Runtime>;
	#[cfg(not(feature = "runtime-benchmarks"))]
	type WeightInfo = DisableOnIdle<weights::pallet_fast_unstake::WeightInfo<Runtime>>;
}

/// Disable the on_idle of the fast_unstake pallet.
pub struct DisableOnIdle<Inner>(core::marker::PhantomData<Inner>);
impl<Inner: pallet_fast_unstake::weights::WeightInfo> pallet_fast_unstake::weights::WeightInfo
	for DisableOnIdle<Inner>
{
	fn on_idle_unstake(_: u32) -> Weight {
		Weight::MAX
	}
	fn on_idle_check(_: u32, _: u32) -> Weight {
		Weight::MAX
	}
	fn register_fast_unstake() -> Weight {
		Inner::register_fast_unstake()
	}
	fn deregister() -> Weight {
		Inner::deregister()
	}
	fn control() -> Weight {
		Inner::control()
	}
}

parameter_types! {
	pub const ProposalBond: Permill = Permill::from_percent(5);
	pub const ProposalBondMinimum: Balance = 100 * DOLLARS;
	pub const ProposalBondMaximum: Balance = 500 * DOLLARS;
	pub const SpendPeriod: BlockNumber = 24 * DAYS;
	pub const DisableSpends: BlockNumber = BlockNumber::MAX;
	pub const Burn: Permill = Permill::from_percent(1);
	pub const TreasuryPalletId: PalletId = PalletId(*b"py/trsry");
	pub const PayoutSpendPeriod: BlockNumber = 90 * DAYS;
	// The asset's interior location for the paying account. This is the Treasury
	// pallet instance (which sits at index 19).
	pub TreasuryInteriorLocation: InteriorLocation = PalletInstance(TREASURY_PALLET_ID).into();

	pub const TipCountdown: BlockNumber = DAYS;
	pub const TipFindersFee: Percent = Percent::from_percent(20);
	pub const TipReportDepositBase: Balance = DOLLARS;
	pub const DataDepositPerByte: Balance = CENTS;
	pub const MaxApprovals: u32 = 100;
	pub const MaxAuthorities: u32 = 100_000;
	pub const MaxKeys: u32 = 10_000;
	pub const MaxPeerInHeartbeats: u32 = 10_000;
	pub const RootSpendOriginMaxAmount: Balance = Balance::MAX;
	pub const CouncilSpendOriginMaxAmount: Balance = Balance::MAX;
}

pub type TreasuryPaymaster = PayOverXcm<
	TreasuryInteriorLocation,
	crate::xcm_config::XcmConfig,
	crate::XcmPallet,
	ConstU32<{ 6 * HOURS }>,
	<Runtime as pallet_treasury::Config>::Beneficiary,
	<Runtime as pallet_treasury::Config>::AssetKind,
	LocatableAssetConverter,
	VersionedLocationConverter,
>;

impl pallet_treasury::Config for Runtime {
	type PalletId = TreasuryPalletId;
	type Currency = Balances;
	type RejectOrigin = EitherOfDiverse<EnsureRoot<AccountId>, Treasurer>;
	type RuntimeEvent = RuntimeEvent;
	type SpendPeriod = SpendPeriod;
	type Burn = Burn;
	type BurnDestination = pallet_accumulate_and_forward::LegacyAdapter<Runtime, Balances>;
	type SpendFunds = Bounties;
	type MaxApprovals = MaxApprovals;
	type WeightInfo = weights::pallet_treasury::WeightInfo<Runtime>;
	type SpendOrigin = TreasurySpender;
	type AssetKind = VersionedLocatableAsset;
	type Beneficiary = VersionedLocation;
	type BeneficiaryLookup = IdentityLookup<Self::Beneficiary>;
	type Paymaster = TreasuryPaymaster;
	type BalanceConverter = AssetRateWithNative;
	type PayoutPeriod = PayoutSpendPeriod;
	type BlockNumberProvider = System;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = polkadot_runtime_common::impls::benchmarks::TreasuryArguments;
}

parameter_types! {
	pub const BountyDepositBase: Balance = DOLLARS;
	pub const BountyDepositPayoutDelay: BlockNumber = 0;
	// Bounties expire after 10 years.
	pub const BountyUpdatePeriod: BlockNumber = 10 * 12 * 30 * DAYS;
	pub const MaximumReasonLength: u32 = 16384;
	pub const CuratorDepositMultiplier: Permill = Permill::from_percent(50);
	pub const CuratorDepositMin: Balance = 10 * DOLLARS;
	pub const CuratorDepositMax: Balance = 200 * DOLLARS;
	pub const BountyValueMinimum: Balance = 10 * DOLLARS;
}

impl pallet_bounties::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type BountyDepositBase = BountyDepositBase;
	type BountyDepositPayoutDelay = BountyDepositPayoutDelay;
	type BountyUpdatePeriod = BountyUpdatePeriod;
	type CuratorDepositMultiplier = CuratorDepositMultiplier;
	type CuratorDepositMin = CuratorDepositMin;
	type CuratorDepositMax = CuratorDepositMax;
	type BountyValueMinimum = BountyValueMinimum;
	type ChildBountyManager = ChildBounties;
	type DataDepositPerByte = DataDepositPerByte;
	type MaximumReasonLength = MaximumReasonLength;
	type OnSlash = pallet_accumulate_and_forward::LegacyAdapter<Runtime, Balances>;
	type TransferAllAssets = (); // not used on the relay
	type WeightInfo = weights::pallet_bounties::WeightInfo<Runtime>;
}

parameter_types! {
	pub const MaxActiveChildBountyCount: u32 = 100;
	pub const ChildBountyValueMinimum: Balance = BountyValueMinimum::get() / 10;
}

impl pallet_child_bounties::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type MaxActiveChildBountyCount = MaxActiveChildBountyCount;
	type ChildBountyValueMinimum = ChildBountyValueMinimum;
	type WeightInfo = weights::pallet_child_bounties::WeightInfo<Runtime>;
}

impl pallet_offences::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type IdentificationTuple = pallet_session::historical::IdentificationTuple<Self>;
	type OnOffenceHandler = StakingAhClient;
}

impl pallet_authority_discovery::Config for Runtime {
	type MaxAuthorities = MaxAuthorities;
}

parameter_types! {
	pub MaxSetIdSessionEntries: u32 = BondingDuration::get() * SessionsPerEra::get();
}

impl pallet_grandpa::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;

	type WeightInfo = ();
	type MaxAuthorities = MaxAuthorities;
	type MaxNominators = MaxNominators;
	type MaxSetIdSessionEntries = MaxSetIdSessionEntries;

	type KeyOwnerProof = <Historical as KeyOwnerProofSystem<(KeyTypeId, GrandpaId)>>::Proof;

	type EquivocationReportSystem =
		pallet_grandpa::EquivocationReportSystem<Self, Offences, Historical, ReportLongevity>;
}

impl frame_system::offchain::SigningTypes for Runtime {
	type Public = <Signature as Verify>::Signer;
	type Signature = Signature;
}

impl<C> frame_system::offchain::CreateTransactionBase<C> for Runtime
where
	RuntimeCall: From<C>,
{
	type RuntimeCall = RuntimeCall;
	type Extrinsic = UncheckedExtrinsic;
}

impl<LocalCall> frame_system::offchain::CreateTransaction<LocalCall> for Runtime
where
	RuntimeCall: From<LocalCall>,
{
	type Extension = TxExtension;

	fn create_transaction(call: RuntimeCall, extension: TxExtension) -> UncheckedExtrinsic {
		UncheckedExtrinsic::new_transaction(call, extension)
	}
}

/// Submits a transaction with the node's public and signature type. Adheres to the signed extension
/// format of the chain.
impl<LocalCall> frame_system::offchain::CreateSignedTransaction<LocalCall> for Runtime
where
	RuntimeCall: From<LocalCall>,
{
	fn create_signed_transaction<
		C: frame_system::offchain::AppCrypto<Self::Public, Self::Signature>,
	>(
		call: RuntimeCall,
		public: <Signature as Verify>::Signer,
		account: AccountId,
		nonce: <Runtime as frame_system::Config>::Nonce,
	) -> Option<UncheckedExtrinsic> {
		use sp_runtime::traits::StaticLookup;
		// take the biggest period possible.
		let period =
			BlockHashCount::get().checked_next_power_of_two().map(|c| c / 2).unwrap_or(2) as u64;

		let current_block = System::block_number()
			.saturated_into::<u64>()
			// The `System::block_number` is initialized with `n+1`,
			// so the actual block number is `n`.
			.saturating_sub(1);
		let tip = 0;
		let tx_ext: TxExtension = (
			frame_system::AuthorizeCall::<Runtime>::new(),
			frame_system::CheckNonZeroSender::<Runtime>::new(),
			frame_system::CheckSpecVersion::<Runtime>::new(),
			frame_system::CheckTxVersion::<Runtime>::new(),
			frame_system::CheckGenesis::<Runtime>::new(),
			frame_system::CheckMortality::<Runtime>::from(generic::Era::mortal(
				period,
				current_block,
			)),
			frame_system::CheckNonce::<Runtime>::from(nonce),
			frame_system::CheckWeight::<Runtime>::new(),
			pallet_transaction_payment::ChargeTransactionPayment::<Runtime>::from(tip),
			claims::PrevalidateAttests::<Runtime>::new(),
			frame_metadata_hash_extension::CheckMetadataHash::new(false),
		);
		let raw_payload = SignedPayload::new(call, tx_ext)
			.map_err(|e| {
				log::warn!(target: LOG_TARGET, "Unable to create signed payload: {e:?}");
			})
			.ok()?;
		let signature = raw_payload.using_encoded(|payload| C::sign(payload, public))?;
		let (call, tx_ext, _) = raw_payload.deconstruct();
		let address = <Runtime as frame_system::Config>::Lookup::unlookup(account);
		let transaction = UncheckedExtrinsic::new_signed(call, address, signature, tx_ext);
		Some(transaction)
	}
}

parameter_types! {
	// Deposit for a parathread (on-demand parachain)
	pub const ParathreadDeposit: Balance = 500 * DOLLARS;
	pub const MaxRetries: u32 = 3;
}

parameter_types! {
	pub Prefix: &'static [u8] = b"Pay DOTs to the Polkadot account:";
}

impl claims::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type VestingSchedule = Vesting;
	type Prefix = Prefix;
	/// Only Root can move a claim.
	type MoveClaimOrigin = EnsureRoot<AccountId>;
	type WeightInfo = weights::polkadot_runtime_common_claims::WeightInfo<Runtime>;
}

parameter_types! {
	pub const MinVestedTransfer: Balance = DOLLARS;
	pub UnvestedFundsAllowedWithdrawReasons: WithdrawReasons =
		WithdrawReasons::except(WithdrawReasons::TRANSFER | WithdrawReasons::RESERVE);
}

impl pallet_vesting::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type BlockNumberToBalance = ConvertInto;
	type MinVestedTransfer = MinVestedTransfer;
	type WeightInfo = weights::pallet_vesting::WeightInfo<Runtime>;
	type UnvestedFundsAllowedWithdrawReasons = UnvestedFundsAllowedWithdrawReasons;
	type BlockNumberProvider = System;
	const MAX_VESTING_SCHEDULES: u32 = 28;
}

impl pallet_utility::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type RuntimeCall = RuntimeCall;
	type PalletsOrigin = OriginCaller;
	type WeightInfo = weights::pallet_utility::WeightInfo<Runtime>;
}

parameter_types! {
	// One storage item; key size is 32; value is size 4+4+16+32 bytes = 56 bytes.
	pub const DepositBase: Balance = deposit(1, 88);
	// Additional storage item size of 32 bytes.
	pub const DepositFactor: Balance = deposit(0, 32);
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

parameter_types! {
	// One storage item; key size 32, value size 8; .
	pub const ProxyDepositBase: Balance = deposit(1, 8);
	// Additional storage item size of 33 bytes.
	pub const ProxyDepositFactor: Balance = deposit(0, 33);
	pub const MaxProxies: u16 = 32;
	pub const AnnouncementDepositBase: Balance = deposit(1, 8);
	pub const AnnouncementDepositFactor: Balance = deposit(0, 66);
	pub const MaxPending: u16 = 32;
}

/// Transparent wrapper around the actual [`ProxyType`].
///
/// This is done to have [`ProxyType`] declared in a different crate (constants) and being able to
/// implement [`InstanceFilter`] in this crate.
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
	Default,
)]
pub struct TransparentProxyType<T>(pub T);

impl From<TransparentProxyType<ProxyType>> for ProxyType {
	fn from(transparent_proxy_type: TransparentProxyType<ProxyType>) -> Self {
		transparent_proxy_type.0
	}
}

impl<T: scale_info::TypeInfo> scale_info::TypeInfo for TransparentProxyType<T> {
	type Identity = T::Identity;

	fn type_info() -> scale_info::Type {
		T::type_info()
	}
}

macro_rules! auctions_calls {
	() => {
		auctions::Call::new_auction { .. } |
			auctions::Call::bid { .. } |
			auctions::Call::cancel_auction { .. }
	};
}

macro_rules! babe_calls {
	() => {
		pallet_babe::Call::report_equivocation { .. } |
			pallet_babe::Call::report_equivocation_unsigned { .. } |
			pallet_babe::Call::plan_config_change { .. }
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
		claims::Call::claim { .. } |
			claims::Call::mint_claim { .. } |
			claims::Call::claim_attest { .. } |
			claims::Call::attest { .. } |
			claims::Call::move_claim { .. }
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

macro_rules! crowdloan_calls {
	() => {
		crowdloan::Call::create { .. } |
			crowdloan::Call::contribute { .. } |
			crowdloan::Call::withdraw { .. } |
			crowdloan::Call::refund { .. } |
			crowdloan::Call::dissolve { .. } |
			crowdloan::Call::edit { .. } |
			crowdloan::Call::add_memo { .. } |
			crowdloan::Call::poke { .. } |
			crowdloan::Call::contribute_all { .. }
	};
}

macro_rules! fast_unstake_calls {
	() => {
		pallet_fast_unstake::Call::register_fast_unstake { .. } |
			pallet_fast_unstake::Call::deregister { .. } |
			pallet_fast_unstake::Call::control { .. }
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

macro_rules! grandpa_calls {
	() => {
		pallet_grandpa::Call::report_equivocation { .. } |
			pallet_grandpa::Call::report_equivocation_unsigned { .. } |
			pallet_grandpa::Call::note_stalled { .. }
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

macro_rules! paras_registrar_calls {
	() => {
		paras_registrar::Call::register { .. } |
			paras_registrar::Call::force_register { .. } |
			paras_registrar::Call::deregister { .. } |
			paras_registrar::Call::swap { .. } |
			paras_registrar::Call::remove_lock { .. } |
			paras_registrar::Call::reserve { .. } |
			paras_registrar::Call::add_lock { .. } |
			paras_registrar::Call::schedule_code_upgrade { .. } |
			paras_registrar::Call::set_current_head { .. }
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

macro_rules! slots_calls {
	() => {
		slots::Call::force_lease { .. } |
			slots::Call::clear_all_leases { .. } |
			slots::Call::trigger_onboard { .. }
	};
}

macro_rules! staking_calls {
	() => {
		pallet_staking::Call::bond { .. } |
			pallet_staking::Call::bond_extra { .. } |
			pallet_staking::Call::unbond { .. } |
			pallet_staking::Call::withdraw_unbonded { .. } |
			pallet_staking::Call::validate { .. } |
			pallet_staking::Call::nominate { .. } |
			pallet_staking::Call::chill { .. } |
			pallet_staking::Call::set_payee { .. } |
			pallet_staking::Call::set_controller { .. } |
			pallet_staking::Call::set_validator_count { .. } |
			pallet_staking::Call::increase_validator_count { .. } |
			pallet_staking::Call::scale_validator_count { .. } |
			pallet_staking::Call::force_no_eras { .. } |
			pallet_staking::Call::force_new_era { .. } |
			pallet_staking::Call::set_invulnerables { .. } |
			pallet_staking::Call::force_unstake { .. } |
			pallet_staking::Call::force_new_era_always { .. } |
			pallet_staking::Call::cancel_deferred_slash { .. } |
			pallet_staking::Call::payout_stakers { .. } |
			pallet_staking::Call::rebond { .. } |
			pallet_staking::Call::reap_stash { .. } |
			pallet_staking::Call::kick { .. } |
			pallet_staking::Call::set_staking_configs { .. } |
			pallet_staking::Call::chill_other { .. } |
			pallet_staking::Call::force_apply_min_commission { .. } |
			pallet_staking::Call::set_min_commission { .. } |
			pallet_staking::Call::payout_stakers_by_page { .. } |
			pallet_staking::Call::update_payee { .. } |
			pallet_staking::Call::deprecate_controller_batch { .. } |
			pallet_staking::Call::restore_ledger { .. } |
			pallet_staking::Call::migrate_currency { .. } |
			pallet_staking::Call::manual_slash { .. }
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

impl InstanceFilter<RuntimeCall> for TransparentProxyType<ProxyType> {
	fn filter(&self, c: &RuntimeCall) -> bool {
		match self.0 {
			ProxyType::Any => true,
			ProxyType::NonTransfer => matches!(
				c,
				RuntimeCall::System(frame_system_calls!()) |
				RuntimeCall::Scheduler(scheduler_calls!()) |
				RuntimeCall::Babe(babe_calls!()) |
				RuntimeCall::Timestamp(timestamp_calls!()) |
				RuntimeCall::Indices(pallet_indices::Call::claim{..}) |
				RuntimeCall::Indices(pallet_indices::Call::free{..}) |
				RuntimeCall::Indices(pallet_indices::Call::freeze{..}) |
				// Specifically omitting Indices `transfer`, `force_transfer`
				// Specifically omitting the entire Balances pallet
				RuntimeCall::Staking(staking_calls!()) |
				RuntimeCall::Session(session_calls!()) |
				RuntimeCall::Grandpa(grandpa_calls!()) |
				RuntimeCall::Treasury(treasury_calls!()) |
				RuntimeCall::Bounties(bounties_calls!()) |
				RuntimeCall::ChildBounties(child_bounties_calls!()) |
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
				RuntimeCall::Registrar(paras_registrar::Call::register {..}) |
				RuntimeCall::Registrar(paras_registrar::Call::deregister {..}) |
				// Specifically omitting Registrar `swap`
				RuntimeCall::Registrar(paras_registrar::Call::reserve {..}) |
				RuntimeCall::Crowdloan(crowdloan_calls!()) |
				RuntimeCall::Slots(slots_calls!()) |
				RuntimeCall::Auctions(auctions_calls!()) | // Specifically omitting the entire XCM Pallet
				RuntimeCall::VoterList(bags_list_calls!()) |
				RuntimeCall::NominationPools(nomination_pools_calls!()) |
				RuntimeCall::FastUnstake(fast_unstake_calls!())
			),
			ProxyType::Governance => matches!(
				c,
				RuntimeCall::Treasury(treasury_calls!()) |
					RuntimeCall::Bounties(bounties_calls!()) |
					RuntimeCall::Utility(utility_calls!()) |
					RuntimeCall::ChildBounties(child_bounties_calls!()) |
					RuntimeCall::ConvictionVoting(conviction_voting_calls!()) |
					RuntimeCall::Referenda(referenda_calls!()) |
					RuntimeCall::Whitelist(whitelist_calls!())
			),
			ProxyType::Staking => matches!(
				c,
				RuntimeCall::Staking(staking_calls!()) |
					RuntimeCall::Session(session_calls!()) |
					RuntimeCall::Utility(utility_calls!()) |
					RuntimeCall::FastUnstake(fast_unstake_calls!()) |
					RuntimeCall::VoterList(bags_list_calls!()) |
					RuntimeCall::NominationPools(nomination_pools_calls!())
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
			ProxyType::Auction => matches!(
				c,
				RuntimeCall::Auctions(auctions_calls!()) |
					RuntimeCall::Crowdloan(crowdloan_calls!()) |
					RuntimeCall::Registrar(paras_registrar_calls!()) |
					RuntimeCall::Slots(slots_calls!())
			),
			ProxyType::ParaRegistration => matches!(
				c,
				RuntimeCall::Registrar(paras_registrar::Call::reserve { .. }) |
					RuntimeCall::Registrar(paras_registrar::Call::register { .. }) |
					RuntimeCall::Utility(pallet_utility::Call::batch { .. }) |
					RuntimeCall::Utility(pallet_utility::Call::batch_all { .. }) |
					RuntimeCall::Utility(pallet_utility::Call::force_batch { .. }) |
					RuntimeCall::Proxy(pallet_proxy::Call::remove_proxy { .. })
			),
		}
	}

	fn is_superset(&self, o: &Self) -> bool {
		match (self.0, o.0) {
			(x, y) if x == y => true,
			(ProxyType::Any, _) => true,
			(_, ProxyType::Any) => false,
			// `Auction` admits `Registrar::swap`; `NonTransfer` omits it on purpose.
			(ProxyType::NonTransfer, ProxyType::Auction) => false,
			(ProxyType::NonTransfer, _) => true,
			_ => false,
		}
	}
}

impl pallet_proxy::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type RuntimeCall = RuntimeCall;
	type Currency = Balances;
	type ProxyType = TransparentProxyType<ProxyType>;
	type ProxyDepositBase = ProxyDepositBase;
	type ProxyDepositFactor = ProxyDepositFactor;
	type MaxProxies = MaxProxies;
	type WeightInfo = weights::pallet_proxy::WeightInfo<Runtime>;
	type MaxPending = MaxPending;
	type CallHasher = BlakeTwo256;
	type AnnouncementDepositBase = AnnouncementDepositBase;
	type AnnouncementDepositFactor = AnnouncementDepositFactor;
	type BlockNumberProvider = System;
}

impl parachains_origin::Config for Runtime {}

impl parachains_configuration::Config for Runtime {
	type WeightInfo = weights::runtime_parachains_configuration::WeightInfo<Runtime>;
}

impl parachains_shared::Config for Runtime {
	type DisabledValidators = Session;
}

impl parachains_session_info::Config for Runtime {
	type ValidatorSet = Historical;
}

impl parachains_inclusion::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type DisputesHandler = ParasDisputes;
	type RewardValidators = parachains_reward_points::RewardValidatorsWithEraPoints<
		Runtime,
		StakingAhClient,
		ConstU32<20>,
	>;
	type MessageQueue = MessageQueue;
	type WeightInfo = weights::runtime_parachains_inclusion::WeightInfo<Runtime>;
}

parameter_types! {
	pub const ParasUnsignedPriority: TransactionPriority = TransactionPriority::MAX;
}

impl parachains_paras::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type WeightInfo = weights::runtime_parachains_paras::WeightInfo<Runtime>;
	type UnsignedPriority = ParasUnsignedPriority;
	type QueueFootprinter = ParaInclusion;
	type NextSessionRotation = Babe;
	type OnNewHead = Registrar;
	type AssignCoretime = ParaScheduler;
	type Fungible = Balances;
	// Per day the cooldown is removed earlier, it should cost 5000.
	type CooldownRemovalMultiplier = ConstUint<{ 5000 * UNITS / DAYS as u128 }>;
	type AuthorizeCurrentCodeOrigin = EnsureRoot<AccountId>;
}

parameter_types! {
	/// Amount of weight that can be spent per block to service messages.
	///
	/// # WARNING
	///
	/// This is not a good value for para-chains since the `Scheduler` already uses up to 80% block weight.
	pub MessageQueueServiceWeight: Weight = Perbill::from_percent(20) * BlockWeights::get().max_block;
	pub MessageQueueIdleServiceWeight: Weight = Perbill::from_percent(20) * BlockWeights::get().max_block;
	pub const MessageQueueHeapSize: u32 = 65_536;
	pub const MessageQueueMaxStale: u32 = 8;
}

/// Message processor to handle any messages that were enqueued into the `MessageQueue` pallet.
pub struct MessageProcessor;
impl ProcessMessage for MessageProcessor {
	type Origin = AggregateMessageOrigin;

	fn process_message(
		message: &[u8],
		origin: Self::Origin,
		meter: &mut WeightMeter,
		id: &mut [u8; 32],
	) -> Result<bool, ProcessMessageError> {
		let para = match origin {
			AggregateMessageOrigin::Ump(UmpQueueId::Para(para)) => para,
		};
		xcm_builder::ProcessXcmMessage::<
			Junction,
			xcm_executor::XcmExecutor<xcm_config::XcmConfig>,
			RuntimeCall,
		>::process_message(message, Junction::Parachain(para.into()), meter, id)
	}
}

impl pallet_message_queue::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Size = u32;
	type HeapSize = MessageQueueHeapSize;
	type MaxStale = MessageQueueMaxStale;
	type ServiceWeight = MessageQueueServiceWeight;
	#[cfg(not(feature = "runtime-benchmarks"))]
	type MessageProcessor = MessageProcessor;
	#[cfg(feature = "runtime-benchmarks")]
	type MessageProcessor =
		pallet_message_queue::mock_helpers::NoopMessageProcessor<AggregateMessageOrigin>;
	type QueueChangeHandler = ParaInclusion;
	type QueuePausedQuery = ();
	type WeightInfo = weights::pallet_message_queue::WeightInfo<Runtime>;
	type IdleMaxServiceWeight = MessageQueueIdleServiceWeight;
}

impl parachains_dmp::Config for Runtime {
	type WeightInfo = weights::runtime_parachains_dmp::WeightInfo<Runtime>;
}

parameter_types! {
	pub const HrmpChannelSizeAndCapacityWithSystemRatio: Percent = Percent::from_percent(100);
}

impl parachains_hrmp::Config for Runtime {
	type RuntimeOrigin = RuntimeOrigin;
	type RuntimeEvent = RuntimeEvent;
	type DepositProvider = Hrmp;
	type ChannelManager = EitherOfDiverse<
		EitherOf<EnsureRoot<Self::AccountId>, GeneralAdmin>,
		EnsureXcm<IsVoiceOfBody<AssetHubLocation, GeneralAdminBodyId>>,
	>;
	type Currency = Balances;
	// Use the `HrmpChannelSizeAndCapacityWithSystemRatio` ratio from the actual active
	// `HostConfiguration` configuration for `hrmp_channel_max_message_size` and
	// `hrmp_channel_max_capacity`.
	type DefaultChannelSizeAndCapacityWithSystem = ActiveConfigHrmpChannelSizeAndCapacityRatio<
		Runtime,
		HrmpChannelSizeAndCapacityWithSystemRatio,
	>;
	type WeightInfo = weights::runtime_parachains_hrmp::WeightInfo<Self>;
	type VersionWrapper = XcmPallet;
}

impl parachains_paras_inherent::Config for Runtime {
	type WeightInfo = weights::runtime_parachains_paras_inherent::WeightInfo<Runtime>;
}

impl parachains_scheduler::Config for Runtime {}

parameter_types! {
	pub const BrokerId: u32 = system_parachain::BROKER_ID;
	pub const BrokerPalletId: PalletId = PalletId(*b"py/broke");
	pub MaxXcmTransactWeight: Weight = Weight::from_parts(
		250 * WEIGHT_REF_TIME_PER_MICROS,
		20 * WEIGHT_PROOF_SIZE_PER_KB
	);
}

pub struct BrokerPot;
impl Get<InteriorLocation> for BrokerPot {
	fn get() -> InteriorLocation {
		Junction::AccountId32 { network: None, id: BrokerPalletId::get().into_account_truncating() }
			.into()
	}
}

impl coretime::Config for Runtime {
	type RuntimeOrigin = RuntimeOrigin;
	type RuntimeEvent = RuntimeEvent;
	type BrokerId = BrokerId;
	type WeightInfo = weights::runtime_parachains_coretime::WeightInfo<Runtime>;
	type SendXcm = crate::xcm_config::XcmRouter;
	type MaxXcmTransactWeight = MaxXcmTransactWeight;
	type BrokerPotLocation = BrokerPot;
	type AssetTransactor = crate::xcm_config::LocalAssetTransactor;
	type AccountToLocation = xcm_builder::AliasesIntoAccountId32<
		xcm_config::ThisNetwork,
		<Runtime as frame_system::Config>::AccountId,
	>;
}

parameter_types! {
	pub const OnDemandTrafficDefaultValue: FixedU128 = FixedU128::from_u32(1);
	pub const MaxHistoricalRevenue: BlockNumber = 2 * system_parachain::coretime::TIMESLICE_PERIOD;
	pub const OnDemandPalletId: PalletId = PalletId(*b"py/ondmd");
}

impl parachains_on_demand::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type TrafficDefaultValue = OnDemandTrafficDefaultValue;
	type WeightInfo = weights::runtime_parachains_on_demand::WeightInfo<Runtime>;
	type MaxHistoricalRevenue = MaxHistoricalRevenue;
	type PalletId = OnDemandPalletId;
}

impl parachains_initializer::Config for Runtime {
	type Randomness = pallet_babe::RandomnessFromOneEpochAgo<Runtime>;
	type ForceOrigin = EnsureRoot<AccountId>;
	type WeightInfo = weights::runtime_parachains_initializer::WeightInfo<Runtime>;
	type CoretimeOnNewSession = Coretime;
}

impl parachains_disputes::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type RewardValidators = parachains_reward_points::RewardValidatorsWithEraPoints<
		Runtime,
		StakingAhClient,
		ConstU32<20>,
	>;
	type SlashingHandler = parachains_slashing::SlashValidatorsForDisputes<ParasSlashing>;
	type WeightInfo = weights::runtime_parachains_disputes::WeightInfo<Runtime>;
}

impl parachains_slashing::Config for Runtime {
	type KeyOwnerProofSystem = Historical;
	type KeyOwnerProof =
		<Self::KeyOwnerProofSystem as KeyOwnerProofSystem<(KeyTypeId, ValidatorId)>>::Proof;
	type KeyOwnerIdentification = <Self::KeyOwnerProofSystem as KeyOwnerProofSystem<(
		KeyTypeId,
		ValidatorId,
	)>>::IdentificationTuple;
	type HandleReports = parachains_slashing::SlashingReportHandler<
		Self::KeyOwnerIdentification,
		Offences,
		ReportLongevity,
	>;
	type WeightInfo = weights::runtime_parachains_disputes_slashing::WeightInfo<Runtime>;
	type BenchmarkingConfig = parachains_slashing::BenchConfig<1000>;
}

parameter_types! {
	// Mostly arbitrary deposit price, but should provide an adequate incentive not to spam reserve
	// `ParaId`s.
	pub const ParaDeposit: Balance = 100 * DOLLARS;
	pub const ParaDataByteDeposit: Balance = deposit(0, 1);
}

impl paras_registrar::Config for Runtime {
	type RuntimeOrigin = RuntimeOrigin;
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type OnSwap = (Crowdloan, Slots, SwapLeases);
	type ParaDeposit = ParaDeposit;
	type DataDepositPerByte = ParaDataByteDeposit;
	type WeightInfo = weights::polkadot_runtime_common_paras_registrar::WeightInfo<Runtime>;
}

parameter_types! {
	// 12 weeks = 3 months per lease period -> 8 lease periods ~ 2 years
	pub LeasePeriod: BlockNumber = prod_or_fast!(12 * WEEKS, 12 * WEEKS, "DOT_LEASE_PERIOD");
	// Polkadot Genesis was on May 26, 2020.
	// Target Parachain Onboarding Date: Dec 15, 2021.
	// Difference is 568 days.
	// We want a lease period to start on the target onboarding date.
	// 568 % (12 * 7) = 64 day offset
	pub LeaseOffset: BlockNumber = prod_or_fast!(64 * DAYS, 0, "DOT_LEASE_OFFSET");
}

impl slots::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type Registrar = Registrar;
	type LeasePeriod = LeasePeriod;
	type LeaseOffset = LeaseOffset;
	type ForceOrigin = EitherOf<EnsureRoot<Self::AccountId>, LeaseAdmin>;
	type WeightInfo = weights::polkadot_runtime_common_slots::WeightInfo<Runtime>;
}

parameter_types! {
	pub const CrowdloanId: PalletId = PalletId(*b"py/cfund");
	// Accounts for 10_000 contributions, each using 48 bytes (16 bytes for balance, and 32 bytes
	// for a memo).
	pub const SubmissionDeposit: Balance = deposit(1, 480_000);
	// The minimum crowdloan contribution.
	pub const MinContribution: Balance = 5 * DOLLARS;
	pub const RemoveKeysLimit: u32 = 1000;
	// Allow 32 bytes for an additional memo to a crowdloan.
	pub const MaxMemoLength: u8 = 32;
}

impl crowdloan::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type PalletId = CrowdloanId;
	type SubmissionDeposit = SubmissionDeposit;
	type MinContribution = MinContribution;
	type RemoveKeysLimit = RemoveKeysLimit;
	type Registrar = Registrar;
	type Auctioneer = Auctions;
	type MaxMemoLength = MaxMemoLength;
	type WeightInfo = weights::polkadot_runtime_common_crowdloan::WeightInfo<Runtime>;
}

parameter_types! {
	// The average auction is 7 days long, so this will be 70% for ending period.
	// 5 Days = 72000 Blocks @ 6 sec per block
	pub const EndingPeriod: BlockNumber = 5 * DAYS;
	// ~ 1000 samples per day -> ~ 20 blocks per sample -> 2 minute samples
	pub const SampleLength: BlockNumber = 2 * MINUTES;
}

impl auctions::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Leaser = Slots;
	type Registrar = Registrar;
	type EndingPeriod = EndingPeriod;
	type SampleLength = SampleLength;
	type Randomness = pallet_babe::RandomnessFromOneEpochAgo<Runtime>;
	type InitiateOrigin = EitherOf<EnsureRoot<Self::AccountId>, AuctionAdmin>;
	type WeightInfo = weights::polkadot_runtime_common_auctions::WeightInfo<Runtime>;
}

parameter_types! {
	pub const PoolsPalletId: PalletId = PalletId(*b"py/nopls");
	// Allow pools that got slashed up to 90% to remain operational.
	pub const MaxPointsToBalance: u8 = 10;
	/// Maximum number of era-keyed unbonding sub-pools (`SubPools::with_era`) per pool: the bonding
	/// duration plus 4 eras during which an unlocked sub-pool keeps its own points-to-balance ratio
	/// before it is merged into `SubPools::no_era`.
	pub NominationPoolsMaxUnbondingPools: u32 = BondingDuration::get().saturating_add(4);
}

impl pallet_nomination_pools::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type RuntimeFreezeReason = RuntimeFreezeReason;
	type RewardCounter = FixedU128;
	type BalanceToU256 = polkadot_runtime_common::BalanceToU256;
	type U256ToBalance = polkadot_runtime_common::U256ToBalance;
	type StakeAdapter =
		pallet_nomination_pools::adapter::DelegateStake<Self, Staking, DelegatedStaking>;
	type MaxUnbondingPools = NominationPoolsMaxUnbondingPools;
	type MaxMetadataLen = frame_support::traits::ConstU32<256>;
	// we use the same number of allowed unlocking chunks as with staking.
	type MaxUnbonding = <Self as pallet_staking::Config>::MaxUnlockingChunks;
	type PalletId = PoolsPalletId;
	type MaxPointsToBalance = MaxPointsToBalance;
	type WeightInfo = weights::pallet_nomination_pools::WeightInfo<Self>;
	type AdminOrigin = EitherOf<EnsureRoot<AccountId>, StakingAdmin>;
	type Filter = pallet_staking::AllStakers<Runtime>;
	type BlockNumberProvider = System;
}

parameter_types! {
	pub const DelegatedStakingPalletId: PalletId = PalletId(*b"py/dlstk");
	pub const SlashRewardFraction: Perbill = Perbill::from_percent(1);
}

impl pallet_delegated_staking::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type PalletId = DelegatedStakingPalletId;
	type Currency = Balances;
	type OnSlash = AccumulateForward;
	type SlashRewardFraction = SlashRewardFraction;
	type RuntimeHoldReason = RuntimeHoldReason;
	type CoreStaking = Staking;
}

/// Dynamic params that can be adjusted at runtime.
#[dynamic_params(RuntimeParameters, pallet_parameters::Parameters::<Runtime>)]
pub mod dynamic_params {
	use super::*;

	/// Parameters used by `pallet-staking-async-ah-client`.
	#[dynamic_pallet_params]
	#[codec(index = 0)]
	pub mod ah_client {
		/// Minimum size of the validator set that the relay chain will accept from Asset Hub.
		#[codec(index = 0)]
		pub static MinimumValidatorSetSize: u32 = 250;
	}
}

#[cfg(feature = "runtime-benchmarks")]
impl Default for RuntimeParameters {
	fn default() -> Self {
		RuntimeParameters::AhClient(dynamic_params::ah_client::Parameters::MinimumValidatorSetSize(
			dynamic_params::ah_client::MinimumValidatorSetSize,
			Some(250),
		))
	}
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
			AhClient(_) => EitherOfDiverse::<
				// either local root or StakingAdmin, or same from OpenGov on AH
				EitherOf<EnsureRoot<AccountId>, StakingAdmin>,
				EnsureXcm<IsVoiceOfBody<AssetHubLocation, StakingAdminBodyId>>,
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

impl ah_client::Config for Runtime {
	type CurrencyBalance = Balance;
	type AssetHubOrigin =
		frame_support::traits::EitherOfDiverse<EnsureRoot<AccountId>, EnsureAssetHub>;
	type AdminOrigin = EnsureRoot<AccountId>;
	type SessionInterface = Session;
	type SendToAssetHub = StakingXcmToAssetHub;
	type MinimumValidatorSetSize = dynamic_params::ah_client::MinimumValidatorSetSize;
	type UnixTime = Timestamp;
	type PointsPerBlock = ConstU32<20>;
	type MaxOffenceBatchSize = ConstU32<32>;
	type Fallback = Staking;
	type MaximumValidatorsWithPoints = ConstU32<{ MaxActiveValidators::get() * 2 }>;
	// Session length is 4h, we retry for about 6m.
	type MaxSessionReportRetries = ConstU32<64>;
}

pub struct EnsureAssetHub;
impl frame_support::traits::EnsureOrigin<RuntimeOrigin> for EnsureAssetHub {
	type Success = ();
	fn try_origin(o: RuntimeOrigin) -> Result<Self::Success, RuntimeOrigin> {
		match <RuntimeOrigin as Into<Result<parachains_origin::Origin, RuntimeOrigin>>>::into(
			o.clone(),
		) {
			Ok(parachains_origin::Origin::Parachain(id))
				if id == polkadot_runtime_constants::system_parachain::ASSET_HUB_ID.into() =>
				Ok(()),
			_ => Err(o),
		}
	}

	#[cfg(feature = "runtime-benchmarks")]
	fn try_successful_origin() -> Result<RuntimeOrigin, ()> {
		Ok(RuntimeOrigin::root())
	}
}

#[derive(Encode, Decode)]
enum AssetHubRuntimePallets<AccountId> {
	// Audit: `StakingRcClient` in asset-hub-polkadot
	#[codec(index = 84)]
	RcClient(RcClientCalls<AccountId>),
}

#[derive(Encode, Decode)]
enum RcClientCalls<AccountId> {
	#[codec(index = 0)]
	RelaySessionReport(rc_client::SessionReport<AccountId>),
	#[codec(index = 1)]
	RelayNewOffencePaged(Vec<(SessionIndex, rc_client::Offence<AccountId>)>),
}

pub struct SessionReportToXcm;
impl Convert<rc_client::SessionReport<AccountId>, Xcm<()>> for SessionReportToXcm {
	fn convert(a: rc_client::SessionReport<AccountId>) -> Xcm<()> {
		Xcm(vec![
			Instruction::UnpaidExecution {
				weight_limit: WeightLimit::Unlimited,
				check_origin: None,
			},
			Instruction::Transact {
				origin_kind: OriginKind::Superuser,
				fallback_max_weight: None,
				call: AssetHubRuntimePallets::RcClient(RcClientCalls::RelaySessionReport(a))
					.encode()
					.into(),
			},
		])
	}
}

pub struct QueuedOffenceToXcm;
impl Convert<Vec<ah_client::QueuedOffenceOf<Runtime>>, Xcm<()>> for QueuedOffenceToXcm {
	fn convert(offences: Vec<ah_client::QueuedOffenceOf<Runtime>>) -> Xcm<()> {
		Xcm(vec![
			Instruction::UnpaidExecution {
				weight_limit: WeightLimit::Unlimited,
				check_origin: None,
			},
			Instruction::Transact {
				origin_kind: OriginKind::Superuser,
				fallback_max_weight: None,
				call: AssetHubRuntimePallets::RcClient(RcClientCalls::RelayNewOffencePaged(
					offences,
				))
				.encode()
				.into(),
			},
		])
	}
}

pub struct StakingXcmToAssetHub;
impl ah_client::SendToAssetHub for StakingXcmToAssetHub {
	type AccountId = AccountId;

	fn relay_session_report(
		session_report: rc_client::SessionReport<Self::AccountId>,
	) -> Result<(), ()> {
		rc_client::XCMSender::<
			xcm_config::XcmRouter,
			AssetHubLocation,
			rc_client::SessionReport<AccountId>,
			SessionReportToXcm,
		>::send(session_report)
	}

	fn relay_new_offence_paged(
		offences: Vec<ah_client::QueuedOffenceOf<Runtime>>,
	) -> Result<(), ()> {
		rc_client::XCMSender::<
			xcm_config::XcmRouter,
			AssetHubLocation,
			Vec<ah_client::QueuedOffenceOf<Runtime>>,
			QueuedOffenceToXcm,
		>::send(offences)
	}
}

/// The [frame_support::traits::tokens::ConversionFromAssetBalance] implementation provided by the
/// `AssetRate` pallet instance.
///
/// With additional decoration to identify different IDs/locations of native asset and provide a
/// one-to-one balance conversion for them.
pub type AssetRateWithNative = UnityOrOuterConversion<
	ContainsLocationParts<
		FromContains<
			xcm_builder::IsChildSystemParachain<ParaId>,
			xcm_builder::IsParentsOnly<ConstU8<1>>,
		>,
	>,
	AssetRate,
>;

impl pallet_asset_rate::Config for Runtime {
	type WeightInfo = weights::pallet_asset_rate::WeightInfo<Runtime>;
	type RuntimeEvent = RuntimeEvent;
	type CreateOrigin = EitherOfDiverse<EnsureRoot<AccountId>, Treasurer>;
	type RemoveOrigin = EitherOfDiverse<EnsureRoot<AccountId>, Treasurer>;
	type UpdateOrigin = EitherOfDiverse<EnsureRoot<AccountId>, Treasurer>;
	type Currency = Balances;
	type AssetKind = <Runtime as pallet_treasury::Config>::AssetKind;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = polkadot_runtime_common::impls::benchmarks::AssetRateArguments;
}
/// Notify the `coretime` pallet when a lease swap occurs.
pub struct SwapLeases;
impl OnSwap for SwapLeases {
	fn on_swap(one: ParaId, other: ParaId) {
		coretime::Pallet::<Runtime>::on_legacy_lease_swap(one, other);
	}
}

impl pallet_rc_migrator::Config for Runtime {
	type RuntimeOrigin = RuntimeOrigin;
	type Currency = Balances;
}

construct_runtime! {
	pub enum Runtime
		{
		// Basic stuff; balances is uncallable initially.
		System: frame_system = 0,
		Scheduler: pallet_scheduler = 1,
		Preimage: pallet_preimage = 10,

		// Babe must be before session.
		Babe: pallet_babe = 2,

		Timestamp: pallet_timestamp = 3,
		Indices: pallet_indices = 4,
		Balances: pallet_balances = 5,
		TransactionPayment: pallet_transaction_payment = 32,

		// Consensus support.
		// Authorship must be before session in order to note author in the correct session and era
		// for staking.
		Authorship: pallet_authorship = 6,
		Staking: pallet_staking = 7,
		Offences: pallet_offences = 8,
		Historical: session_historical = 33,

		Session: pallet_session = 9,
		Grandpa: pallet_grandpa = 11,
		AuthorityDiscovery: pallet_authority_discovery = 13,

		// OpenGov stuff.
		Treasury: pallet_treasury = 19,
		ConvictionVoting: pallet_conviction_voting = 20,
		Referenda: pallet_referenda = 21,
		Origins: pallet_custom_origins = 22,
		Whitelist: pallet_whitelist = 23,

		// Claims. Usable initially.
		Claims: claims = 24,
		// Vesting. Usable initially, but removed once all vesting is finished.
		Vesting: pallet_vesting = 25,
		// Cunning utilities. Usable initially.
		Utility: pallet_utility = 26,

		// Identity: pallet_identity = 28, (removed post 1.2.8)

		// Proxy module. Late addition.
		Proxy: pallet_proxy = 29,

		// Multisig dispatch. Late addition.
		Multisig: pallet_multisig = 30,

		// Bounties modules.
		Bounties: pallet_bounties = 34,
		ChildBounties: pallet_child_bounties = 38,

		// Staking 36-40s, see also Staking, Offences, Historical and Session
		// ElectionProviderMultiPhase: pallet_election_provider_multi_phase = 36, (removed)
		VoterList: pallet_bags_list::<Instance1> = 37,
		NominationPools: pallet_nomination_pools = 39,
		FastUnstake: pallet_fast_unstake = 40,
		DelegatedStaking: pallet_delegated_staking = 41,
		StakingAhClient: pallet_staking_async_ah_client = 42,

		// Dynamic, configurable parameters.
		Parameters: pallet_parameters = 46,

		AccumulateForward: pallet_accumulate_and_forward = 49,

		// Parachains pallets. Start indices at 50 to leave room.
		ParachainsOrigin: parachains_origin = 50,
		Configuration: parachains_configuration = 51,
		ParasShared: parachains_shared = 52,
		ParaInclusion: parachains_inclusion = 53,
		ParaInherent: parachains_paras_inherent = 54,
		ParaScheduler: parachains_scheduler = 55,
		Paras: parachains_paras = 56,
		Initializer: parachains_initializer = 57,
		Dmp: parachains_dmp = 58,
		// Ump 59
		Hrmp: parachains_hrmp = 60,
		ParaSessionInfo: parachains_session_info = 61,
		ParasDisputes: parachains_disputes = 62,
		ParasSlashing: parachains_slashing = 63,
		OnDemand: parachains_on_demand = 64,

		// Parachain Onboarding Pallets. Start indices at 70 to leave room.
		Registrar: paras_registrar = 70,
		Slots: slots = 71,
		Auctions: auctions = 72,
		Crowdloan: crowdloan = 73,
		Coretime: coretime = 74,

		// Pallet for sending XCM.
		XcmPallet: pallet_xcm = 99,

		// Generalized message queue
		MessageQueue: pallet_message_queue = 100,

		// Asset rate.
		AssetRate: pallet_asset_rate = 101,

		// Multi-block migrations.
		MultiBlockMigrations: pallet_migrations = 102,

		// BEEFY Bridges support.
		Beefy: pallet_beefy = 200,
		// MMR leaf construction must be after session in order to have a leaf's next_auth_set
		// refer to block<N>. See issue #160 for details.
		Mmr: pallet_mmr = 201,
		BeefyMmrLeaf: pallet_beefy_mmr = 202,

		// Relay Chain Migrator
		// The pallet must be located below `MessageQueue` to get the XCM message acknowledgements
		// from Asset Hub before we get the `RcMigrator` `on_initialize` executed.
		RcMigrator: pallet_rc_migrator = 255,
		// AHM v2 migrator. Below `MessageQueue` for the same reason as `RcMigrator`: its
		// `on_initialize` has to see the block's inbound messages.
		#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
		Rc2Migrator: pallet_rc2_migrator = 254,
	}
}

impl<LocalCall> frame_system::offchain::CreateBare<LocalCall> for Runtime
where
	RuntimeCall: From<LocalCall>,
{
	fn create_bare(call: RuntimeCall) -> UncheckedExtrinsic {
		UncheckedExtrinsic::new_bare(call)
	}
}

/// The address format for describing accounts.
pub type Address = sp_runtime::MultiAddress<AccountId, ()>;
/// Block header type as expected by this runtime.
pub type Header = generic::Header<BlockNumber, BlakeTwo256>;
/// Block type as expected by this runtime.
pub type Block = generic::Block<Header, UncheckedExtrinsic>;
/// A Block signed with a Justification
pub type SignedBlock = generic::SignedBlock<Block>;
/// `BlockId` type as expected by this runtime.
pub type BlockId = generic::BlockId<Block>;
/// The `TransactionExtension` to the basic transaction logic.
pub type TxExtension = (
	frame_system::AuthorizeCall<Runtime>,
	frame_system::CheckNonZeroSender<Runtime>,
	frame_system::CheckSpecVersion<Runtime>,
	frame_system::CheckTxVersion<Runtime>,
	frame_system::CheckGenesis<Runtime>,
	frame_system::CheckMortality<Runtime>,
	frame_system::CheckNonce<Runtime>,
	frame_system::CheckWeight<Runtime>,
	pallet_transaction_payment::ChargeTransactionPayment<Runtime>,
	claims::PrevalidateAttests<Runtime>,
	frame_metadata_hash_extension::CheckMetadataHash<Runtime>,
);

/// The runtime migrations per release.
#[allow(deprecated, missing_docs)]
pub mod migrations {
	use super::*;

	pub mod stale_dmp_queues;

	frame_support::parameter_types! {
		pub const ElectionProviderMultiPhaseName: &'static str = "ElectionProviderMultiPhase";
	}

	/// Remove the `ElectionProviderMultiPhase` pallet's storage. Staking elections run on Asset
	/// Hub, see <https://github.com/polkadot-fellows/runtimes/issues/1309>.
	pub type RemoveElectionProviderMultiPhasePallet = frame_support::migrations::RemovePallet<
		ElectionProviderMultiPhaseName,
		<Runtime as frame_system::Config>::DbWeight,
	>;

	/// Moves the legacy `py/trsry` balance into the accumulation account, which forwards it to the
	/// DAP on Asset Hub. Keeps the ED so the account is not reaped. Idempotent.
	pub struct DrainLegacyTreasuryToAccumulationAccount;

	impl frame_support::traits::OnRuntimeUpgrade for DrainLegacyTreasuryToAccumulationAccount {
		fn on_runtime_upgrade() -> Weight {
			use frame_support::traits::{
				fungible::{Balanced, Inspect},
				tokens::{Fortitude, Precision, Preservation},
				OnUnbalanced,
			};

			let source = Treasury::account_id();
			let amount = <Balances as Inspect<AccountId>>::reducible_balance(
				&source,
				Preservation::Preserve,
				Fortitude::Polite,
			);
			if amount == 0 {
				return <Runtime as frame_system::Config>::DbWeight::get().reads(1);
			}

			match <Balances as Balanced<AccountId>>::withdraw(
				&source,
				amount,
				Precision::Exact,
				Preservation::Preserve,
				Fortitude::Polite,
			) {
				Ok(credit) => {
					<AccumulateForward as OnUnbalanced<_>>::on_unbalanced(credit);
					log::info!(target: "runtime::drain-legacy-treasury", "drained {amount:?}");
				},
				Err(_) => {
					frame_support::defensive!("failed to withdraw from the legacy treasury");
				},
			}

			// The source and accumulation accounts, in `System` and `Balances`.
			<Runtime as frame_system::Config>::DbWeight::get().reads_writes(4, 4)
		}

		#[cfg(feature = "try-runtime")]
		fn pre_upgrade() -> Result<Vec<u8>, sp_runtime::TryRuntimeError> {
			use frame_support::traits::fungible::Inspect;
			// `on_initialize` still pays approvals from the pot, so none may be pending. Treasury
			// and bounty calls are filtered since AHM.
			frame_support::ensure!(
				pallet_treasury::Approvals::<Runtime>::get().is_empty(),
				"the legacy treasury has approved proposals waiting to be paid"
			);
			frame_support::ensure!(
				pallet_bounties::BountyApprovals::<Runtime>::get().is_empty(),
				"the legacy treasury has approved bounties waiting to be funded"
			);
			let accumulated = <Balances as Inspect<AccountId>>::balance(
				&AccumulateForward::accumulation_account(),
			);
			let drainable = <Balances as Inspect<AccountId>>::reducible_balance(
				&Treasury::account_id(),
				frame_support::traits::tokens::Preservation::Preserve,
				frame_support::traits::tokens::Fortitude::Polite,
			);
			Ok((accumulated, drainable).encode())
		}

		#[cfg(feature = "try-runtime")]
		fn post_upgrade(state: Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
			use frame_support::traits::fungible::Inspect;
			let (accumulated, drainable): (Balance, Balance) = Decode::decode(&mut &state[..])
				.map_err(|_| "failed to decode pre-upgrade state")?;
			frame_support::ensure!(
				<Balances as Inspect<AccountId>>::reducible_balance(
					&Treasury::account_id(),
					frame_support::traits::tokens::Preservation::Preserve,
					frame_support::traits::tokens::Fortitude::Polite,
				) == 0,
				"the legacy treasury was not drained"
			);
			frame_support::ensure!(
				<Balances as Inspect<AccountId>>::balance(
					&AccumulateForward::accumulation_account()
				) == accumulated + drainable,
				"the accumulation account did not receive the drained amount"
			);
			Ok(())
		}
	}

	/// Unreleased migrations. Add new ones here:
	pub type Unreleased = (
		RemoveElectionProviderMultiPhasePallet,
		stale_dmp_queues::RemoveStaleDmpQueues,
		DrainLegacyTreasuryToAccumulationAccount,
	);

	/// All migrations that will run on the next runtime upgrade.
	pub type SingleBlockMigrations = Unreleased;

	/// Multi-block migrations to apply on runtime upgrade.
	///
	/// XCM delivery and `Transact` execution are not paused during MBMs. Migrations must tolerate
	/// them or explicitly pause the affected paths.
	pub type MbmMigrations = (parachains_dmp::migration::MigrateV0ToV1<Runtime>,);
}

/// Unchecked extrinsic type as expected by this runtime.
pub type UncheckedExtrinsic =
	generic::UncheckedExtrinsic<Address, RuntimeCall, Signature, TxExtension>;
/// Executive: handles dispatch to the various modules.
pub type Executive = frame_executive::Executive<
	Runtime,
	Block,
	frame_system::ChainContext<Runtime>,
	Runtime,
	AllPalletsWithSystem,
>;

/// The payload being signed in transactions.
pub type SignedPayload = generic::SignedPayload<RuntimeCall, TxExtension>;

#[cfg(feature = "runtime-benchmarks")]
mod benches {
	use super::*;

	frame_benchmarking::define_benchmarks!(
		// Polkadot
		[polkadot_runtime_common::auctions, Auctions]
		[polkadot_runtime_common::claims, Claims]
		[polkadot_runtime_common::crowdloan, Crowdloan]
		[polkadot_runtime_common::slots, Slots]
		[polkadot_runtime_common::paras_registrar, Registrar]
		[runtime_parachains::configuration, Configuration]
		[runtime_parachains::disputes, ParasDisputes]
		// TODO: add `runtime_parachains::disputes::slashing` when its benchmark stops needing
		// `pallet-staking`: <https://github.com/paritytech/polkadot-sdk/issues/12513>.
		[runtime_parachains::dmp, Dmp]
		[runtime_parachains::hrmp, Hrmp]
		[runtime_parachains::inclusion, ParaInclusion]
		[runtime_parachains::initializer, Initializer]
		[runtime_parachains::paras, Paras]
		[runtime_parachains::paras_inherent, ParaInherent]
		[runtime_parachains::on_demand, OnDemand]
		[runtime_parachains::coretime, Coretime]
		// Substrate
		[pallet_accumulate_and_forward, AccumulateForward]
		[pallet_bags_list, VoterList]
		[pallet_balances, Balances]
		[pallet_beefy_mmr, BeefyMmrLeaf]
		[frame_benchmarking::baseline, Baseline::<Runtime>]
		[pallet_bounties, Bounties]
		[pallet_child_bounties, ChildBounties]
		[pallet_fast_unstake, FastUnstake]
		[pallet_indices, Indices]
		[pallet_message_queue, MessageQueue]
		[pallet_migrations, MultiBlockMigrations]
		[pallet_multisig, Multisig]
		[pallet_offences, OffencesBench::<Runtime>]
		[pallet_parameters, Parameters]
		[pallet_preimage, Preimage]
		[pallet_proxy, Proxy]
		[pallet_scheduler, Scheduler]
		[pallet_session, SessionBench::<Runtime>]
		[pallet_staking, Staking]
		[frame_system, SystemBench::<Runtime>]
		[frame_system_extensions, SystemExtensionsBench::<Runtime>]
		[pallet_timestamp, Timestamp]
		[pallet_transaction_payment, TransactionPayment]
		[pallet_utility, Utility]
		[pallet_vesting, Vesting]
		[pallet_conviction_voting, ConvictionVoting]
		[pallet_referenda, Referenda]
		[pallet_whitelist, Whitelist]
		[pallet_asset_rate, AssetRate]
		// XCM
		[pallet_xcm, PalletXcmExtrinsicsBenchmark::<Runtime>]
		[pallet_xcm_benchmarks::fungible, pallet_xcm_benchmarks::fungible::Pallet::<Runtime>]
		[pallet_xcm_benchmarks::generic, pallet_xcm_benchmarks::generic::Pallet::<Runtime>]
	);

	pub use frame_benchmarking::{BenchmarkBatch, BenchmarkError, BenchmarkList};
	pub use frame_support::traits::{StorageInfoTrait, WhitelistedStorageKeys};
	pub use sp_storage::TrackedStorageKey;
	// Trying to add benchmarks directly to some pallets caused cyclic dependency issues.
	// To get around that, we separated the benchmarks into its own crate.
	pub use cumulus_pallet_session_benchmarking::Pallet as SessionBench;
	pub use frame_benchmarking::baseline::Pallet as Baseline;
	pub use frame_system_benchmarking::{
		extensions::Pallet as SystemExtensionsBench, Pallet as SystemBench,
	};
	pub use pallet_offences_benchmarking::Pallet as OffencesBench;
	pub use pallet_xcm::benchmarking::Pallet as PalletXcmExtrinsicsBenchmark;
	use polkadot_runtime_constants::system_parachain::AssetHubParaId;
	use xcm_config::{AssetHubLocation, SovereignAccountOf, TokenLocation, XcmConfig};

	impl pallet_session_benchmarking::Config for Runtime {
		fn generate_session_keys_and_proof(owner: Self::AccountId) -> (Self::Keys, Vec<u8>) {
			let keys = SessionKeys::generate(&owner.encode(), None);
			(keys.keys, keys.proof.encode())
		}
	}
	// The `pallet_session` benchmarks come from this crate, because the benchmarks in
	// `pallet_session_benchmarking` need a staking election.
	impl cumulus_pallet_session_benchmarking::Config for Runtime {
		fn generate_session_keys_and_proof(owner: Self::AccountId) -> (Self::Keys, Vec<u8>) {
			<Self as pallet_session_benchmarking::Config>::generate_session_keys_and_proof(owner)
		}
	}
	impl pallet_offences_benchmarking::Config for Runtime {}
	impl frame_system_benchmarking::Config for Runtime {
		fn batch_call(calls: Vec<RuntimeCall>) -> Option<RuntimeCall> {
			Some(RuntimeCall::Utility(pallet_utility::Call::batch { calls }))
		}
	}
	impl frame_benchmarking::baseline::Config for Runtime {}

	parameter_types! {
		pub ExistentialDepositAsset: Option<Asset> = Some((
			TokenLocation::get(),
			ExistentialDeposit::get()
		).into());
		pub const RandomParaId: ParaId = ParaId::new(43211234);
	}

	impl pallet_xcm::benchmarking::Config for Runtime {
		type DeliveryHelper = (
			polkadot_runtime_common::xcm_sender::ToParachainDeliveryHelper<
				XcmConfig,
				ExistentialDepositAsset,
				xcm_config::PriceForChildParachainDelivery,
				AssetHubParaId,
				Dmp,
			>,
			polkadot_runtime_common::xcm_sender::ToParachainDeliveryHelper<
				XcmConfig,
				ExistentialDepositAsset,
				xcm_config::PriceForChildParachainDelivery,
				RandomParaId,
				Dmp,
			>,
		);

		fn reachable_dest() -> Option<Location> {
			Some(AssetHubLocation::get())
		}

		fn teleportable_asset_and_dest() -> Option<(Asset, Location)> {
			// Relay/native token can be teleported to/from AH.
			Some((
				Asset { fun: Fungible(ExistentialDeposit::get()), id: AssetId(Here.into()) },
				AssetHubLocation::get(),
			))
		}

		fn reserve_transferable_asset_and_dest() -> Option<(Asset, Location)> {
			None
		}

		fn set_up_complex_asset_transfer(
		) -> Option<(Assets, u32, Location, alloc::boxed::Box<dyn FnOnce()>)> {
			// Relay supports only native token, either reserve transfer it to non-system
			// parachains, or teleport it to system parachain. Use the teleport case for
			// benchmarking as it's slightly heavier.
			// Relay/native token can be teleported to/from AH.
			let native_location = Here.into();
			let dest = AssetHubLocation::get();
			pallet_xcm::benchmarking::helpers::native_teleport_as_asset_transfer::<Runtime>(
				native_location,
				dest,
			)
		}

		fn get_asset() -> Asset {
			Asset { id: AssetId(Location::here()), fun: Fungible(ExistentialDeposit::get()) }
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
		type XcmConfig = XcmConfig;
		type AccountIdConverter = SovereignAccountOf;
		type DeliveryHelper = polkadot_runtime_common::xcm_sender::ToParachainDeliveryHelper<
			XcmConfig,
			ExistentialDepositAsset,
			xcm_config::PriceForChildParachainDelivery,
			AssetHubParaId,
			Dmp,
		>;
		fn valid_destination() -> Result<Location, BenchmarkError> {
			Ok(AssetHubLocation::get())
		}
		fn worst_case_holding(_depositable_count: u32) -> xcm_executor::AssetsInHolding {
			use pallet_xcm_benchmarks::MockCredit;
			// Polkadot only knows about DOT
			let mut holding = xcm_executor::AssetsInHolding::new();
			holding.fungible.insert(
				AssetId(TokenLocation::get()),
				alloc::boxed::Box::new(MockCredit(1_000_000_000 * UNITS)),
			);
			holding
		}
	}

	parameter_types! {
		pub TrustedTeleporter: Option<(Location, Asset)> = Some((
			AssetHubLocation::get(),
			Asset { id: AssetId(TokenLocation::get()), fun: Fungible(UNITS) }
		));
		pub const TrustedReserve: Option<(Location, Asset)> = None;
		pub const CheckedAccount: Option<(AccountId, xcm_builder::MintLocation)> = None;
	}

	impl pallet_xcm_benchmarks::fungible::Config for Runtime {
		type TransactAsset = Balances;

		type CheckedAccount = CheckedAccount;
		type TrustedTeleporter = TrustedTeleporter;
		type TrustedReserve = TrustedReserve;

		fn get_asset() -> Asset {
			// We put more than ED here for being able to keep accounts alive when transferring
			// and paying the delivery fees.
			Asset {
				id: AssetId(TokenLocation::get()),
				fun: Fungible(1_000_000 * ExistentialDeposit::get()),
			}
		}
	}

	impl pallet_xcm_benchmarks::generic::Config for Runtime {
		type TransactAsset = Balances;
		type RuntimeCall = RuntimeCall;

		fn worst_case_response() -> (u64, Response) {
			(0u64, Response::Version(Default::default()))
		}

		fn worst_case_asset_exchange() -> Result<(Assets, Assets), BenchmarkError> {
			// Polkadot doesn't support asset exchanges
			Err(BenchmarkError::Skip)
		}

		fn universal_alias() -> Result<(Location, Junction), BenchmarkError> {
			// The XCM executor of Polkadot doesn't have a configured `UniversalAliases`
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
			let assets: Assets = (AssetId(TokenLocation::get()), 1_000 * UNITS).into();
			let ticket = Location { parents: 0, interior: Here };
			Ok((origin, ticket, assets))
		}

		fn worst_case_for_trader() -> Result<(Asset, WeightLimit), BenchmarkError> {
			Ok((
				Asset { id: AssetId(TokenLocation::get()), fun: Fungible(1_000_000 * UNITS) },
				Limited(Weight::from_parts(5000, 5000)),
			))
		}

		fn unlockable_asset() -> Result<(Location, Location, Asset), BenchmarkError> {
			// Polkadot doesn't support asset locking
			Err(BenchmarkError::Skip)
		}

		fn export_message_origin_and_destination(
		) -> Result<(Location, NetworkId, InteriorLocation), BenchmarkError> {
			// Polkadot doesn't support exporting messages
			Err(BenchmarkError::Skip)
		}

		fn alias_origin() -> Result<(Location, Location), BenchmarkError> {
			let origin = Location::new(0, [Parachain(1000)]);
			let target = Location::new(
				0,
				[Parachain(1000), Junction::AccountId32 { id: [128u8; 32], network: None }],
			);
			Ok((origin, target))
		}
	}
}

#[cfg(feature = "runtime-benchmarks")]
use benches::*;

sp_api::impl_runtime_apis! {
	impl sp_api::Core<Block> for Runtime {
		fn version() -> RuntimeVersion {
			VERSION
		}

		fn execute_block(block: <Block as BlockT>::LazyBlock) {
			Executive::execute_block(block);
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

	impl pallet_nomination_pools_runtime_api::NominationPoolsApi<
		Block,
		AccountId,
		Balance,
	> for Runtime {
		fn pending_rewards(member: AccountId) -> Balance {
			NominationPools::api_pending_rewards(member).unwrap_or_default()
		}

		fn points_to_balance(pool_id: pallet_nomination_pools::PoolId, points: Balance) -> Balance {
			NominationPools::api_points_to_balance(pool_id, points)
		}

		fn balance_to_points(pool_id: pallet_nomination_pools::PoolId, new_funds: Balance) -> Balance {
			NominationPools::api_balance_to_points(pool_id, new_funds)
		}

		fn pool_pending_slash(pool_id: pallet_nomination_pools::PoolId) -> Balance {
			NominationPools::api_pool_pending_slash(pool_id)
		}

		fn member_pending_slash(member: AccountId) -> Balance {
			NominationPools::api_member_pending_slash(member)
		}

		fn pool_needs_delegate_migration(pool_id: pallet_nomination_pools::PoolId) -> bool {
			NominationPools::api_pool_needs_delegate_migration(pool_id)
		}

		fn member_needs_delegate_migration(member: AccountId) -> bool {
			NominationPools::api_member_needs_delegate_migration(member)
		}

		fn member_total_balance(who: AccountId) -> Balance {
			NominationPools::api_member_total_balance(who)
		}

		fn pool_balance(pool_id: pallet_nomination_pools::PoolId) -> Balance {
			NominationPools::api_pool_balance(pool_id)
		}

		fn pool_accounts(pool_id: pallet_nomination_pools::PoolId) -> (AccountId, AccountId) {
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

	#[api_version(16)]
	impl polkadot_primitives::runtime_api::ParachainHost<Block> for Runtime {
		fn validators() -> Vec<ValidatorId> {
			parachains_runtime_api_impl::validators::<Runtime>()
		}

		fn validator_groups() -> (Vec<Vec<ValidatorIndex>>, GroupRotationInfo<BlockNumber>) {
			parachains_runtime_api_impl::validator_groups::<Runtime>()
		}

		fn availability_cores() -> Vec<CoreState<Hash, BlockNumber>> {
			parachains_runtime_api_impl::availability_cores::<Runtime>()
		}

		fn persisted_validation_data(para_id: ParaId, assumption: OccupiedCoreAssumption)
			-> Option<PersistedValidationData<Hash, BlockNumber>> {
			parachains_runtime_api_impl::persisted_validation_data::<Runtime>(para_id, assumption)
		}

		fn assumed_validation_data(
			para_id: ParaId,
			expected_persisted_validation_data_hash: Hash,
		) -> Option<(PersistedValidationData<Hash, BlockNumber>, ValidationCodeHash)> {
			parachains_runtime_api_impl::assumed_validation_data::<Runtime>(
				para_id,
				expected_persisted_validation_data_hash,
			)
		}

		fn check_validation_outputs(
			para_id: ParaId,
			outputs: polkadot_primitives::CandidateCommitments,
		) -> bool {
			parachains_runtime_api_impl::check_validation_outputs::<Runtime>(para_id, outputs)
		}

		fn session_index_for_child() -> SessionIndex {
			parachains_runtime_api_impl::session_index_for_child::<Runtime>()
		}

		fn validation_code(para_id: ParaId, assumption: OccupiedCoreAssumption)
			-> Option<ValidationCode> {
			parachains_runtime_api_impl::validation_code::<Runtime>(para_id, assumption)
		}

		fn candidate_pending_availability(para_id: ParaId) -> Option<CommittedCandidateReceipt<Hash>> {
			#[allow(deprecated)]
			parachains_runtime_api_impl::candidate_pending_availability::<Runtime>(para_id)
		}

		fn candidate_events() -> Vec<CandidateEvent<Hash>> {
			parachains_runtime_api_impl::candidate_events::<Runtime, _>(|ev| {
				match ev {
					RuntimeEvent::ParaInclusion(ev) => {
						Some(ev)
					}
					_ => None,
				}
			})
		}

		fn session_info(index: SessionIndex) -> Option<SessionInfo> {
			parachains_runtime_api_impl::session_info::<Runtime>(index)
		}

		fn session_executor_params(session_index: SessionIndex) -> Option<ExecutorParams> {
			parachains_runtime_api_impl::session_executor_params::<Runtime>(session_index)
		}

		fn dmq_contents(recipient: ParaId) -> Vec<InboundDownwardMessage<BlockNumber>> {
			parachains_runtime_api_impl::dmq_contents::<Runtime>(recipient)
		}

		fn inbound_hrmp_channels_contents(
			recipient: ParaId
		) -> BTreeMap<ParaId, Vec<InboundHrmpMessage<BlockNumber>>> {
			parachains_runtime_api_impl::inbound_hrmp_channels_contents::<Runtime>(recipient)
		}

		fn validation_code_by_hash(hash: ValidationCodeHash) -> Option<ValidationCode> {
			parachains_runtime_api_impl::validation_code_by_hash::<Runtime>(hash)
		}

		fn on_chain_votes() -> Option<ScrapedOnChainVotes<Hash>> {
			parachains_runtime_api_impl::on_chain_votes::<Runtime>()
		}

		fn submit_pvf_check_statement(
			stmt: polkadot_primitives::PvfCheckStatement,
			signature: polkadot_primitives::ValidatorSignature,
		) {
			parachains_runtime_api_impl::submit_pvf_check_statement::<Runtime>(stmt, signature)
		}

		fn pvfs_require_precheck() -> Vec<ValidationCodeHash> {
			parachains_runtime_api_impl::pvfs_require_precheck::<Runtime>()
		}

		fn validation_code_hash(para_id: ParaId, assumption: OccupiedCoreAssumption)
			-> Option<ValidationCodeHash>
		{
			parachains_runtime_api_impl::validation_code_hash::<Runtime>(para_id, assumption)
		}

		fn disputes() -> Vec<(SessionIndex, CandidateHash, DisputeState<BlockNumber>)> {
			parachains_runtime_api_impl::get_session_disputes::<Runtime>()
		}

		fn unapplied_slashes(
		) -> Vec<(SessionIndex, CandidateHash, slashing::LegacyPendingSlashes)> {
			parachains_runtime_api_impl::unapplied_slashes::<Runtime>()
		}

		fn unapplied_slashes_v2(
		) -> Vec<(SessionIndex, CandidateHash, slashing::PendingSlashes)> {
			parachains_runtime_api_impl::unapplied_slashes_v2::<Runtime>()
		}

		fn key_ownership_proof(
			validator_id: ValidatorId,
		) -> Option<slashing::OpaqueKeyOwnershipProof> {
			use codec::Encode;

			Historical::prove((PARACHAIN_KEY_TYPE_ID, validator_id))
				.map(|p| p.encode())
				.map(slashing::OpaqueKeyOwnershipProof::new)
		}

		fn submit_report_dispute_lost(
			dispute_proof: slashing::DisputeProof,
			key_ownership_proof: slashing::OpaqueKeyOwnershipProof,
		) -> Option<()> {
			parachains_runtime_api_impl::submit_unsigned_slashing_report::<Runtime>(
				dispute_proof,
				key_ownership_proof,
			)
		}

		fn minimum_backing_votes() -> u32 {
			parachains_runtime_api_impl::minimum_backing_votes::<Runtime>()
		}

		fn para_backing_state(para_id: ParaId) -> Option<polkadot_primitives::async_backing::BackingState> {
			#[allow(deprecated)]
			parachains_runtime_api_impl::backing_state::<Runtime>(para_id)
		}

		fn async_backing_params() -> polkadot_primitives::AsyncBackingParams {
			#[allow(deprecated)]
			parachains_runtime_api_impl::async_backing_params::<Runtime>()
		}

		fn disabled_validators() -> Vec<ValidatorIndex> {
			parachains_runtime_api_impl::disabled_validators::<Runtime>()
		}

		fn node_features() -> NodeFeatures {
			parachains_runtime_api_impl::node_features::<Runtime>()
		}

		fn approval_voting_params() -> ApprovalVotingParams {
			parachains_runtime_api_impl::approval_voting_params::<Runtime>()
		}

		fn claim_queue() -> BTreeMap<CoreIndex, VecDeque<ParaId>> {
			parachains_runtime_api_impl::claim_queue::<Runtime>()
		}

		fn candidates_pending_availability(para_id: ParaId) -> Vec<CommittedCandidateReceipt<Hash>> {
			parachains_runtime_api_impl::candidates_pending_availability::<Runtime>(para_id)
		}

		fn validation_code_bomb_limit() -> u32 {
			parachains_runtime_api_impl::validation_code_bomb_limit::<Runtime>()
		}

		fn backing_constraints(para_id: ParaId) -> Option<Constraints> {
			parachains_runtime_api_impl::backing_constraints::<Runtime>(para_id)
		}

		fn scheduling_lookahead() -> u32 {
			parachains_runtime_api_impl::scheduling_lookahead::<Runtime>()
		}

		fn para_ids() -> Vec<ParaId> {
			parachains_staging_runtime_api_impl::para_ids::<Runtime>()
		}

		fn max_relay_parent_session_age() -> u32 {
			parachains_staging_runtime_api_impl::max_relay_parent_session_age::<Runtime>()
		}

		fn ancestor_relay_parent_info(
			session_index: SessionIndex,
			relay_parent: Hash,
		) -> Option<polkadot_primitives::vstaging::RelayParentInfo<Hash, BlockNumber>> {
			parachains_staging_runtime_api_impl::ancestor_relay_parent_info::<Runtime>(session_index, relay_parent)
		}
	}

	impl beefy_primitives::BeefyApi<Block, BeefyId> for Runtime {
		fn beefy_genesis() -> Option<BlockNumber> {
			pallet_beefy::GenesisBlock::<Runtime>::get()
		}

		fn validator_set() -> Option<beefy_primitives::ValidatorSet<BeefyId>> {
			Beefy::validator_set()
		}

		fn generate_key_ownership_proof(
			_set_id: beefy_primitives::ValidatorSetId,
			authority_id: BeefyId,
		) -> Option<beefy_primitives::OpaqueKeyOwnershipProof> {
			use codec::Encode;

			Historical::prove((beefy_primitives::KEY_TYPE, authority_id))
				.map(|p| p.encode())
				.map(beefy_primitives::OpaqueKeyOwnershipProof::new)
		}

		fn submit_report_double_voting_unsigned_extrinsic(
			equivocation_proof: beefy_primitives::DoubleVotingProof<BlockNumber, BeefyId, BeefySignature>,
			key_owner_proof: OpaqueValue,
		) -> Option<()> {
			let key_owner_proof = key_owner_proof.decode()?;

			Beefy::submit_unsigned_double_voting_report(
				equivocation_proof,
				key_owner_proof,
			)
		}

		fn submit_report_fork_voting_unsigned_extrinsic(
			equivocation_proof: beefy_primitives::ForkVotingProof<Header, BeefyId, OpaqueValue>,
			key_owner_proof: OpaqueKeyOwnershipProof,
		) -> Option<()> {
			Beefy::submit_unsigned_fork_voting_report(
				equivocation_proof.try_into()?,
				key_owner_proof.decode()?,
			)
		}

		fn submit_report_future_block_voting_unsigned_extrinsic(
			equivocation_proof: beefy_primitives::FutureBlockVotingProof<BlockNumber,BeefyId> ,
			key_owner_proof: OpaqueKeyOwnershipProof,
		) -> Option<()> {
			Beefy::submit_unsigned_future_block_voting_report(
				equivocation_proof,
				key_owner_proof.decode()?,
			)
		}
	}

	impl mmr::MmrApi<Block, Hash, BlockNumber> for Runtime {
		fn mmr_root() -> Result<mmr::Hash, mmr::Error> {
			Ok(Mmr::mmr_root())
		}

		fn mmr_leaf_count() -> Result<mmr::LeafIndex, mmr::Error> {
			Ok(Mmr::mmr_leaves())
		}

		fn generate_proof(
			block_numbers: Vec<BlockNumber>,
			best_known_block_number: Option<BlockNumber>,
		) -> Result<(Vec<mmr::EncodableOpaqueLeaf>, mmr::LeafProof<mmr::Hash>), mmr::Error> {
			Mmr::generate_proof(block_numbers, best_known_block_number).map(
				|(leaves, proof)| {
					(
						leaves
							.into_iter()
							.map(|leaf| mmr::EncodableOpaqueLeaf::from_leaf(&leaf))
							.collect(),
						proof,
					)
				},
			)
		}

		fn generate_ancestry_proof(
			prev_block_number: BlockNumber,
			best_known_block_number: Option<BlockNumber>,
		) -> Result<mmr::AncestryProof<mmr::Hash>, mmr::Error> {
			Mmr::generate_ancestry_proof(prev_block_number, best_known_block_number)
		}

		fn verify_proof(leaves: Vec<mmr::EncodableOpaqueLeaf>, proof: mmr::LeafProof<mmr::Hash>)
			-> Result<(), mmr::Error>
		{
			let leaves = leaves.into_iter().map(|leaf|
				leaf.into_opaque_leaf()
				.try_decode()
				.ok_or(mmr::Error::Verify)).collect::<Result<Vec<mmr::Leaf>, mmr::Error>>()?;
			Mmr::verify_leaves(leaves, proof)
		}

		fn verify_proof_stateless(
			root: mmr::Hash,
			leaves: Vec<mmr::EncodableOpaqueLeaf>,
			proof: mmr::LeafProof<mmr::Hash>
		) -> Result<(), mmr::Error> {
			let nodes = leaves.into_iter().map(|leaf|mmr::DataOrHash::Data(leaf.into_opaque_leaf())).collect();
			pallet_mmr::verify_leaves_proof::<mmr::Hashing, _>(root, nodes, proof)
		}
	}

	impl pallet_beefy_mmr::BeefyMmrApi<Block, Hash> for RuntimeApi {
		fn authority_set_proof() -> beefy_primitives::mmr::BeefyAuthoritySet<Hash> {
			BeefyMmrLeaf::authority_set_proof()
		}

		fn next_authority_set_proof() -> beefy_primitives::mmr::BeefyNextAuthoritySet<Hash> {
			BeefyMmrLeaf::next_authority_set_proof()
		}
	}

	impl fg_primitives::GrandpaApi<Block> for Runtime {
		fn grandpa_authorities() -> Vec<(GrandpaId, u64)> {
			Grandpa::grandpa_authorities()
		}

		fn current_set_id() -> fg_primitives::SetId {
			Grandpa::current_set_id()
		}

		fn submit_report_equivocation_unsigned_extrinsic(
			equivocation_proof: fg_primitives::EquivocationProof<
				<Block as BlockT>::Hash,
				sp_runtime::traits::NumberFor<Block>,
			>,
			key_owner_proof: fg_primitives::OpaqueKeyOwnershipProof,
		) -> Option<()> {
			let key_owner_proof = key_owner_proof.decode()?;

			Grandpa::submit_unsigned_equivocation_report(
				equivocation_proof,
				key_owner_proof,
			)
		}

		fn generate_key_ownership_proof(
			_set_id: fg_primitives::SetId,
			authority_id: fg_primitives::AuthorityId,
		) -> Option<fg_primitives::OpaqueKeyOwnershipProof> {
			use codec::Encode;

			Historical::prove((fg_primitives::KEY_TYPE, authority_id))
				.map(|p| p.encode())
				.map(fg_primitives::OpaqueKeyOwnershipProof::new)
		}
	}

	impl babe_primitives::BabeApi<Block> for Runtime {
		fn configuration() -> babe_primitives::BabeConfiguration {
			let epoch_config = Babe::epoch_config().unwrap_or(BABE_GENESIS_EPOCH_CONFIG);
			babe_primitives::BabeConfiguration {
				slot_duration: Babe::slot_duration(),
				epoch_length: EpochDuration::get(),
				c: epoch_config.c,
				authorities: Babe::authorities().to_vec(),
				randomness: Babe::randomness(),
				allowed_slots: epoch_config.allowed_slots,
			}
		}

		fn current_epoch_start() -> babe_primitives::Slot {
			Babe::current_epoch_start()
		}

		fn current_epoch() -> babe_primitives::Epoch {
			Babe::current_epoch()
		}

		fn next_epoch() -> babe_primitives::Epoch {
			Babe::next_epoch()
		}

		fn generate_key_ownership_proof(
			_slot: babe_primitives::Slot,
			authority_id: babe_primitives::AuthorityId,
		) -> Option<babe_primitives::OpaqueKeyOwnershipProof> {
			use codec::Encode;

			Historical::prove((babe_primitives::KEY_TYPE, authority_id))
				.map(|p| p.encode())
				.map(babe_primitives::OpaqueKeyOwnershipProof::new)
		}

		fn submit_report_equivocation_unsigned_extrinsic(
			equivocation_proof: babe_primitives::EquivocationProof<<Block as BlockT>::Header>,
			key_owner_proof: babe_primitives::OpaqueKeyOwnershipProof,
		) -> Option<()> {
			let key_owner_proof = key_owner_proof.decode()?;

			Babe::submit_unsigned_equivocation_report(
				equivocation_proof,
				key_owner_proof,
			)
		}
	}

	impl authority_discovery_primitives::AuthorityDiscoveryApi<Block> for Runtime {
		fn authorities() -> Vec<AuthorityDiscoveryId> {
			parachains_runtime_api_impl::relevant_authority_ids::<Runtime>()
		}
	}

	impl sp_session::SessionKeys<Block> for Runtime {
		fn generate_session_keys(owner: Vec<u8>, seed: Option<Vec<u8>>) -> sp_session::OpaqueGeneratedSessionKeys {
			SessionKeys::generate(&owner, seed).into()
		}

		fn decode_session_keys(
			encoded: Vec<u8>,
		) -> Option<Vec<(Vec<u8>, sp_core::crypto::KeyTypeId)>> {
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

	impl pallet_transaction_payment_rpc_runtime_api::TransactionPaymentApi<
		Block,
		Balance,
	> for Runtime {
		fn query_info(uxt: <Block as BlockT>::Extrinsic, len: u32) -> RuntimeDispatchInfo<Balance> {
			TransactionPayment::query_info(uxt, len)
		}
		fn query_fee_details(uxt: <Block as BlockT>::Extrinsic, len: u32) -> FeeDetails<Balance> {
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
		fn query_call_info(call: RuntimeCall, len: u32) -> RuntimeDispatchInfo<Balance> {
			TransactionPayment::query_call_info(call, len)
		}
		fn query_call_fee_details(call: RuntimeCall, len: u32) -> FeeDetails<Balance> {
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
			let acceptable_assets = vec![AssetId(xcm_config::TokenLocation::get())];
			XcmPallet::query_acceptable_payment_assets(xcm_version, acceptable_assets)
		}

		fn query_weight_to_asset_fee(weight: Weight, asset: VersionedAssetId) -> Result<u128, XcmPaymentApiError> {
			use crate::xcm_config::XcmConfig;
			type Trader = <XcmConfig as xcm_executor::Config>::Trader;
			XcmPallet::query_weight_to_asset_fee::<Trader>(weight, asset)
		}

		fn query_xcm_weight(message: VersionedXcm<()>) -> Result<Weight, XcmPaymentApiError> {
			XcmPallet::query_xcm_weight(message)
		}

		fn query_delivery_fees(destination: VersionedLocation, message: VersionedXcm<()>, asset_id: VersionedAssetId) -> Result<VersionedAssets, XcmPaymentApiError> {
			type AssetExchanger = <xcm_config::XcmConfig as xcm_executor::Config>::AssetExchanger;
			XcmPallet::query_delivery_fees::<AssetExchanger>(destination, message, asset_id)
		}
	}

	impl xcm_runtime_apis::dry_run::DryRunApi<Block, RuntimeCall, RuntimeEvent, OriginCaller> for Runtime {
		fn dry_run_call(origin: OriginCaller, call: RuntimeCall, result_xcms_version: XcmVersion) -> Result<CallDryRunEffects<RuntimeEvent>, XcmDryRunApiError> {
			XcmPallet::dry_run_call::<Runtime, xcm_config::XcmRouter, OriginCaller, RuntimeCall>(origin, call, result_xcms_version)
		}

		fn dry_run_xcm(origin_location: VersionedLocation, xcm: VersionedXcm<RuntimeCall>) -> Result<XcmDryRunEffects<RuntimeEvent>, XcmDryRunApiError> {
			XcmPallet::dry_run_xcm::<xcm_config::XcmRouter>(origin_location, xcm)
		}
	}

	impl xcm_runtime_apis::conversions::LocationToAccountApi<Block, AccountId> for Runtime {
		fn convert_location(location: VersionedLocation) -> Result<
			AccountId,
			xcm_runtime_apis::conversions::Error
		> {
			xcm_runtime_apis::conversions::LocationToAccountHelper::<
				AccountId,
				xcm_config::SovereignAccountOf,
			>::convert_location(location)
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
			pallet_rc_migrator::MigrationStartBlock::<Runtime>::get().unwrap_or(0)
		}

		fn migration_end_block() -> BlockNumber {
			pallet_rc_migrator::MigrationEndBlock::<Runtime>::get().unwrap_or(0)
		}
	}

	#[cfg(feature = "try-runtime")]
	impl frame_try_runtime::TryRuntime<Block> for Runtime {
		fn on_runtime_upgrade(checks: frame_try_runtime::UpgradeCheckSelect) -> (Weight, Weight) {
			log::info!(target: LOG_TARGET, "try-runtime::on_runtime_upgrade polkadot.");
			let weight = Executive::try_runtime_upgrade(checks).unwrap();
			(weight, BlockWeights::get().max_block)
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
		) -> Result<
			Vec<frame_benchmarking::BenchmarkBatch>,
			alloc::string::String,
		> {
			let mut whitelist: Vec<TrackedStorageKey> = AllPalletsWithSystem::whitelisted_storage_keys();
			let treasury_key = frame_system::Account::<Runtime>::hashed_key_for(Treasury::account_id());
			whitelist.push(treasury_key.to_vec().into());

			let mut batches = Vec::<BenchmarkBatch>::new();
			let params = (&config, &whitelist);

			add_benchmarks!(params, batches);

			Ok(batches)
		}
	}
}

#[cfg(test)]
mod test_fees {
	use super::*;
	use frame_support::{dispatch::GetDispatchInfo, weights::WeightToFee as WeightToFeeT};
	use polkadot_runtime_common::MinimumMultiplier;
	use separator::Separatable;
	use sp_keyring::Sr25519Keyring::{Alice, Charlie};
	use sp_runtime::{MultiAddress, MultiSignature};

	#[test]
	fn payout_weight_portion() {
		use pallet_staking::WeightInfo;
		let payout_weight =
			<Runtime as pallet_staking::Config>::WeightInfo::payout_stakers_alive_staked(
				MaxNominators::get(),
			)
			.ref_time() as f64;
		let block_weight = BlockWeights::get().max_block.ref_time() as f64;

		println!(
			"a full payout takes {:.2} of the block weight [{} / {}]",
			payout_weight / block_weight,
			payout_weight,
			block_weight
		);
		assert!(payout_weight * 2f64 < block_weight);
	}

	#[test]
	fn block_cost() {
		let max_block_weight = BlockWeights::get().max_block;
		let raw_fee = WeightToFee::weight_to_fee(&max_block_weight);

		let fee_with_multiplier = |m: Multiplier| {
			println!(
				"Full Block weight == {} // multiplier: {:?} // WeightToFee(full_block) == {} plank",
				max_block_weight,
				m,
				m.saturating_mul_int(raw_fee).separated_string(),
			);
		};
		fee_with_multiplier(MinimumMultiplier::get());
		fee_with_multiplier(Multiplier::from_rational(1, 2));
		fee_with_multiplier(Multiplier::from_u32(1));
		fee_with_multiplier(Multiplier::from_u32(2));
	}

	#[test]
	fn transfer_cost_min_multiplier() {
		let min_multiplier = MinimumMultiplier::get();
		let call = pallet_balances::Call::<Runtime>::transfer_keep_alive {
			dest: Charlie.to_account_id().into(),
			value: Default::default(),
		};
		let info = call.get_dispatch_info();
		println!("call = {call:?} / info = {info:?}");
		// convert to runtime call.
		let call = RuntimeCall::Balances(call);
		let tx_ext: TxExtension = (
			frame_system::AuthorizeCall::<Runtime>::new(),
			frame_system::CheckNonZeroSender::<Runtime>::new(),
			frame_system::CheckSpecVersion::<Runtime>::new(),
			frame_system::CheckTxVersion::<Runtime>::new(),
			frame_system::CheckGenesis::<Runtime>::new(),
			frame_system::CheckMortality::<Runtime>::from(generic::Era::immortal()),
			frame_system::CheckNonce::<Runtime>::from(1),
			frame_system::CheckWeight::<Runtime>::new(),
			pallet_transaction_payment::ChargeTransactionPayment::<Runtime>::from(0),
			claims::PrevalidateAttests::<Runtime>::new(),
			frame_metadata_hash_extension::CheckMetadataHash::<Runtime>::new(false),
		);
		let uxt = UncheckedExtrinsic::new_signed(
			call,
			MultiAddress::Id(Alice.to_account_id()),
			MultiSignature::Sr25519(Alice.sign(b"foo")),
			tx_ext,
		);
		let len = uxt.encoded_size();

		let mut ext = sp_io::TestExternalities::new_empty();
		let mut test_with_multiplier = |m: Multiplier| {
			ext.execute_with(|| {
				pallet_transaction_payment::NextFeeMultiplier::<Runtime>::put(m);
				let fee = TransactionPayment::query_fee_details(uxt.clone(), len as u32);
				println!(
					"multiplier = {:?} // fee details = {:?} // final fee = {:?}",
					pallet_transaction_payment::NextFeeMultiplier::<Runtime>::get(),
					fee,
					fee.final_fee().separated_string(),
				);
			});
		};

		test_with_multiplier(min_multiplier);
		test_with_multiplier(Multiplier::saturating_from_rational(1u128, 1u128));
		test_with_multiplier(Multiplier::saturating_from_rational(1u128, 1_0u128));
		test_with_multiplier(Multiplier::saturating_from_rational(1u128, 1_00u128));
		test_with_multiplier(Multiplier::saturating_from_rational(1u128, 1_000u128));
		test_with_multiplier(Multiplier::saturating_from_rational(1u128, 1_000_000u128));
		test_with_multiplier(Multiplier::saturating_from_rational(1u128, 1_000_000_000u128));
	}
}

#[cfg(test)]
mod test {
	use std::collections::HashSet;

	use super::*;
	use frame_support::traits::WhitelistedStorageKeys;
	use scale_info::TypeInfo;
	use sp_core::hexdisplay::HexDisplay;

	#[test]
	fn call_size() {
		RuntimeCall::assert_size_under(256);
	}

	#[test]
	fn check_whitelist() {
		let whitelist: HashSet<alloc::string::String> =
			AllPalletsWithSystem::whitelisted_storage_keys()
				.iter()
				.map(|e| HexDisplay::from(&e.key).to_string())
				.collect();

		// Block number
		assert!(
			whitelist.contains("26aa394eea5630e07c48ae0c9558cef702a5c1b19ab7a04f536c519aca4983ac")
		);
		// Total issuance
		assert!(
			whitelist.contains("c2261276cc9d1f8598ea4b6a74b15c2f57c875e4cff74148e4628f264b974c80")
		);
		// Execution phase
		assert!(
			whitelist.contains("26aa394eea5630e07c48ae0c9558cef7ff553b5a9862a516939d82b3d3d8661a")
		);
		// Event count
		assert!(
			whitelist.contains("26aa394eea5630e07c48ae0c9558cef70a98fdbe9ce6c55837576c60c7af3850")
		);
		// System events
		assert!(
			whitelist.contains("26aa394eea5630e07c48ae0c9558cef780d41e5e16056765bc8461851072c9d7")
		);
		// XcmPallet VersionDiscoveryQueue
		assert!(
			whitelist.contains("1405f2411d0af5a7ff397e7c9dc68d194a222ba0333561192e474c59ed8e30e1")
		);
		// XcmPallet SafeXcmVersion
		assert!(
			whitelist.contains("1405f2411d0af5a7ff397e7c9dc68d196323ae84c43568be0d1394d5d0d522c4")
		);
	}

	#[test]
	fn check_treasury_pallet_id() {
		assert_eq!(
			<Treasury as frame_support::traits::PalletInfoAccess>::index() as u8,
			polkadot_runtime_constants::TREASURY_PALLET_ID
		);
	}

	#[test]
	fn ensure_xcm_metadata_is_correct() {
		let path = xcm::VersionedXcm::<()>::type_info().path;
		// Ensure that the name doesn't include `staging` (from the pallet name)
		assert_eq!(vec!["xcm", "VersionedXcm"], path.segments);
	}
}

#[cfg(test)]
mod multiplier_tests {
	use super::*;
	use frame_support::{
		dispatch::DispatchInfo,
		traits::{OnFinalize, PalletInfoAccess},
	};
	use pallet_staking::EraPayout;
	use polkadot_runtime_common::{MinimumMultiplier, TargetBlockFullness};
	use separator::Separatable;
	use sp_runtime::traits::Convert;

	fn run_with_system_weight<F>(w: Weight, mut assertions: F)
	where
		F: FnMut(),
	{
		let mut t: sp_io::TestExternalities = frame_system::GenesisConfig::<Runtime>::default()
			.build_storage()
			.unwrap()
			.into();
		t.execute_with(|| {
			System::set_block_consumed_resources(w, 0);
			assertions()
		});
	}

	#[test]
	fn multiplier_can_grow_from_zero() {
		let minimum_multiplier = MinimumMultiplier::get();
		let target = TargetBlockFullness::get() *
			BlockWeights::get().get(DispatchClass::Normal).max_total.unwrap();
		// if the min is too small, then this will not change, and we are doomed forever.
		// the weight is 1/100th bigger than target.
		run_with_system_weight(target.saturating_mul(101) / 100, || {
			let next = SlowAdjustingFeeUpdate::<Runtime>::convert(minimum_multiplier);
			assert!(next > minimum_multiplier, "{next:?} !>= {minimum_multiplier:?}");
		})
	}

	use approx::assert_relative_eq;
	const MILLISECONDS_PER_DAY: u64 = 24 * 60 * 60 * 1000;

	#[test]
	fn staking_inflation_correct_single_era() {
		let (to_stakers, to_treasury) = super::EraPayout::era_payout(
			123, // ignored
			456, // ignored
			MILLISECONDS_PER_DAY,
		);

		// Values are within 0.1%
		assert_relative_eq!(to_stakers as f64, (279_477 * UNITS) as f64, max_relative = 0.001);
		assert_relative_eq!(to_treasury as f64, (49_320 * UNITS) as f64, max_relative = 0.001);
		// Total per day is ~328,797 DOT
		assert_relative_eq!(
			(to_stakers as f64 + to_treasury as f64),
			(328_797 * UNITS) as f64,
			max_relative = 0.001
		);
	}

	#[test]
	fn staking_inflation_correct_longer_era() {
		// Twice the era duration means twice the emission:
		let (to_stakers, to_treasury) = super::EraPayout::era_payout(
			123, // ignored
			456, // ignored
			2 * MILLISECONDS_PER_DAY,
		);

		assert_relative_eq!(
			to_stakers as f64,
			(279_477 * UNITS) as f64 * 2.0,
			max_relative = 0.001
		);
		assert_relative_eq!(
			to_treasury as f64,
			(49_320 * UNITS) as f64 * 2.0,
			max_relative = 0.001
		);
	}

	#[test]
	fn staking_inflation_correct_whole_year() {
		let (to_stakers, to_treasury) = super::EraPayout::era_payout(
			123,                                  // ignored
			456,                                  // ignored
			(36525 * MILLISECONDS_PER_DAY) / 100, // 1 year
		);

		// Our yearly emissions is about 120M DOT:
		let yearly_emission = 120_093_259 * UNITS;
		assert_relative_eq!(
			to_stakers as f64 + to_treasury as f64,
			yearly_emission as f64,
			max_relative = 0.001
		);

		assert_relative_eq!(to_stakers as f64, yearly_emission as f64 * 0.85, max_relative = 0.001);
		assert_relative_eq!(
			to_treasury as f64,
			yearly_emission as f64 * 0.15,
			max_relative = 0.001
		);
	}

	// 10 years into the future, our values do not overflow.
	#[test]
	fn staking_inflation_correct_not_overflow() {
		let (to_stakers, to_treasury) = super::EraPayout::era_payout(
			123,                                 // ignored
			456,                                 // ignored
			(36525 * MILLISECONDS_PER_DAY) / 10, // 10 years
		);
		let initial_ti: i128 = 15_011_657_390_566_252_333;
		let projected_total_issuance = (to_stakers as i128 + to_treasury as i128) + initial_ti;

		// In 2034, there will be about 2.7 billion DOT in existence.
		assert_relative_eq!(
			projected_total_issuance as f64,
			(2_700_000_000 * UNITS) as f64,
			max_relative = 0.001
		);
	}

	// Print percent per year, just as convenience.
	#[test]
	fn staking_inflation_correct_print_percent() {
		let (to_stakers, to_treasury) = super::EraPayout::era_payout(
			123,                                  // ignored
			456,                                  // ignored
			(36525 * MILLISECONDS_PER_DAY) / 100, // 1 year
		);
		let yearly_emission = to_stakers + to_treasury;
		let mut ti: i128 = 15_011_657_390_566_252_333;

		for y in 0..10 {
			let new_ti = ti + yearly_emission as i128;
			let inflation = 100.0 * (new_ti - ti) as f64 / ti as f64;
			println!("Year {y} inflation: {inflation}%");
			ti = new_ti;

			assert!(inflation <= 8.0 && inflation > 2.0, "sanity check");
		}
	}

	#[test]
	fn fast_unstake_estimate() {
		use pallet_fast_unstake::WeightInfo;
		let block_time = BlockWeights::get().max_block.ref_time() as f32;
		let on_idle = weights::pallet_fast_unstake::WeightInfo::<Runtime>::on_idle_check(
			300,
			<Runtime as pallet_fast_unstake::Config>::BatchSize::get(),
		)
		.ref_time() as f32;
		println!("ratio of block weight for full batch fast-unstake {}", on_idle / block_time);
		assert!(on_idle / block_time <= 0.5f32)
	}

	#[test]
	fn treasury_pallet_index_is_correct() {
		assert_eq!(TREASURY_PALLET_ID, <Treasury as PalletInfoAccess>::index() as u8);
	}

	#[test]
	fn multiplier_growth_simulator() {
		let mut t: sp_io::TestExternalities = frame_system::GenesisConfig::<Runtime>::default()
			.build_storage()
			.unwrap()
			.into();

		// set the minimum
		let (mut multiplier, block_weight) = t.execute_with(|| {
			pallet_transaction_payment::NextFeeMultiplier::<Runtime>::set(MinimumMultiplier::get());

			// assume the multiplier is initially set to its minimum. We update it with values twice
			// the target (target is 25%, thus 50%) and we see at which point it reaches 1.
			let multiplier = MinimumMultiplier::get();
			let block_weight = BlockWeights::get().get(DispatchClass::Normal).max_total.unwrap();

			frame_system::Pallet::<Runtime>::set_block_consumed_resources(Weight::MAX, 0);

			(multiplier, block_weight)
		});

		let info = DispatchInfo { call_weight: Weight::MAX, ..Default::default() };
		let mut blocks = 0;
		let mut fees_paid = 0;

		while multiplier <= Multiplier::from_u32(1) {
			t.execute_with(|| {
				// imagine this tx was called.
				let fee = TransactionPayment::compute_fee(0, &info, 0);
				fees_paid += fee;

				// this will update the multiplier.
				System::set_block_consumed_resources(block_weight, 0);
				TransactionPayment::on_finalize(1);
				let next = TransactionPayment::next_fee_multiplier();

				assert!(next > multiplier, "{next:?} !>= {multiplier:?}");
				multiplier = next;

				println!(
					"block = {} / multiplier {:?} / fee = {:?} / fess so far {:?}",
					blocks,
					multiplier,
					fee.separated_string(),
					fees_paid.separated_string()
				);
			});
			blocks += 1;
		}
	}

	#[test]
	#[ignore]
	fn multiplier_cool_down_simulator() {
		// assume the multiplier is initially set to its minimum. We update it with values twice the
		//target (target is 25%, thus 50%) and we see at which point it reaches 1.
		let mut multiplier = Multiplier::from_u32(2);
		let mut blocks = 0;

		let mut t: sp_io::TestExternalities = frame_system::GenesisConfig::<Runtime>::default()
			.build_storage()
			.unwrap()
			.into();
		// set the minimum
		t.execute_with(|| {
			pallet_transaction_payment::NextFeeMultiplier::<Runtime>::set(multiplier);
		});

		while multiplier > Multiplier::from_u32(0) {
			t.execute_with(|| {
				// this will update the multiplier.
				TransactionPayment::on_finalize(1);
				let next = TransactionPayment::next_fee_multiplier();

				assert!(next < multiplier, "{next:?} !>= {multiplier:?}");
				multiplier = next;

				println!("block = {blocks} / multiplier {multiplier:?}");
			});
			blocks += 1;
		}
	}
}
#[cfg(all(test, feature = "try-runtime"))]
mod remote_tests {
	use super::*;
	use frame_try_runtime::{runtime_decl_for_try_runtime::TryRuntime, UpgradeCheckSelect};
	use remote_externalities::{
		Builder, Mode, OfflineConfig, OnlineConfig, RemoteExternalities, SnapshotConfig,
	};
	use std::env::var;

	async fn remote_ext_test_setup() -> RemoteExternalities<Block> {
		let transport: String = var("WS").unwrap_or("wss://polkadot-rpc.dwellir.com".to_string());
		let maybe_state_snapshot: Option<SnapshotConfig> = var("SNAP").map(|s| s.into()).ok();
		Builder::<Block>::default()
			.mode(if let Some(state_snapshot) = maybe_state_snapshot {
				Mode::OfflineOrElseOnline(
					OfflineConfig { state_snapshot: state_snapshot.clone() },
					OnlineConfig {
						transport_uris: vec![transport],
						state_snapshot: Some(state_snapshot),
						..Default::default()
					},
				)
			} else {
				Mode::Online(OnlineConfig { transport_uris: vec![transport], ..Default::default() })
			})
			.build()
			.await
			.unwrap()
	}

	#[tokio::test]
	async fn dispatch_all_proposals() {
		if var("RUN_OPENGOV_TEST").is_err() {
			return;
		}

		sp_tracing::try_init_simple();
		let mut ext = remote_ext_test_setup().await;
		ext.execute_with(|| {
			type Ref = pallet_referenda::ReferendumInfoOf<Runtime, ()>;
			type RefStatus = pallet_referenda::ReferendumStatusOf<Runtime, ()>;
			use sp_runtime::traits::Dispatchable;
			let all_refs: Vec<(u32, RefStatus)> =
				pallet_referenda::ReferendumInfoFor::<Runtime>::iter()
					.filter_map(|(idx, reff): (_, Ref)| {
						if let Ref::Ongoing(ref_status) = reff {
							Some((idx, ref_status))
						} else {
							None
						}
					})
					.collect::<Vec<_>>();

			for (ref_index, referenda) in all_refs {
				log::info!(target: LOG_TARGET, "🚀 executing referenda #{ref_index}");
				let RefStatus { origin, proposal, .. } = referenda;
				// we do more or less what the scheduler will do under the hood, as best as we can
				// imitate:
				let (call, _len) = match <
					<Runtime as pallet_scheduler::Config>::Preimages
					as
					frame_support::traits::QueryPreimage
				>::peek(&proposal) {
					Ok(x) => x,
					Err(e) => {
						log::error!(target: LOG_TARGET, "failed to get preimage: {e:?}");
						continue;
					}
				};

				let dispatch_result = call.dispatch(origin.clone().into());
				log::info!(target: LOG_TARGET, "outcome of dispatch with origin {origin:?}: {dispatch_result:?}");
			}
		});
	}

	#[tokio::test]
	async fn run_migrations() {
		if var("RUN_MIGRATION_TESTS").is_err() {
			return;
		}

		sp_tracing::try_init_simple();
		let mut ext = remote_ext_test_setup().await;
		ext.execute_with(|| Runtime::on_runtime_upgrade(UpgradeCheckSelect::PreAndPost));
	}

	#[tokio::test]
	#[ignore = "this test is meant to be executed manually"]
	async fn try_fast_unstake_all() {
		sp_tracing::try_init_simple();
		let mut ext = remote_ext_test_setup().await;
		ext.execute_with(|| {
			pallet_fast_unstake::ErasToCheckPerBlock::<Runtime>::put(1);
			polkadot_runtime_common::try_runtime::migrate_all_inactive_nominators::<Runtime>()
		});
	}

	#[tokio::test]
	async fn next_inflation() {
		if var("REMOTE_TESTS").is_err() {
			return;
		}
		use hex_literal::hex;
		sp_tracing::try_init_simple();
		let transport: String =
			var("WS").unwrap_or("wss://rpc.dotters.network/polkadot".to_string());
		let mut ext = Builder::<Block>::default()
			.mode(Mode::Online(OnlineConfig {
				transport_uris: vec![transport],
				hashed_prefixes: vec![
					// staking eras total stake
					hex!("5f3e4907f716ac89b6347d15ececedcaa141c4fe67c2d11f4a10c6aca7a79a04")
						.to_vec(),
				],
				hashed_keys: vec![
					// staking active era
					hex!("5f3e4907f716ac89b6347d15ececedca487df464e44a534ba6b0cbb32407b587")
						.to_vec(),
					// balances ti
					hex!("c2261276cc9d1f8598ea4b6a74b15c2f57c875e4cff74148e4628f264b974c80")
						.to_vec(),
					// timestamp now
					hex!("f0c365c3cf59d671eb72da0e7a4113c49f1f0515f462cdcf84e0f1d6045dfcbb")
						.to_vec(),
				],
				..Default::default()
			}))
			.build()
			.await
			.unwrap();
		ext.execute_with(|| {
			use pallet_staking::EraPayout;
			let (total_staked, started) = pallet_staking::ActiveEra::<Runtime>::get()
				.map(|ae| {
					(pallet_staking::ErasTotalStake::<Runtime>::get(ae.index), ae.start.unwrap())
				})
				.unwrap();
			let total_issuance = Balances::total_issuance();
			let _real_era_duration_millis =
				pallet_timestamp::Now::<Runtime>::get().saturating_sub(started);
			// 24h in milliseconds
			let average_era_duration_millis = 24 * (HOURS as Moment) * MILLISECS_PER_BLOCK;
			let (staking, leftover) = <Runtime as pallet_staking::Config>::EraPayout::era_payout(
				total_staked,
				total_issuance,
				average_era_duration_millis,
			);
			use ss58_registry::TokenRegistry;
			let token: ss58_registry::Token = TokenRegistry::Dot.into();

			log::info!(target: LOG_TARGET, "total-staked = {:?}", token.amount(total_staked));
			log::info!(target: LOG_TARGET, "total-issuance = {:?}", token.amount(total_issuance));
			log::info!(target: LOG_TARGET, "staking-rate = {:?}", Perquintill::from_rational(total_staked, total_issuance));
			log::info!(target: LOG_TARGET, "era-duration = {average_era_duration_millis:?}");
			log::info!(target: LOG_TARGET, "maxStakingRewards = {:?}", pallet_staking::MaxStakedRewards::<Runtime>::get());
			log::info!(target: LOG_TARGET, "💰 Inflation ==> staking = {:?} / leftover = {:?}", token.amount(staking), token.amount(leftover));
		});
	}
}

#[cfg(test)]
mod post_ahm_filter_tests {
	use super::*;
	use sp_runtime::traits::Dispatchable;

	fn new_test_ext() -> sp_io::TestExternalities {
		frame_system::GenesisConfig::<Runtime>::default()
			.build_storage()
			.unwrap()
			.into()
	}

	#[test]
	fn staking_is_blocked() {
		new_test_ext().execute_with(|| {
			let call = RuntimeCall::Staking(pallet_staking::Call::bond {
				value: 100,
				payee: pallet_staking::RewardDestination::Staked,
			});

			let origin = RuntimeOrigin::signed(AccountId::from([1u8; 32]));
			let result = call.dispatch(origin);

			assert_eq!(
				result.unwrap_err().error,
				frame_system::Error::<Runtime>::CallFiltered.into(),
			);
		});
	}

	/// Session keys are managed via Asset Hub post-AHM, so the direct relay `set_keys`/`purge_keys`
	/// extrinsics must be rejected by the base call filter (closing the free-registration spam
	/// vector, #1200).
	#[test]
	fn session_set_keys_and_purge_keys_are_blocked() {
		use codec::Decode;
		new_test_ext().execute_with(|| {
			// `SessionKeys` is not `Default`; decode a zero-filled buffer to obtain an instance
			// (the field values are irrelevant to the filter, which matches on the call variant).
			let keys = SessionKeys::decode(&mut &[0u8; 512][..]).expect("decodes into SessionKeys");
			let origin = RuntimeOrigin::signed(AccountId::from([1u8; 32]));

			for call in [
				RuntimeCall::Session(pallet_session::Call::set_keys {
					keys,
					proof: Default::default(),
				}),
				RuntimeCall::Session(pallet_session::Call::purge_keys {}),
			] {
				assert_eq!(
					call.dispatch(origin.clone()).unwrap_err().error,
					frame_system::Error::<Runtime>::CallFiltered.into(),
				);
			}
		});
	}

	#[test]
	fn transfer_is_allowed() {
		new_test_ext().execute_with(|| {
			let sender = AccountId::from([1u8; 32]);
			let dest = AccountId::from([0u8; 32]);

			// Fund the sender.
			pallet_balances::Pallet::<Runtime>::force_set_balance(
				RuntimeOrigin::root(),
				sp_runtime::MultiAddress::Id(sender.clone()),
				1_000_000_000_000,
			)
			.unwrap();

			let call = RuntimeCall::Balances(pallet_balances::Call::transfer_allow_death {
				dest: sp_runtime::MultiAddress::Id(dest),
				value: 100_000_000_000,
			});

			let origin = RuntimeOrigin::signed(sender);
			assert!(call.dispatch(origin).is_ok());
		});
	}
}

#[cfg(test)]
mod accumulate_forward_tests {
	use super::*;
	use frame_support::{
		assert_ok,
		traits::{
			fungible::{Inspect, Mutate},
			tokens::Preservation,
			OnInitialize,
		},
	};

	const ALICE: [u8; 32] = [1u8; 32];
	const BOB: [u8; 32] = [2u8; 32];

	fn new_test_ext(balances: Vec<(AccountId, Balance)>) -> sp_io::TestExternalities {
		let mut t = frame_system::GenesisConfig::<Runtime>::default().build_storage().unwrap();
		// The accumulation account is funded out of band. Without the ED, deposits are burned.
		pallet_balances::GenesisConfig::<Runtime> {
			balances: balances
				.into_iter()
				.chain([(AccumulateForward::accumulation_account(), ExistentialDeposit::get())])
				.collect(),
			..Default::default()
		}
		.assimilate_storage(&mut t)
		.unwrap();
		t.into()
	}

	fn accumulated() -> Balance {
		<Balances as Inspect<_>>::balance(&AccumulateForward::accumulation_account())
	}

	#[test]
	fn dust_accumulates_instead_of_being_burned() {
		// GIVEN Alice and Bob hold exactly the ED.
		let ed = ExistentialDeposit::get();
		new_test_ext(vec![(AccountId::from(ALICE), ed), (AccountId::from(BOB), ed)]).execute_with(
			|| {
				let issuance_before = Balances::total_issuance();
				let accumulated_before = accumulated();

				// WHEN Alice is reaped, leaving dust behind.
				let dust = ed / 2;
				assert_ok!(<Balances as Mutate<_>>::transfer(
					&AccountId::from(ALICE),
					&AccountId::from(BOB),
					ed - dust,
					Preservation::Expendable,
				));

				// THEN the dust lands in the accumulation account and issuance is unchanged.
				assert_eq!(<Balances as Inspect<_>>::balance(&AccountId::from(ALICE)), 0);
				assert_eq!(accumulated(), accumulated_before + dust);
				assert_eq!(Balances::total_issuance(), issuance_before);
			},
		);
	}

	#[test]
	fn treasury_burn_accumulates_instead_of_being_burned() {
		// GIVEN a funded treasury with no pending spends.
		let treasury = Treasury::account_id();
		new_test_ext(vec![(treasury.clone(), 1_000 * UNITS)]).execute_with(|| {
			let issuance_before = Balances::total_issuance();
			let accumulated_before = accumulated();
			let burn = Burn::get() * Treasury::pot();

			// WHEN a spend period elapses.
			System::set_block_number(SpendPeriod::get());
			<Treasury as OnInitialize<BlockNumber>>::on_initialize(SpendPeriod::get());

			// THEN the burn lands in the accumulation account and issuance is unchanged.
			assert!(burn > 0);
			assert_eq!(accumulated(), accumulated_before + burn);
			assert_eq!(<Balances as Inspect<_>>::balance(&treasury), 1_000 * UNITS - burn);
			assert_eq!(Balances::total_issuance(), issuance_before);
		});
	}

	/// Makes `author` the current block author, who receives the `ToAuthor` share of fees.
	fn set_block_author(author: &AccountId) {
		frame_support::storage::unhashed::put(
			&frame_support::storage::storage_prefix(b"Authorship", b"Author"),
			author,
		);
		assert_eq!(pallet_authorship::Pallet::<Runtime>::author().as_ref(), Some(author));
	}

	#[test]
	fn tx_fees_split_between_the_dap_and_the_author() {
		// GIVEN a block author holding the ED, as authors always do
		let (author, ed) = (AccountId::from(ALICE), ExistentialDeposit::get());
		new_test_ext(vec![(author.clone(), ed)]).execute_with(|| {
			use frame_support::traits::{fungible::Balanced, OnUnbalanced};
			set_block_author(&author);
			let issuance_before = Balances::total_issuance();
			let accumulated_before = accumulated();
			let (fee, tip) = (100 * UNITS, 10 * UNITS);

			DealWithFeesAccumulate::on_unbalanceds(
				[<Balances as Balanced<_>>::issue(fee), <Balances as Balanced<_>>::issue(tip)]
					.into_iter(),
			);

			// 80% of the fee goes to the DAP; the rest and the tip go to the author.
			assert_eq!(accumulated(), accumulated_before + fee * 80 / 100);
			assert_eq!(<Balances as Inspect<_>>::balance(&author), ed + fee * 20 / 100 + tip);
			assert_eq!(
				Balances::total_issuance(),
				issuance_before + fee + tip,
				"nothing is burned"
			);
		});
	}

	#[test]
	fn xcm_execution_fees_split_between_the_dap_and_the_author() {
		// GIVEN a block author holding the ED, as authors always do
		let (author, ed) = (AccountId::from(ALICE), ExistentialDeposit::get());
		new_test_ext(vec![(author.clone(), ed)]).execute_with(|| {
			use frame_support::traits::fungible::Balanced;
			use xcm::latest::{AssetId, Fungibility, Location, XcmContext};
			use xcm_executor::{traits::WeightTrader, AssetsInHolding};
			set_block_author(&author);
			let issuance_before = Balances::total_issuance();
			let accumulated_before = accumulated();

			// AND the fee the XCM trader charges for some weight
			let weight = Weight::from_parts(1_000_000_000, 64 * 1024);
			let context = XcmContext::with_message_id([0; 32]);
			let mut trader = <xcm_config::XcmConfig as xcm_executor::Config>::Trader::new();
			let quote = trader
				.quote_weight(weight, AssetId(Location::here()), &context)
				.expect("the trader prices weight in DOT");
			let Fungibility::Fungible(fee) = quote.fun else { panic!("the fee is fungible") };
			assert!(fee > 0, "weight is not free");

			// WHEN the weight is bought with exactly that fee and the trader is dropped
			let payment = AssetsInHolding::new_from_fungible_credit(
				AssetId(Location::here()),
				Box::new(<Balances as Balanced<_>>::issue(fee)),
			);
			let unused = trader.buy_weight(weight, payment, &context).expect("the fee covers it");
			assert!(unused.is_empty(), "the whole fee is spent");
			drop(trader);

			// THEN it is split like a transaction fee, and nothing is burned
			let to_dap = AccumulateForwardFeePercent::get() * fee;
			assert_eq!(accumulated(), accumulated_before + to_dap);
			assert_eq!(<Balances as Inspect<_>>::balance(&author), ed + fee - to_dap);
			assert_eq!(Balances::total_issuance(), issuance_before + fee, "nothing is burned");
		});
	}

	#[test]
	fn slashes_and_reward_remainders_accumulate() {
		new_test_ext(vec![]).execute_with(|| {
			use frame_support::traits::{fungible::Balanced, Currency, OnUnbalanced};
			let accumulated_before = accumulated();
			let credit = || <Balances as Balanced<_>>::issue(UNITS);
			let legacy = || <Balances as Currency<_>>::issue(UNITS);

			<Runtime as pallet_staking::Config>::Slash::on_unbalanced(credit());
			<Runtime as pallet_staking::Config>::RewardRemainder::on_unbalanced(credit());
			<Runtime as pallet_delegated_staking::Config>::OnSlash::on_unbalanced(credit());
			<Runtime as pallet_bounties::Config>::OnSlash::on_unbalanced(legacy());
			<Runtime as pallet_referenda::Config>::Slash::on_unbalanced(legacy());

			assert_eq!(accumulated(), accumulated_before + 5 * UNITS);
		});
	}

	#[test]
	fn legacy_treasury_drains_to_the_accumulation_account() {
		use crate::migrations::DrainLegacyTreasuryToAccumulationAccount as Drain;
		use frame_support::traits::OnRuntimeUpgrade;
		let (treasury, ed) = (Treasury::account_id(), ExistentialDeposit::get());

		new_test_ext(vec![(treasury.clone(), ed + 1_000 * UNITS)]).execute_with(|| {
			let issuance_before = Balances::total_issuance();
			let accumulated_before = accumulated();

			Drain::on_runtime_upgrade();

			// Everything but the ED moves, and nothing is burned.
			assert_eq!(<Balances as Inspect<_>>::balance(&treasury), ed);
			assert_eq!(accumulated(), accumulated_before + 1_000 * UNITS);
			assert_eq!(Balances::total_issuance(), issuance_before);

			// A second run is a no-op.
			Drain::on_runtime_upgrade();
			assert_eq!(accumulated(), accumulated_before + 1_000 * UNITS);
		});
	}

	#[test]
	fn legacy_treasury_drain_is_a_no_op_at_the_ed() {
		use crate::migrations::DrainLegacyTreasuryToAccumulationAccount as Drain;
		use frame_support::traits::OnRuntimeUpgrade;
		let (treasury, ed) = (Treasury::account_id(), ExistentialDeposit::get());

		new_test_ext(vec![(treasury.clone(), ed)]).execute_with(|| {
			let accumulated_before = accumulated();
			Drain::on_runtime_upgrade();
			assert_eq!(<Balances as Inspect<_>>::balance(&treasury), ed);
			assert_eq!(accumulated(), accumulated_before);
		});
	}
}
