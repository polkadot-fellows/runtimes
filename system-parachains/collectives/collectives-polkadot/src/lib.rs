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

//! # Collectives Parachain
//!
//! This parachain is for collectives that serve the Polkadot network. Each collective is defined by
//! a specialized (possibly instanced) pallet.
//!
//! ### Governance
//!
//! As a system parachain, Collectives defers its governance (namely, its `Root` origin), to its
//! Relay Chain parent, Polkadot.
//!
//! ### Collator Selection
//!
//! Collectives uses `pallet-collator-selection`, a simple first-come-first-served registration
//! system where collators can reserve a small bond to join the block producer set. There is no
//! slashing. Collective members are generally expected to run collators.

#![cfg_attr(not(feature = "std"), no_std)]
#![recursion_limit = "256"]

// Make the WASM binary available.
#[cfg(feature = "std")]
include!(concat!(env!("OUT_DIR"), "/wasm_binary.rs"));

extern crate alloc;

pub mod ambassador;
// Genesis preset configurations.
pub mod genesis_config_presets;
pub mod impls;
mod weights;
pub mod xcm_config;
// Fellowship configurations.
pub mod fellowship;
pub mod parameters;
pub use ambassador::pallet_ambassador_origins;

// Secretary Configuration
pub mod secretary;

use alloc::{borrow::Cow, boxed::Box, vec, vec::Vec};
use cumulus_pallet_parachain_system::RelayNumberMonotonicallyIncreases;
use cumulus_primitives_core::{AggregateMessageOrigin, ParaId};
use fellowship::{pallet_fellowship_origins, Architects, Fellows};
use impls::{AllianceProposalProvider, EqualOrGreatestRootCmp};
use parameters::dynamic_params;
use polkadot_runtime_common::impls::{
	ContainsParts as ContainsLocationParts, VersionedLocatableAsset,
};
use sp_api::impl_runtime_apis;
use sp_core::{crypto::KeyTypeId, OpaqueMetadata};
use sp_runtime::{
	generic, impl_opaque_keys,
	traits::{AccountIdLookup, BlakeTwo256, Block as BlockT},
	transaction_validity::{TransactionSource, TransactionValidity},
	ApplyExtrinsicResult, Perbill,
};

use sp_version::RuntimeVersion;

use codec::{Decode, DecodeWithMemTracking, Encode, MaxEncodedLen};
use frame_support::{
	construct_runtime,
	dispatch::DispatchClass,
	dynamic_params::{dynamic_pallet_params, dynamic_params},
	genesis_builder_helper::{build_state, get_preset},
	parameter_types,
	traits::{
		fungible::HoldConsideration,
		tokens::{imbalance::ResolveTo, UnityOrOuterConversion},
		ConstBool, ConstU16, ConstU32, ConstU64, ConstU8, EitherOf, EitherOfDiverse, EnsureOrigin,
		EnsureOriginWithArg, FromContains, InstanceFilter, LinearStoragePrice, TransformOrigin,
	},
	weights::{ConstantMultiplier, Weight},
	PalletId,
};
use frame_system::{
	limits::{BlockLength, BlockWeights},
	EnsureRoot,
};
use parachains_common::{
	message_queue::*, AccountId, AuraId, Balance, BlockNumber, Hash, Header, Nonce, Signature,
};
use sp_runtime::{Debug, FixedU128};
use system_parachains_constants::{
	polkadot::{
		account::*, consensus::*, currency::*, fee::WeightToFee, locations::DapStagingLocation,
	},
	AVERAGE_ON_INITIALIZE_RATIO, DAYS, HOURS, MAXIMUM_BLOCK_WEIGHT, MINUTES, NORMAL_DISPATCH_RATIO,
	SLOT_DURATION,
};
use xcm_config::{
	AssetHubLocation, DotLocation, FellowshipAdminBodyId, RelayChainLocation, SelfParaId,
	StakingPot, TreasurerBodyId, XcmOriginToTransactDispatchOrigin,
};

#[cfg(any(feature = "std", test))]
pub use sp_runtime::BuildStorage;

// Polkadot imports
use pallet_xcm::{EnsureXcm, IsVoiceOfBody};
use polkadot_runtime_common::{BlockHashCount, SlowAdjustingFeeUpdate};
use xcm::prelude::*;
use xcm_runtime_apis::{
	dry_run::{CallDryRunEffects, Error as XcmDryRunApiError, XcmDryRunEffects},
	fees::Error as XcmPaymentApiError,
};

use weights::{BlockExecutionWeight, ExtrinsicBaseWeight, RocksDbWeight};

impl_opaque_keys! {
	#[derive(MaxEncodedLen)]
	pub struct SessionKeys {
		pub aura: Aura,
	}
}

#[sp_version::runtime_version]
pub const VERSION: RuntimeVersion = RuntimeVersion {
	spec_name: Cow::Borrowed("collectives"),
	impl_name: Cow::Borrowed("collectives"),
	authoring_version: 1,
	spec_version: 2_007_002,
	impl_version: 0,
	apis: RUNTIME_API_VERSIONS,
	transaction_version: 7,
	system_version: 0,
};

/// Privileged origin that represents Root or more than two thirds of the Alliance.
pub type RootOrAllianceTwoThirdsMajority = EitherOfDiverse<
	EnsureRoot<AccountId>,
	pallet_collective::EnsureProportionMoreThan<AccountId, AllianceCollective, 2, 3>,
>;

parameter_types! {
	pub const Version: RuntimeVersion = VERSION;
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
}

// Configure FRAME pallets to include in runtime.
impl frame_system::Config for Runtime {
	type BaseCallFilter = frame_support::traits::Everything;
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
	type DbWeight = RocksDbWeight;
	type Version = Version;
	type PalletInfo = PalletInfo;
	type OnNewAccount = ();
	type OnKilledAccount = ();
	type AccountData = pallet_balances::AccountData<Balance>;
	type SystemWeightInfo = weights::frame_system::WeightInfo<Runtime>;
	type ExtensionsWeightInfo = weights::frame_system_extensions::WeightInfo<Runtime>;
	type SS58Prefix = ConstU16<0>;
	type OnSetCode = cumulus_pallet_parachain_system::ParachainSetCode<Self>;
	type MaxConsumers = frame_support::traits::ConstU32<16>;
	type SingleBlockMigrations = migrations::SingleBlockMigrations;
	type MultiBlockMigrator = ();
	type PreInherents = ();
	type PostInherents = ();
	type PostTransactions = ();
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
	pub const ExistentialDeposit: Balance = SYSTEM_PARA_EXISTENTIAL_DEPOSIT;
}

impl pallet_balances::Config for Runtime {
	type MaxLocks = ConstU32<50>;
	/// The type for recording an account's balance.
	type Balance = Balance;
	/// The ubiquitous event type.
	type RuntimeEvent = RuntimeEvent;
	type DustRemoval = AccumulateForward;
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
		DotLocation,
		DapStagingLocation,
	>;
	type TransferPeriod = ForwardPeriod;
	type MinTransferAmount = MinForwardAmount;
	type BlockNumberProvider = cumulus_pallet_parachain_system::RelaychainDataProvider<Runtime>;
	type WeightInfo = weights::pallet_accumulate_and_forward::WeightInfo<Runtime>;
}

parameter_types! {
	/// Relay Chain `TransactionByteFee` / 10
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
	type WeightToFee = WeightToFee<Self>;
	type LengthToFee = ConstantMultiplier<Balance, TransactionByteFee>;
	type FeeMultiplierUpdate = SlowAdjustingFeeUpdate<Self>;
	type OperationalFeeMultiplier = ConstU8<5>;
	type WeightInfo = weights::pallet_transaction_payment::WeightInfo<Self>;
}

#[cfg(feature = "runtime-benchmarks")]
impl pallet_transaction_payment::BenchmarkConfig for Runtime {}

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

impl pallet_utility::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type RuntimeCall = RuntimeCall;
	type PalletsOrigin = OriginCaller;
	type WeightInfo = weights::pallet_utility::WeightInfo<Runtime>;
}

parameter_types! {
	// One storage item; key size 32, value size 8; .
	pub const ProxyDepositBase: Balance = system_para_deposit(1, 40);
	// Additional storage item size of 33 bytes.
	pub const ProxyDepositFactor: Balance = system_para_deposit(0, 33);
	// One storage item; key size 32, value size 16
	pub const AnnouncementDepositBase: Balance = system_para_deposit(1, 48);
	pub const AnnouncementDepositFactor: Balance = system_para_deposit(0, 66);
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
	Default,
	Debug,
	MaxEncodedLen,
	scale_info::TypeInfo,
)]
pub enum ProxyType {
	/// Fully permissioned proxy. Can execute any call on behalf of _proxied_.
	#[default]
	Any,
	/// Can execute any call that does not transfer funds.
	NonTransfer,
	/// Proxy with the ability to reject time-delay proxy announcements.
	CancelProxy,
	/// Collator selection proxy. Can execute calls related to collator selection mechanism.
	Collator,
	/// Alliance proxy. Allows calls related to the Alliance.
	Alliance,
	/// Fellowship proxy. Allows calls related to the Fellowship.
	Fellowship,
	/// Ambassador proxy. Allows calls related to the Ambassador Program.
	Ambassador,
	/// Secretary proxy. Allows calls related to the Secretary collective
	Secretary,
	/// Can only vote on, open and place the decision deposit for Fellowship referenda of one
	/// track. Meant for the kill switch bots: a Fellow points one at their bot, so a leaked bot
	/// key can only act on that track, with that Fellow's vote and deposits.
	#[codec(index = 8)]
	Track(fellowship::tracks::TrackId),
}

/// The track of an ongoing Fellowship referendum.
///
/// Reads the referendum from storage. Proxy filters aren't metered, but it's one read and only
/// `ProxyType::Track` proxies do it.
fn fellowship_track_of(index: u32) -> Option<fellowship::tracks::TrackId> {
	use pallet_referenda::{ReferendumInfo, ReferendumInfoFor};
	match ReferendumInfoFor::<Runtime, fellowship::FellowshipReferendaInstance>::get(index) {
		Some(ReferendumInfo::Ongoing(status)) => Some(status.track),
		_ => None,
	}
}

/// `pallet_salary` calls that only pay the claimant itself.
///
/// Specifically omitting `payout_other`, which pays the claimant's salary to any account.
macro_rules! own_salary_call {
	() => {
		pallet_salary::Call::init { .. } |
			pallet_salary::Call::bump { .. } |
			pallet_salary::Call::induct { .. } |
			pallet_salary::Call::register { .. } |
			pallet_salary::Call::payout { .. } |
			pallet_salary::Call::check_payment { .. }
	};
}

macro_rules! alliance_calls {
	() => {
		pallet_alliance::Call::propose { .. } |
			pallet_alliance::Call::vote { .. } |
			pallet_alliance::Call::init_members { .. } |
			pallet_alliance::Call::disband { .. } |
			pallet_alliance::Call::set_rule { .. } |
			pallet_alliance::Call::announce { .. } |
			pallet_alliance::Call::remove_announcement { .. } |
			pallet_alliance::Call::join_alliance { .. } |
			pallet_alliance::Call::nominate_ally { .. } |
			pallet_alliance::Call::elevate_ally { .. } |
			pallet_alliance::Call::give_retirement_notice { .. } |
			pallet_alliance::Call::retire { .. } |
			pallet_alliance::Call::kick_member { .. } |
			pallet_alliance::Call::add_unscrupulous_items { .. } |
			pallet_alliance::Call::remove_unscrupulous_items { .. } |
			pallet_alliance::Call::close { .. } |
			pallet_alliance::Call::abdicate_fellow_status { .. }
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

macro_rules! collective_calls {
	() => {
		pallet_collective::Call::set_members { .. } |
			pallet_collective::Call::execute { .. } |
			pallet_collective::Call::propose { .. } |
			pallet_collective::Call::vote { .. } |
			pallet_collective::Call::disapprove_proposal { .. } |
			pallet_collective::Call::close { .. } |
			pallet_collective::Call::kill { .. } |
			pallet_collective::Call::release_proposal_cost { .. }
	};
}

macro_rules! core_fellowship_calls {
	() => {
		pallet_core_fellowship::Call::bump { .. } |
			pallet_core_fellowship::Call::set_params { .. } |
			pallet_core_fellowship::Call::set_active { .. } |
			pallet_core_fellowship::Call::approve { .. } |
			pallet_core_fellowship::Call::induct { .. } |
			pallet_core_fellowship::Call::promote { .. } |
			pallet_core_fellowship::Call::promote_fast { .. } |
			pallet_core_fellowship::Call::offboard { .. } |
			pallet_core_fellowship::Call::submit_evidence { .. } |
			pallet_core_fellowship::Call::import { .. } |
			pallet_core_fellowship::Call::import_member { .. } |
			pallet_core_fellowship::Call::set_partial_params { .. }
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

macro_rules! multisig_calls {
	() => {
		pallet_multisig::Call::as_multi_threshold_1 { .. } |
			pallet_multisig::Call::as_multi { .. } |
			pallet_multisig::Call::approve_as_multi { .. } |
			pallet_multisig::Call::cancel_as_multi { .. } |
			pallet_multisig::Call::poke_deposit { .. }
	};
}

macro_rules! preimage_calls {
	() => {
		pallet_preimage::Call::note_preimage { .. } |
			pallet_preimage::Call::unnote_preimage { .. } |
			pallet_preimage::Call::request_preimage { .. } |
			pallet_preimage::Call::unrequest_preimage { .. } |
			pallet_preimage::Call::ensure_updated { .. }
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

macro_rules! ranked_collective_calls {
	() => {
		pallet_ranked_collective::Call::add_member { .. } |
			pallet_ranked_collective::Call::promote_member { .. } |
			pallet_ranked_collective::Call::demote_member { .. } |
			pallet_ranked_collective::Call::remove_member { .. } |
			pallet_ranked_collective::Call::vote { .. } |
			pallet_ranked_collective::Call::cleanup_poll { .. } |
			pallet_ranked_collective::Call::exchange_member { .. }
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
					RuntimeCall::Preimage(preimage_calls!()) |
					RuntimeCall::Alliance(alliance_calls!()) |
					RuntimeCall::AllianceMotion(collective_calls!()) |
					RuntimeCall::FellowshipCollective(ranked_collective_calls!()) |
					RuntimeCall::FellowshipReferenda(referenda_calls!()) |
					RuntimeCall::FellowshipCore(core_fellowship_calls!()) |
					RuntimeCall::FellowshipSalary(own_salary_call!()) |
					RuntimeCall::FellowshipTreasury(treasury_calls!()) |
					RuntimeCall::AmbassadorCollective(ranked_collective_calls!()) |
					RuntimeCall::AmbassadorReferenda(referenda_calls!()) |
					RuntimeCall::AmbassadorCore(core_fellowship_calls!()) |
					RuntimeCall::AmbassadorSalary(own_salary_call!()) |
					RuntimeCall::AmbassadorTreasury(treasury_calls!())
			),
			ProxyType::CancelProxy => matches!(
				c,
				RuntimeCall::Proxy(pallet_proxy::Call::reject_announcement { .. }) |
					RuntimeCall::Utility(utility_calls!()) |
					RuntimeCall::Multisig(multisig_calls!())
			),
			ProxyType::Collator => matches!(
				c,
				RuntimeCall::CollatorSelection(collator_selection_calls!()) |
					RuntimeCall::Utility(utility_calls!()) |
					RuntimeCall::Multisig(multisig_calls!())
			),
			ProxyType::Alliance => matches!(
				c,
				RuntimeCall::AllianceMotion(collective_calls!()) |
					RuntimeCall::Alliance(alliance_calls!()) |
					RuntimeCall::Utility(utility_calls!()) |
					RuntimeCall::Multisig(multisig_calls!())
			),
			ProxyType::Track(track) => match c {
				RuntimeCall::FellowshipCollective(pallet_ranked_collective::Call::vote {
					poll,
					..
				}) |
				RuntimeCall::FellowshipReferenda(
					pallet_referenda::Call::place_decision_deposit { index: poll },
				) => fellowship_track_of(*poll) == Some(*track),
				RuntimeCall::FellowshipReferenda(pallet_referenda::Call::submit {
					proposal_origin,
					..
				}) => {
					use pallet_referenda::TracksInfo as _;
					fellowship::tracks::TracksInfo::track_for(proposal_origin) == Ok(*track)
				},
				_ => false,
			},
			ProxyType::Fellowship => matches!(
				c,
				RuntimeCall::FellowshipCollective(ranked_collective_calls!()) |
					RuntimeCall::FellowshipReferenda(referenda_calls!()) |
					RuntimeCall::FellowshipCore(core_fellowship_calls!()) |
					RuntimeCall::FellowshipSalary(own_salary_call!()) |
					RuntimeCall::Utility(utility_calls!()) |
					RuntimeCall::Multisig(multisig_calls!())
			),
			ProxyType::Ambassador => matches!(
				c,
				RuntimeCall::AmbassadorCollective(ranked_collective_calls!()) |
					RuntimeCall::AmbassadorReferenda(referenda_calls!()) |
					RuntimeCall::AmbassadorCore(core_fellowship_calls!()) |
					RuntimeCall::AmbassadorSalary(own_salary_call!()) |
					RuntimeCall::Utility(utility_calls!()) |
					RuntimeCall::Multisig(multisig_calls!())
			),
			ProxyType::Secretary => matches!(
				c,
				RuntimeCall::SecretaryCollective(ranked_collective_calls!()) |
					RuntimeCall::SecretarySalary(own_salary_call!()) |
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
			// Only list proxy types whose calls are all allowed by `NonTransfer`.
			(
				ProxyType::NonTransfer,
				ProxyType::CancelProxy |
				ProxyType::Collator |
				ProxyType::Alliance |
				ProxyType::Fellowship |
				ProxyType::Ambassador |
				ProxyType::Track(_),
			) => true,
			// It allows every Fellowship referenda and voting call.
			(ProxyType::Fellowship, ProxyType::Track(_)) => true,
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
	type MaxProxies = ConstU32<32>;
	type WeightInfo = weights::pallet_proxy::WeightInfo<Runtime>;
	type MaxPending = ConstU32<32>;
	type CallHasher = BlakeTwo256;
	type AnnouncementDepositBase = AnnouncementDepositBase;
	type AnnouncementDepositFactor = AnnouncementDepositFactor;
	type BlockNumberProvider = System;
}

parameter_types! {
	pub const ReservedXcmpWeight: Weight = MAXIMUM_BLOCK_WEIGHT.saturating_div(4);
	pub const ReservedDmpWeight: Weight = MAXIMUM_BLOCK_WEIGHT.saturating_div(4);
	pub const RelayOrigin: AggregateMessageOrigin = AggregateMessageOrigin::Parent;
}

impl cumulus_pallet_parachain_system::Config for Runtime {
	type SchedulingSignatureVerifier = ();
	type RuntimeEvent = RuntimeEvent;
	type OnSystemEvent = ();
	type SelfParaId = parachain_info::Pallet<Runtime>;
	type DmpQueue = frame_support::traits::EnqueueWithOrigin<MessageQueue, RelayOrigin>;
	type ReservedDmpWeight = ReservedDmpWeight;
	type OutboundXcmpMessageSource = XcmpQueue;
	type XcmpMessageHandler = XcmpQueue;
	type ReservedXcmpWeight = ReservedXcmpWeight;
	type CheckAssociatedRelayNumber = RelayNumberMonotonicallyIncreases;
	type ConsensusHook = ConsensusHook;
	type WeightInfo = weights::cumulus_pallet_parachain_system::WeightInfo<Runtime>;
	type RelayParentOffset = ConstU32<0>;
}

type ConsensusHook = cumulus_pallet_aura_ext::FixedVelocityConsensusHook<
	Runtime,
	RELAY_CHAIN_SLOT_DURATION_MILLIS,
	BLOCK_PROCESSING_VELOCITY,
	UNINCLUDED_SEGMENT_CAPACITY,
>;

impl parachain_info::Config for Runtime {}

parameter_types! {
	pub MessageQueueServiceWeight: Weight = Perbill::from_percent(35) * RuntimeBlockWeights::get().max_block;
	pub MessageQueueIdleServiceWeight: Weight = Perbill::from_percent(20) * RuntimeBlockWeights::get().max_block;
}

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
	type ServiceWeight = MessageQueueServiceWeight;
	type IdleMaxServiceWeight = MessageQueueIdleServiceWeight;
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
	type ControllerOrigin = EitherOfDiverse<EnsureRoot<AccountId>, Fellows>;
	type ControllerOriginConverter = XcmOriginToTransactDispatchOrigin;
	type WeightInfo = weights::cumulus_pallet_xcmp_queue::WeightInfo<Runtime>;
	type PriceForSiblingDelivery = PriceForSiblingParachainDelivery;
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
	type ShouldEndSession = pallet_session::PeriodicSessions<ConstU32<PERIOD>, ConstU32<OFFSET>>;
	type NextSessionRotation = pallet_session::PeriodicSessions<ConstU32<PERIOD>, ConstU32<OFFSET>>;
	type SessionManager = CollatorSelection;
	// Essentially just Aura, but let's be pedantic.
	type SessionHandler = <SessionKeys as sp_runtime::traits::OpaqueKeys>::KeyTypeIdProviders;
	type Keys = SessionKeys;
	type WeightInfo = weights::pallet_session::WeightInfo<Runtime>;
	type DisablingStrategy = ();
	type Currency = Balances;
	type KeyDeposit = SessionKeyDeposit;
}

impl pallet_aura::Config for Runtime {
	type AuthorityId = AuraId;
	type DisabledValidators = ();
	type MaxAuthorities = ConstU32<100_000>;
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
	EitherOf<
		EnsureXcm<IsVoiceOfBody<RelayChainLocation, StakingAdminBodyId>>,
		EnsureXcm<IsVoiceOfBody<AssetHubLocation, StakingAdminBodyId>>,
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
	type KickThreshold = ConstU32<PERIOD>;
	type ValidatorId = <Self as frame_system::Config>::AccountId;
	type ValidatorIdOf = pallet_collator_selection::IdentityCollator;
	type ValidatorRegistration = Session;
	type WeightInfo = weights::pallet_collator_selection::WeightInfo<Runtime>;
}

pub const ALLIANCE_MOTION_DURATION: BlockNumber = 5 * DAYS;

parameter_types! {
	pub const AllianceMotionDuration: BlockNumber = ALLIANCE_MOTION_DURATION;
	pub MaxProposalWeight: Weight = Perbill::from_percent(50) * RuntimeBlockWeights::get().max_block;
}
pub const ALLIANCE_MAX_PROPOSALS: u32 = 100;
pub const ALLIANCE_MAX_MEMBERS: u32 = 100;

parameter_types! {
	// This configuration causes the deposit amount to increase with the number of active proposals.
	// 1 proposal = 1 DOT, 5 = 1, 10 = 2, 25 = 10, 50 = 117, 75 = 1271, 100 = 13780
	pub const AllianceProposalDepositGrowthFactor: FixedU128 = FixedU128::from_rational(11, 10);
	pub const AllianceBaseProposalDeposit: Balance = UNITS;
	pub const AllianceProposalRoundPrecision: u32 = 10;
	pub const AllianceProposalHoldReason: RuntimeHoldReason =
		RuntimeHoldReason::AllianceMotion(pallet_collective::HoldReason::ProposalSubmission);
}

type AllianceDeposit = pallet_collective::deposit::Round<
	AllianceProposalRoundPrecision,
	pallet_collective::deposit::Geometric<
		AllianceProposalDepositGrowthFactor,
		AllianceBaseProposalDeposit,
	>,
>;

type AllianceCollective = pallet_collective::Instance1;
impl pallet_collective::Config<AllianceCollective> for Runtime {
	type RuntimeOrigin = RuntimeOrigin;
	type Proposal = RuntimeCall;
	type RuntimeEvent = RuntimeEvent;
	type MotionDuration = AllianceMotionDuration;
	type MaxProposals = ConstU32<ALLIANCE_MAX_PROPOSALS>;
	type MaxMembers = ConstU32<ALLIANCE_MAX_MEMBERS>;
	type DefaultVote = pallet_collective::MoreThanMajorityThenPrimeDefaultVote;
	type SetMembersOrigin = EnsureRoot<AccountId>;
	type WeightInfo = weights::pallet_collective::WeightInfo<Runtime>;
	type MaxProposalWeight = MaxProposalWeight;
	type DisapproveOrigin = EnsureRoot<AccountId>;
	type KillOrigin = EnsureRoot<AccountId>;
	type Consideration =
		HoldConsideration<AccountId, Balances, AllianceProposalHoldReason, AllianceDeposit, u32>;
}

pub const MAX_FELLOWS: u32 = ALLIANCE_MAX_MEMBERS;
pub const MAX_ALLIES: u32 = 100;

parameter_types! {
	pub const AllyDeposit: Balance = 1_000 * UNITS; // 1,000 DOT bond to join as an Ally
	// The number of blocks a member must wait between giving a retirement notice and retiring.
	// Supposed to be greater than time required to `kick_member` with alliance motion.
	pub const AllianceRetirementPeriod: BlockNumber = (90 * DAYS) + ALLIANCE_MOTION_DURATION;
}

impl pallet_alliance::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Proposal = RuntimeCall;
	type AdminOrigin = RootOrAllianceTwoThirdsMajority;
	type MembershipManager = RootOrAllianceTwoThirdsMajority;
	type AnnouncementOrigin = RootOrAllianceTwoThirdsMajority;
	type Currency = Balances;
	type Slashed = pallet_accumulate_and_forward::LegacyAdapter<Runtime, Balances>;
	type InitializeMembers = AllianceMotion;
	type MembershipChanged = AllianceMotion;
	type RetirementPeriod = AllianceRetirementPeriod;
	type IdentityVerifier = (); // Don't block accounts on identity criteria
	type ProposalProvider = AllianceProposalProvider<Runtime, AllianceCollective>;
	type MaxProposals = ConstU32<ALLIANCE_MAX_MEMBERS>;
	type MaxFellows = ConstU32<MAX_FELLOWS>;
	type MaxAllies = ConstU32<MAX_ALLIES>;
	type MaxUnscrupulousItems = ConstU32<100>;
	type MaxWebsiteUrlLength = ConstU32<255>;
	type MaxAnnouncementsCount = ConstU32<100>;
	type MaxMembersCount = ConstU32<ALLIANCE_MAX_MEMBERS>;
	type AllyDeposit = AllyDeposit;
	type WeightInfo = weights::pallet_alliance::WeightInfo<Runtime>;
}

parameter_types! {
	pub MaximumSchedulerWeight: Weight = Perbill::from_percent(80) * RuntimeBlockWeights::get().max_block;
}

#[cfg(not(feature = "runtime-benchmarks"))]
parameter_types! {
	pub const MaxScheduledPerBlock: u32 = 50;
}

#[cfg(feature = "runtime-benchmarks")]
parameter_types! {
	pub const MaxScheduledPerBlock: u32 = 200;
}

impl pallet_scheduler::Config for Runtime {
	type RuntimeOrigin = RuntimeOrigin;
	type RuntimeEvent = RuntimeEvent;
	type PalletsOrigin = OriginCaller;
	type RuntimeCall = RuntimeCall;
	type MaximumWeight = MaximumSchedulerWeight;
	type ScheduleOrigin = EitherOfDiverse<EnsureRoot<AccountId>, Architects>;
	type MaxScheduledPerBlock = MaxScheduledPerBlock;
	type WeightInfo = weights::pallet_scheduler::WeightInfo<Runtime>;
	type OriginPrivilegeCmp = EqualOrGreatestRootCmp;
	type Preimages = Preimage;
	type BlockNumberProvider = System;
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

/// The [frame_support::traits::tokens::ConversionFromAssetBalance] implementation provided by the
/// `AssetRate` pallet instance.
///
/// With additional decoration to identify different IDs/locations of
/// native asset and provide a one-to-one balance conversion for them.
pub type AssetRateWithNative = UnityOrOuterConversion<
	ContainsLocationParts<
		FromContains<
			xcm_builder::IsSiblingSystemParachain<ParaId, SelfParaId>,
			xcm_builder::IsParentsOnly<ConstU8<1>>,
		>,
	>,
	AssetRate,
>;

impl pallet_asset_rate::Config for Runtime {
	type WeightInfo = weights::pallet_asset_rate::WeightInfo<Runtime>;
	type RuntimeEvent = RuntimeEvent;
	type CreateOrigin = EitherOfDiverse<
		EnsureRoot<AccountId>,
		EitherOfDiverse<
			EitherOf<
				EnsureXcm<IsVoiceOfBody<RelayChainLocation, TreasurerBodyId>>,
				EnsureXcm<IsVoiceOfBody<AssetHubLocation, TreasurerBodyId>>,
			>,
			Fellows,
		>,
	>;
	type RemoveOrigin = Self::CreateOrigin;
	type UpdateOrigin = Self::CreateOrigin;
	type Currency = Balances;
	type AssetKind = VersionedLocatableAsset;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = polkadot_runtime_common::impls::benchmarks::AssetRateArguments;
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
		Timestamp: pallet_timestamp = 2,
		ParachainInfo: parachain_info = 3,
		WeightReclaim: cumulus_pallet_weight_reclaim = 4,

		// Monetary stuff.
		Balances: pallet_balances = 10,
		TransactionPayment: pallet_transaction_payment = 11,
		AccumulateForward: pallet_accumulate_and_forward = 12,

		// Collator support. the order of these 5 are important and shall not change.
		Authorship: pallet_authorship = 20,
		CollatorSelection: pallet_collator_selection = 21,
		Session: pallet_session = 22,
		Aura: pallet_aura = 23,
		AuraExt: cumulus_pallet_aura_ext = 24,

		// XCM helpers.
		XcmpQueue: cumulus_pallet_xcmp_queue = 30,
		PolkadotXcm: pallet_xcm = 31,
		CumulusXcm: cumulus_pallet_xcm = 32,
		// DmpQueue: cumulus_pallet_dmp_queue = 33, removed
		MessageQueue: pallet_message_queue = 34,

		// Handy utilities.
		Utility: pallet_utility = 40,
		Multisig: pallet_multisig = 41,
		Proxy: pallet_proxy = 42,
		Preimage: pallet_preimage = 43,
		Scheduler: pallet_scheduler = 44,
		AssetRate: pallet_asset_rate = 45,
		Parameters: pallet_parameters = 46,

		// The main stage.

		// The Alliance.
		Alliance: pallet_alliance = 50,
		AllianceMotion: pallet_collective::<Instance1> = 51,

		// The Fellowship.
		// pub type FellowshipCollectiveInstance = pallet_ranked_collective::Instance1;
		FellowshipCollective: pallet_ranked_collective::<Instance1> = 60,
		// pub type FellowshipReferendaInstance = pallet_referenda::Instance1;
		FellowshipReferenda: pallet_referenda::<Instance1> = 61,
		FellowshipOrigins: pallet_fellowship_origins = 62,
		// pub type FellowshipCoreInstance = pallet_core_fellowship::Instance1;
		FellowshipCore: pallet_core_fellowship::<Instance1> = 63,
		// pub type FellowshipSalaryInstance = pallet_salary::Instance1;
		FellowshipSalary: pallet_salary::<Instance1> = 64,
		// pub type FellowshipTreasuryInstance = pallet_treasury::Instance1;
		FellowshipTreasury: pallet_treasury::<Instance1> = 65,

		// Ambassador Program.
		AmbassadorCollective: pallet_ranked_collective::<Instance2> = 70,
		AmbassadorReferenda: pallet_referenda::<Instance2> = 71,
		AmbassadorOrigins: pallet_ambassador_origins = 72,
		AmbassadorCore: pallet_core_fellowship::<Instance2> = 73,
		AmbassadorSalary: pallet_salary::<Instance2> = 74,
		AmbassadorTreasury: pallet_treasury::<Instance2> = 75,

		// The Secretary Collective
		// pub type SecretaryCollectiveInstance = pallet_ranked_collective::instance3;
		SecretaryCollective: pallet_ranked_collective::<Instance3> = 80,
		// pub type SecretarySalaryInstance = pallet_salary::Instance3;
		SecretarySalary: pallet_salary::<Instance3> = 81,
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

/// The `TransactionExtension` to the basic transaction logic.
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
		pallet_transaction_payment::ChargeTransactionPayment<Runtime>,
		frame_metadata_hash_extension::CheckMetadataHash<Runtime>,
	),
>;
/// Unchecked extrinsic type as expected by this runtime.
pub type UncheckedExtrinsic =
	generic::UncheckedExtrinsic<Address, RuntimeCall, Signature, TxExtension>;

/// The runtime migrations per release.
#[allow(deprecated, missing_docs)]
pub mod migrations {
	use super::*;

	/// Unreleased migrations. Add new ones here:
	pub type Unreleased = (
		// `pallet-core-fellowship` storage v1 -> v2 (polkadot-sdk#6978): both instances switch
		// from local to Relay Chain block numbers.
		pallet_core_fellowship::migration::MigrateV1ToV2<
			Runtime,
			CoreFellowshipToRelayBlockNumber,
			fellowship::FellowshipCoreInstance,
		>,
		pallet_core_fellowship::migration::MigrateV1ToV2<
			Runtime,
			CoreFellowshipToRelayBlockNumber,
			ambassador::AmbassadorCoreInstance,
		>,
		DrainLegacyTreasury<LegacyTreasuryAccount>,
		DrainLegacyTreasury<LegacyRelayTreasuryAccount>,
		// polkadot-sdk#12876: `LastProcessedHrmpMessage` gains the HRMP sender.
		cumulus_pallet_parachain_system::migration::MigrateV3ToV4<crate::Runtime>,
		// polkadot-sdk#13259: Proposals are rekeyed by `hash((call, threshold))`.
		pallet_collective::migrations::v5::MigrateToV5<Runtime, AllianceCollective>,
	);

	parameter_types! {
		/// The local `py/trsry` account.
		pub LegacyTreasuryAccount: AccountId =
			sp_runtime::traits::AccountIdConversion::into_account_truncating(&system_parachains_constants::TREASURY_PALLET_ID);
		/// The Relay Chain treasury's account here, which collected XCM delivery fees before the
		/// DAP.
		pub LegacyRelayTreasuryAccount: AccountId =
			<xcm_config::LocationToAccountId as xcm_executor::traits::ConvertLocation<_>>::convert_location(
				&Location::new(1, PalletInstance(polkadot_runtime_constants::TREASURY_PALLET_ID)),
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

	/// Relay Chain blocks per local block: this chain builds at most one block per slot, and its
	/// slots are twice as long as the Relay Chain's.
	pub const RELAY_BLOCKS_PER_LOCAL_BLOCK: BlockNumber =
		(SLOT_DURATION / RELAY_CHAIN_SLOT_DURATION_MILLIS as u64) as BlockNumber;
	// The conversion below relies on one block per slot and on each block waiting for the
	// previous one to be included (no async backing). Once the migration has run on-chain, remove
	// it together with this assertion, the constant and the converter.
	const _: () = assert!(
		BLOCK_PROCESSING_VELOCITY == 1 &&
			UNINCLUDED_SEGMENT_CAPACITY == 1 &&
			SLOT_DURATION.is_multiple_of(RELAY_CHAIN_SLOT_DURATION_MILLIS as u64)
	);

	type RelayBlockNumber = <cumulus_pallet_parachain_system::RelaychainDataProvider<Runtime> as
		sp_runtime::traits::BlockNumberProvider>::BlockNumber;

	/// Converts `pallet-core-fellowship` block numbers from local to Relay Chain blocks.
	///
	/// Durations (the periods in `Params`) are the intended lengths of time, so they scale
	/// exactly: `n` local blocks become `n * RELAY_BLOCKS_PER_LOCAL_BLOCK` relay blocks. Past
	/// drift (missed slots) is deliberately ignored: the Relay Chain keeps time more regularly
	/// than this chain, so relay blocks are closer to the intended periods.
	///
	/// Moments (each member's `last_promotion` and `last_proof`) are placed their converted
	/// distance before the current relay block. Each local block is built on a relay parent at
	/// least two relay blocks after the previous one's, because it waits for that block's
	/// inclusion. So the converted distance never exceeds the real one, and a converted moment
	/// is never earlier than the real one; any missed slots only move it later.
	///
	/// For `last_proof` this favors the member: demotion can never come early. For
	/// `last_promotion` it can delay promotion eligibility by the drift since the member's last
	/// promotion, compared with real time. That is accepted: early demotion must be impossible,
	/// a late promotion is tolerable, and at the upgrade every member's eligibility is exactly
	/// what it was in local blocks.
	pub struct CoreFellowshipToRelayBlockNumber;
	impl pallet_core_fellowship::migration::v2::ConvertBlockNumber<BlockNumber, RelayBlockNumber>
		for CoreFellowshipToRelayBlockNumber
	{
		fn equivalent_moment_in_time(local_moment: BlockNumber) -> RelayBlockNumber {
			let local_now = System::block_number();
			let relay_now = ParachainSystem::last_relay_block_number();
			let relay_distance = Self::equivalent_block_duration(local_now.abs_diff(local_moment));
			if local_moment <= local_now {
				relay_now.saturating_sub(relay_distance)
			} else {
				relay_now.saturating_add(relay_distance)
			}
		}

		fn equivalent_block_duration(local_duration: BlockNumber) -> RelayBlockNumber {
			local_duration.saturating_mul(RELAY_BLOCKS_PER_LOCAL_BLOCK)
		}
	}

	/// All migrations that will run on the next runtime upgrade.
	pub type SingleBlockMigrations = Unreleased;

	/// MBM migrations to apply on runtime upgrade.
	pub type MbmMigrations = ();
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
mod benches {
	use super::*;
	use polkadot_runtime_constants::system_parachain::AssetHubParaId;
	use system_parachains_constants::polkadot::locations::AssetHubLocation;

	frame_benchmarking::define_benchmarks!(
		[frame_system, SystemBench::<Runtime>]
		[frame_system_extensions, SystemExtensionsBench::<Runtime>]
		[pallet_balances, Balances]
		[pallet_accumulate_and_forward, AccumulateForward]
		[pallet_message_queue, MessageQueue]
		[pallet_multisig, Multisig]
		[pallet_parameters, Parameters]
		[pallet_proxy, Proxy]
		[pallet_session, SessionBench::<Runtime>]
		[pallet_utility, Utility]
		[pallet_timestamp, Timestamp]
		[pallet_collator_selection, CollatorSelection]
		[cumulus_pallet_parachain_system, ParachainSystem]
		[cumulus_pallet_weight_reclaim, WeightReclaim]
		[cumulus_pallet_xcmp_queue, XcmpQueue]
		[pallet_alliance, Alliance]
		[pallet_collective, AllianceMotion]
		[pallet_preimage, Preimage]
		[pallet_scheduler, Scheduler]
		[pallet_referenda, FellowshipReferenda]
		[pallet_ranked_collective, FellowshipCollective]
		[pallet_core_fellowship, FellowshipCore]
		[pallet_salary, FellowshipSalary]
		[pallet_transaction_payment, TransactionPayment]
		[pallet_treasury, FellowshipTreasury]
		[pallet_asset_rate, AssetRate]
		[pallet_referenda, AmbassadorReferenda]
		[pallet_ranked_collective, AmbassadorCollective]
		[pallet_core_fellowship, AmbassadorCore]
		[pallet_salary, AmbassadorSalary]
		[pallet_treasury, AmbassadorTreasury]
		[pallet_ranked_collective, SecretaryCollective]
		[pallet_salary, SecretarySalary]
		// XCM
		[pallet_xcm, PalletXcmExtrinsicsBenchmark::<Runtime>]
		[pallet_xcm_benchmarks::fungible, XcmBalances]
		[pallet_xcm_benchmarks::generic, XcmGeneric]
	);

	use frame_benchmarking::BenchmarkError;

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

	use xcm_config::DotLocation;

	parameter_types! {
		pub ExistentialDepositAsset: Option<Asset> = Some((
			DotLocation::get(),
			ExistentialDeposit::get()
		).into());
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
			// Relay/native token can be teleported between Collectives and Asset Hub.
			Some((
				Asset { fun: Fungible(ExistentialDeposit::get()), id: AssetId(Parent.into()) },
				AssetHubLocation::get(),
			))
		}

		fn reserve_transferable_asset_and_dest() -> Option<(Asset, Location)> {
			// Reserve transfers are disabled on Collectives.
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
				AssetId(DotLocation::get()),
				alloc::boxed::Box::new(MockCredit(1_000_000 * UNITS)),
			);
			holding
		}
	}

	parameter_types! {
		pub TrustedTeleporter: Option<(Location, Asset)> = Some((
			AssetHubLocation::get(),
			Asset { fun: Fungible(UNITS), id: AssetId(DotLocation::get()) },
		));
		pub const CheckedAccount: Option<(AccountId, xcm_builder::MintLocation)> = None;
		pub const TrustedReserve: Option<(Location, Asset)> = None;
	}

	impl pallet_xcm_benchmarks::fungible::Config for Runtime {
		type TransactAsset = Balances;

		type CheckedAccount = CheckedAccount;
		type TrustedTeleporter = TrustedTeleporter;
		type TrustedReserve = TrustedReserve;

		fn get_asset() -> Asset {
			Asset { id: AssetId(DotLocation::get()), fun: Fungible(UNITS) }
		}
	}

	impl pallet_xcm_benchmarks::generic::Config for Runtime {
		type TransactAsset = Balances;
		type RuntimeCall = RuntimeCall;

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
			let assets: Assets = (AssetId(DotLocation::get()), 1_000 * UNITS).into();
			let ticket = Location { parents: 0, interior: Here };
			Ok((origin, ticket, assets))
		}

		fn worst_case_for_trader() -> Result<(Asset, WeightLimit), BenchmarkError> {
			Ok((
				Asset { id: AssetId(DotLocation::get()), fun: Fungible(1_000_000 * UNITS) },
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
	pub use frame_benchmarking::BenchmarkList;
	pub use frame_support::traits::{StorageInfoTrait, WhitelistedStorageKeys};
	pub use frame_system_benchmarking::{
		extensions::Pallet as SystemExtensionsBench, Pallet as SystemBench,
	};
	pub use pallet_xcm::benchmarking::Pallet as PalletXcmExtrinsicsBenchmark;
	pub use sp_storage::TrackedStorageKey;

	// This is defined once again in dispatch_benchmark, because list_benchmarks!
	// and add_benchmarks! are macros exported by define_benchmarks! macros and those types
	// are referenced in that call.
	pub type XcmBalances = pallet_xcm_benchmarks::fungible::Pallet<Runtime>;
	pub type XcmGeneric = pallet_xcm_benchmarks::generic::Pallet<Runtime>;
}

#[cfg(feature = "runtime-benchmarks")]
use benches::*;

impl_runtime_apis! {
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
			0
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
			let acceptable_assets = vec![AssetId(xcm_config::DotLocation::get())];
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

	impl cumulus_primitives_core::GetParachainInfo<Block> for Runtime {
		fn parachain_id() -> ParaId {
			ParachainInfo::parachain_id()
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
			let mut batches = Vec::<frame_benchmarking::BenchmarkBatch>::new();
			let params = (&config, &whitelist);
			add_benchmarks!(params, batches);

			Ok(batches)
		}
	}
}

cumulus_pallet_parachain_system::register_validate_block! {
	Runtime = Runtime,
	BlockExecutor = cumulus_pallet_aura_ext::BlockExecutor::<Runtime, Executive>,
}

#[test]
fn fellowship_salary_pallet_index() {
	use frame_support::pallet_prelude::PalletInfoAccess;
	// Remote accounts with funds depend on this pallet staying in the same index.
	assert_eq!(
		<FellowshipSalary as PalletInfoAccess>::index() as u8,
		collectives_polkadot_runtime_constants::FELLOWSHIP_SALARY_PALLET_INDEX
	);
}

#[test]
fn fellowship_treasury_pallet_index() {
	use frame_support::pallet_prelude::PalletInfoAccess;
	// Remote accounts with funds depend on this pallet staying in the same index.
	assert_eq!(
		<FellowshipTreasury as PalletInfoAccess>::index() as u8,
		collectives_polkadot_runtime_constants::FELLOWSHIP_TREASURY_PALLET_INDEX
	);
}

#[test]
fn test_ed_is_one_tenth_of_relay() {
	let relay_ed = polkadot_runtime_constants::currency::EXISTENTIAL_DEPOSIT;
	let collectives_ed = ExistentialDeposit::get();
	assert_eq!(relay_ed / 10, collectives_ed);
}

#[test]
fn test_transasction_byte_fee_is_one_twentieth_of_relay() {
	let relay_tbf = polkadot_runtime_constants::fee::TRANSACTION_BYTE_FEE;
	let parachain_tbf = TransactionByteFee::get();
	assert_eq!(relay_tbf / 20, parachain_tbf);
}

#[test]
fn scheduler_weight_is_sane() {
	use pallet_scheduler::WeightInfo;
	type W = <Runtime as pallet_scheduler::Config>::WeightInfo;

	fn lookup_weight(s: u32) -> Weight {
		W::service_agendas_base() +
			W::service_agenda_base(
				<Runtime as pallet_scheduler::Config>::MaxScheduledPerBlock::get(),
			) + W::service_task_base() +
			W::service_task_fetched(s) +
			W::service_task_named() +
			W::service_task_periodic()
	}

	let limit = Perbill::from_percent(90) * MaximumSchedulerWeight::get();

	let small_lookup = lookup_weight(128);
	assert!(small_lookup.all_lte(limit), "Must be possible to submit a small lookup");

	let medium_lookup = lookup_weight(1024);
	assert!(medium_lookup.all_lte(limit), "Must be possible to submit a medium lookup");

	let large_lookup = lookup_weight(1024 * 1024);
	assert!(large_lookup.all_lte(limit), "Must be possible to submit a large lookup");
}

/// Verifies the deposit curve documented on `AllianceProposalDepositGrowthFactor`:
/// 1 proposal = 1 DOT, 5 = 1, 10 = 2, 25 = 10, 50 = 117, 75 = 1271, 100 = 13780.
#[test]
fn alliance_deposit_matches_documented_curve() {
	use sp_runtime::traits::Convert;

	let cases: &[(u32, Balance)] = &[
		(1, UNITS),
		(5, UNITS),
		(10, 2 * UNITS),
		(25, 10 * UNITS),
		(50, 117 * UNITS),
		(75, 1271 * UNITS),
		(ALLIANCE_MAX_PROPOSALS, 13780 * UNITS),
	];

	for (proposals, expected) in cases {
		let actual = <AllianceDeposit as Convert<u32, Balance>>::convert(*proposals);
		assert_eq!(
			actual, *expected,
			"AllianceDeposit at {} proposals: expected {} plancks, got {}",
			proposals, expected, actual
		);
	}
}

#[test]
fn core_fellowship_migrates_to_relay_block_numbers() {
	use frame_support::traits::{GetStorageVersion, OnRuntimeUpgrade, StorageVersion};
	use pallet_core_fellowship::{
		migration::{v1, v2::ConvertBlockNumber, MigrateV1ToV2},
		MemberStatus,
	};
	use sp_runtime::BoundedVec;

	type Converter = migrations::CoreFellowshipToRelayBlockNumber;
	type Instance = fellowship::FellowshipCoreInstance;

	sp_io::TestExternalities::new(Default::default()).execute_with(|| {
		// One 12s local block is two 6s relay blocks.
		assert_eq!(migrations::RELAY_BLOCKS_PER_LOCAL_BLOCK, 2);

		let local_now = 10_000;
		let relay_now = 1_000_000;
		System::set_block_number(local_now);
		cumulus_pallet_parachain_system::LastRelayChainBlockNumber::<Runtime>::put(relay_now);

		// Durations double; moments keep their converted distance from now.
		assert_eq!(Converter::equivalent_block_duration(300), 600);
		assert_eq!(Converter::equivalent_moment_in_time(local_now), relay_now);
		assert_eq!(Converter::equivalent_moment_in_time(9_000), relay_now - 2_000);
		assert_eq!(Converter::equivalent_moment_in_time(10_500), relay_now + 1_000);
		assert_eq!(Converter::equivalent_moment_in_time(0), relay_now - 20_000);

		// The full v1 -> v2 migration.
		let who = AccountId::from([1u8; 32]);
		v1::Params::<Runtime, Instance>::put(v1::ParamsOf::<Runtime, Instance> {
			active_salary: BoundedVec::truncate_from(vec![10, 20]),
			passive_salary: BoundedVec::truncate_from(vec![5, 10]),
			demotion_period: BoundedVec::truncate_from(vec![100, 200]),
			min_promotion_period: BoundedVec::truncate_from(vec![0, 300]),
			offboard_timeout: 50,
		});
		v1::Member::<Runtime, Instance>::insert(
			&who,
			MemberStatus { is_active: true, last_promotion: 4_000, last_proof: 9_000 },
		);
		StorageVersion::new(1).put::<FellowshipCore>();

		MigrateV1ToV2::<Runtime, Converter, Instance>::on_runtime_upgrade();

		assert_eq!(FellowshipCore::on_chain_storage_version(), StorageVersion::new(2));
		let params = pallet_core_fellowship::Params::<Runtime, Instance>::get();
		assert_eq!(params.active_salary.into_inner(), vec![10, 20]);
		assert_eq!(params.passive_salary.into_inner(), vec![5, 10]);
		assert_eq!(params.demotion_period.into_inner(), vec![200, 400]);
		assert_eq!(params.min_promotion_period.into_inner(), vec![0, 600]);
		assert_eq!(params.offboard_timeout, 100);
		assert_eq!(
			pallet_core_fellowship::Member::<Runtime, Instance>::get(&who),
			Some(MemberStatus {
				is_active: true,
				last_promotion: relay_now - 12_000,
				last_proof: relay_now - 2_000,
			})
		);
	});
}
