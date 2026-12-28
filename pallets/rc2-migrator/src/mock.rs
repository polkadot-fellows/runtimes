// Copyright (C) Polkadot Fellows.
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
// along with Polkadot. If not, see <http://www.gnu.org/licenses/>.

//! Test runtime for `pallet-rc2-migrator`.

use crate as pallet_rc2_migrator;
use crate::{AssetTrap, AssetTraps, HeldAssetTraps};
use codec::{Decode, DecodeWithMemTracking, Encode, MaxEncodedLen};
use frame_support::{
	derive_impl, ord_parameter_types, parameter_types,
	traits::{
		fungible::{HoldConsideration, InspectHold, Mutate, MutateHold},
		tokens::{PayFromAccount, UnityAssetBalanceConversion},
		ConstU128, ConstU32, ConstU64, Contains, InstanceFilter, LinearStoragePrice,
		LockableCurrency, NeverEnsureOrigin, OnInitialize, ReservableCurrency, Time,
		WithdrawReasons,
	},
	weights::Weight,
	PalletId,
};
use frame_system::{EnsureRoot, EnsureSignedBy};
use migrator_types::PortableProxyType;
use polkadot_parachain_primitives::primitives::{HrmpChannelId, Id as ParaId};
use polkadot_runtime_common::paras_registrar;
use runtime_parachains::{
	configuration, dmp, hrmp as parachains_hrmp, on_demand, origin as parachains_origin, paras,
	shared,
};
use scale_info::TypeInfo;
use sp_core::H256;
use sp_runtime::{
	traits::{AccountIdConversion, BlakeTwo256, Hash, IdentityLookup},
	transaction_validity::TransactionPriority,
	AccountId32, BuildStorage, FixedU128, Permill,
};
use xcm::prelude::*;

type UncheckedExtrinsic = frame_system::mocking::MockUncheckedExtrinsic<Test>;
type Block = frame_system::mocking::MockBlock<Test>;
pub type AccountId = AccountId32;

// The pallets that take deposits are the real ones, so every expected reserve in the tests is
// placed the way the live chain placed it.
frame_support::construct_runtime! {
	pub enum Test {
		System: frame_system,
		Balances: pallet_balances,
		Configuration: configuration,
		ParasShared: shared,
		Parachains: paras,
		Dmp: dmp,
		Hrmp: parachains_hrmp,
		ParachainsOrigin: parachains_origin,
		Registrar: paras_registrar,
		Proxy: pallet_proxy,
		Multisig: pallet_multisig,
		Preimage: pallet_preimage,
		Treasury: pallet_treasury,
		OnDemand: on_demand,
		Rc2Migrator: pallet_rc2_migrator,
	}
}

impl<C> frame_system::offchain::CreateTransactionBase<C> for Test
where
	RuntimeCall: From<C>,
{
	type Extrinsic = UncheckedExtrinsic;
	type RuntimeCall = RuntimeCall;
}

impl<C> frame_system::offchain::CreateBare<C> for Test
where
	RuntimeCall: From<C>,
{
	fn create_bare(call: Self::RuntimeCall) -> Self::Extrinsic {
		UncheckedExtrinsic::new_bare(call)
	}
}

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
	type BaseCallFilter = Rc2Migrator;
	type Block = Block;
	type AccountId = AccountId;
	type Lookup = IdentityLookup<AccountId>;
	type AccountData = pallet_balances::AccountData<u128>;
}

/// The Relay Chain's existential deposit.
pub const ED: u128 = 10;

#[derive_impl(pallet_balances::config_preludes::TestDefaultConfig)]
impl pallet_balances::Config for Test {
	type Balance = u128;
	type AccountStore = System;
	type ExistentialDeposit = ConstU128<ED>;
}

// `paras_registrar` is what the tests need; it requires `paras`, which requires the rest.
impl shared::Config for Test {
	type DisabledValidators = ();
}

impl parachains_origin::Config for Test {}

impl configuration::Config for Test {
	type WeightInfo = configuration::TestWeightInfo;
}

parameter_types! {
	pub const ParasUnsignedPriority: TransactionPriority = TransactionPriority::MAX;
}

impl paras::Config for Test {
	type RuntimeEvent = RuntimeEvent;
	type WeightInfo = paras::TestWeightInfo;
	type UnsignedPriority = ParasUnsignedPriority;
	type QueueFootprinter = ();
	type NextSessionRotation = ();
	type OnNewHead = ();
	type AssignCoretime = ();
	type Fungible = Balances;
	type CooldownRemovalMultiplier = ConstU128<1>;
	type AuthorizeCurrentCodeOrigin = EnsureRoot<AccountId>;
}

impl dmp::Config for Test {
	type WeightInfo = ();
}

parameter_types! {
	pub const DefaultChannelSizeAndCapacityWithSystem: (u32, u32) = (4096, 4);
}

impl parachains_hrmp::Config for Test {
	type RuntimeOrigin = RuntimeOrigin;
	type RuntimeEvent = RuntimeEvent;
	type DepositProvider = Hrmp;
	type ChannelManager = EnsureRoot<AccountId>;
	type Currency = Balances;
	type DefaultChannelSizeAndCapacityWithSystem = DefaultChannelSizeAndCapacityWithSystem;
	type VersionWrapper = ();
	type WeightInfo = parachains_hrmp::TestWeightInfo;
}

/// Relay-side proxy permissions, one of each kind: two with a meaning on the Coretime chain and
/// one without. The full set and its mapping are the runtime's, tested in its `ahm_v2` module.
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
	TypeInfo,
	Default,
)]
pub enum ProxyType {
	#[default]
	Any,
	NonTransfer,
	Staking,
}

impl TryFrom<ProxyType> for PortableProxyType {
	type Error = ();

	fn try_from(t: ProxyType) -> Result<Self, ()> {
		match t {
			ProxyType::Any => Ok(PortableProxyType::Any),
			ProxyType::NonTransfer => Ok(PortableProxyType::NonTransfer),
			ProxyType::Staking => Err(()),
		}
	}
}

impl InstanceFilter<RuntimeCall> for ProxyType {
	fn filter(&self, _c: &RuntimeCall) -> bool {
		matches!(self, ProxyType::Any)
	}
	fn is_superset(&self, o: &Self) -> bool {
		self == o || matches!(self, ProxyType::Any)
	}
}

/// What one proxy definition costs: `PROXY_DEPOSIT_BASE + PROXY_DEPOSIT_FACTOR` for the first.
pub const PROXY_DEPOSIT_BASE: u128 = 40;
pub const PROXY_DEPOSIT_FACTOR: u128 = 4;

impl pallet_proxy::Config for Test {
	type RuntimeEvent = RuntimeEvent;
	type RuntimeCall = RuntimeCall;
	type Currency = Balances;
	type ProxyType = ProxyType;
	type ProxyDepositBase = ConstU128<PROXY_DEPOSIT_BASE>;
	type ProxyDepositFactor = ConstU128<PROXY_DEPOSIT_FACTOR>;
	type MaxProxies = ConstU32<4>;
	type WeightInfo = ();
	type MaxPending = ConstU32<4>;
	type CallHasher = BlakeTwo256;
	type AnnouncementDepositBase = ConstU128<ANNOUNCEMENT_DEPOSIT_BASE>;
	type AnnouncementDepositFactor = ConstU128<ANNOUNCEMENT_DEPOSIT_FACTOR>;
	type BlockNumberProvider = System;
}

/// What an announcement costs: `ANNOUNCEMENT_DEPOSIT_BASE + ANNOUNCEMENT_DEPOSIT_FACTOR` for the
/// first.
pub const ANNOUNCEMENT_DEPOSIT_BASE: u128 = 25;
pub const ANNOUNCEMENT_DEPOSIT_FACTOR: u128 = 6;

/// What a multisig operation costs: `MULTISIG_DEPOSIT_BASE + threshold * MULTISIG_DEPOSIT_FACTOR`.
pub const MULTISIG_DEPOSIT_BASE: u128 = 30;
pub const MULTISIG_DEPOSIT_FACTOR: u128 = 5;

impl pallet_multisig::Config for Test {
	type RuntimeEvent = RuntimeEvent;
	type RuntimeCall = RuntimeCall;
	type Currency = Balances;
	type DepositBase = ConstU128<MULTISIG_DEPOSIT_BASE>;
	type DepositFactor = ConstU128<MULTISIG_DEPOSIT_FACTOR>;
	type MaxSignatories = ConstU32<5>;
	type WeightInfo = ();
	type BlockNumberProvider = System;
}

parameter_types! {
	pub const PreimageHoldReason: RuntimeHoldReason =
		RuntimeHoldReason::Preimage(pallet_preimage::HoldReason::Preimage);
}

/// A preimage deposit is `1 + len` here.
impl pallet_preimage::Config for Test {
	type RuntimeEvent = RuntimeEvent;
	type WeightInfo = ();
	type Currency = Balances;
	type ManagerOrigin = EnsureRoot<AccountId>;
	type Consideration = HoldConsideration<
		AccountId,
		Balances,
		PreimageHoldReason,
		LinearStoragePrice<ConstU128<1>, ConstU128<1>, u128>,
	>;
}

parameter_types! {
	pub const TreasuryPalletId: PalletId = PalletId(*b"py/trsry");
	pub TreasuryAccount: AccountId = Treasury::account_id();
	/// What a spend period burns, so a spend shows in the pot and the issuance.
	pub const TreasuryBurn: Permill = Permill::from_percent(10);
}

/// A treasury with nothing to spend on, but which burns a share of its pot every spend period.
impl pallet_treasury::Config for Test {
	type PalletId = TreasuryPalletId;
	type Currency = Balances;
	type RejectOrigin = EnsureRoot<AccountId>;
	type RuntimeEvent = RuntimeEvent;
	type SpendPeriod = ConstU64<1_000>;
	type Burn = TreasuryBurn;
	type BurnDestination = ();
	type WeightInfo = ();
	type SpendFunds = ();
	type MaxApprovals = ConstU32<1>;
	type SpendOrigin = NeverEnsureOrigin<u128>;
	type AssetKind = ();
	type Beneficiary = AccountId;
	type BeneficiaryLookup = IdentityLookup<AccountId>;
	type Paymaster = PayFromAccount<Balances, TreasuryAccount>;
	type BalanceConverter = UnityAssetBalanceConversion;
	type PayoutPeriod = ConstU64<10>;
	type BlockNumberProvider = System;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = ();
}

parameter_types! {
	pub const OnDemandTrafficDefaultValue: FixedU128 = FixedU128::from_u32(1);
	pub const MaxHistoricalRevenue: u32 = 10;
	pub const OnDemandPalletId: PalletId = PalletId(*b"py/ondmd");
}

/// The on-demand pallet, for the revenue the Coretime chain still has to claim.
impl on_demand::Config for Test {
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type TrafficDefaultValue = OnDemandTrafficDefaultValue;
	type WeightInfo = on_demand::TestWeightInfo;
	type MaxHistoricalRevenue = MaxHistoricalRevenue;
	type PalletId = OnDemandPalletId;
}

/// What the active configuration makes a recipient reserve when it accepts a channel request.
pub const HRMP_RECIPIENT_DEPOSIT: u128 = 20;
/// The downward message size limit, as Polkadot's host configuration sets it.
pub const DMP_MESSAGE_SIZE: u32 = 51_200;

/// The registrar deposit, reserved on a para's manager.
pub const PARA_DEPOSIT: u128 = 300;

impl paras_registrar::Config for Test {
	type RuntimeOrigin = RuntimeOrigin;
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type OnSwap = ();
	type ParaDeposit = ConstU128<PARA_DEPOSIT>;
	type DataDepositPerByte = ConstU128<1>;
	type WeightInfo = paras_registrar::TestWeightInfo;
}

/// The account the mock treats as the Coretime chain's dispatch origin.
pub const CORETIME: AccountId = AccountId32::new([5; 32]);

/// Somebody
pub const ALICE: AccountId = AccountId32::new([1; 32]);

/// Somebody else
pub const BOB: AccountId = AccountId32::new([3; 32]);
pub const CHARLIE: AccountId = AccountId32::new([4; 32]);
pub const DAVE: AccountId = AccountId32::new([6; 32]);
pub const EVE: AccountId = AccountId32::new([7; 32]);
pub const FRANK: AccountId = AccountId32::new([8; 32]);
pub const GRACE: AccountId = AccountId32::new([9; 32]);
pub const HEIDI: AccountId = AccountId32::new([10; 32]);
pub const IVAN: AccountId = AccountId32::new([11; 32]);
pub const JUDY: AccountId = AccountId32::new([12; 32]);
pub const LEO: AccountId = AccountId32::new([13; 32]);
pub const MALLORY: AccountId = AccountId32::new([14; 32]);
pub const NIAJ: AccountId = AccountId32::new([15; 32]);

/// The account behind the admin origin.
pub const ADMIN: AccountId = AccountId32::new([2; 32]);
/// The account on Asset Hub that receives what has no owner there.
pub const SWEEP_BENEFICIARY: AccountId = AccountId32::new([16; 32]);

pub const CT_PARA_ID: u32 = 1005;
pub const AH_PARA_ID: u32 = 1000;
/// Asset Hub's existential deposit, lower than the relay's as on the live networks.
pub const AH_ED: u128 = 5;
/// Free balance that follows a deposit to the Coretime chain.
pub const CT_FREE_BUFFER: u128 = 100;
pub const WARM_UP: u64 = 4;
pub const COOL_OFF: u64 = 10;
/// The most TI Correction may burn, for tests that schedule the migration.
pub const MAX_TI_CORRECTION: u128 = 1_000;
/// Relay-chain block time
pub const BLOCK_TIME_MS: u64 = 6_000;

parameter_types! {
	pub const CtParaId: u32 = CT_PARA_ID;
	pub const AhParaId: u32 = AH_PARA_ID;
	pub const AhExistentialDeposit: u128 = AH_ED;
	pub const CtFreeBuffer: u128 = CT_FREE_BUFFER;

	/// Every message the pallet successfully sent, in order.
	pub static SentXcm: Vec<(Location, Xcm<()>)> = vec![];
	/// Makes the router reject everything, to exercise the retry-next-block path.
	pub static SendFails: bool = false;

	/// The mock wall clock, in milliseconds. Advanced by [`run_blocks`].
	pub static MockNow: u64 = BLOCK_TIME_MS;
}

/// Stands in for `pallet_timestamp`.
pub struct MockTime;

impl Time for MockTime {
	type Moment = u64;

	fn now() -> Self::Moment {
		MockNow::get()
	}
}

/// Records what the pallet sends instead of delivering it.
pub struct RecordingRouter;

impl SendXcm for RecordingRouter {
	type Ticket = (Location, Xcm<()>);

	fn validate(
		dest: &mut Option<Location>,
		msg: &mut Option<Xcm<()>>,
	) -> SendResult<Self::Ticket> {
		if SendFails::get() {
			return Err(SendError::Transport("send forced to fail"));
		}
		let ticket =
			(dest.take().expect("destination is set"), msg.take().expect("message is set"));
		Ok((ticket, Assets::new()))
	}

	fn deliver(ticket: Self::Ticket) -> Result<XcmHash, SendError> {
		let mut sent = SentXcm::get();
		sent.push(ticket);
		SentXcm::set(sent);
		Ok([0; 32])
	}
}

ord_parameter_types! {
	pub const CoretimeAccount: AccountId = CORETIME;
	pub const AdminAccount: AccountId = ADMIN;
}

parameter_types! {
	pub MockPots: Vec<AccountId> = vec![
		pallet_account(),
		other_pot(),
		TreasuryAccount::get(),
		OnDemand::account_id(),
		trap_account(),
	];
	pub const SweepBeneficiary: AccountId = SWEEP_BENEFICIARY;
	pub static MaxManagerReapRetries: u32 = 1;
	/// The legacy asset traps the runtime lists. None unless a test lists some.
	pub static LegacyAssetTraps: Vec<AssetTrap> = vec![];
	pub TrapAccount: AccountId = trap_account();
	/// How many units of work a block of a data stage may do, each weighing one in
	/// [`UnitWeights`]. No limit unless a test sets one.
	pub static WorkPerBlock: u64 = u64::MAX;
	/// How many units of work a block may have used once a data stage has done its own. No
	/// limit unless a test sets one.
	pub static MaxBlockWork: u64 = u64::MAX;
	/// How many units of work a message of items weighs. Nothing unless a test sets it.
	pub static MessageWeight: u64 = 0;
	pub MaxWeightPerBlock: Weight = Weight::from_parts(WorkPerBlock::get(), u64::MAX);
	pub MaxBlockWeightUsed: Weight = Weight::from_parts(MaxBlockWork::get(), u64::MAX);
}

/// Weights that count the units of work of the data stages: each weighs one, a message of items
/// [`MessageWeight`], and everything else nothing. So [`WorkPerBlock`] is the number of units a
/// block does.
pub struct UnitWeights;

impl UnitWeights {
	fn unit() -> Weight {
		Weight::from_parts(1, 0)
	}
}

impl crate::WeightInfo for UnitWeights {
	fn schedule_migration() -> Weight {
		Weight::zero()
	}
	fn force_set_stage() -> Weight {
		Weight::zero()
	}
	fn ct_ready() -> Weight {
		Weight::zero()
	}
	fn cancel_migration() -> Weight {
		Weight::zero()
	}
	fn set_manager() -> Weight {
		Weight::zero()
	}
	fn pause_migration() -> Weight {
		Weight::zero()
	}
	fn resume_migration() -> Weight {
		Weight::zero()
	}
	fn set_limits() -> Weight {
		Weight::zero()
	}
	fn set_max_ti_correction() -> Weight {
		Weight::zero()
	}
	fn deny_signed_once_migration_starts() -> Weight {
		Weight::zero()
	}
	fn on_initialize_idle() -> Weight {
		Weight::zero()
	}
	fn on_initialize_transition() -> Weight {
		Weight::zero()
	}
	fn on_initialize_signal_ct() -> Weight {
		Weight::zero()
	}
	fn on_initialize_accounts_init(_r: u32, _p: u32) -> Weight {
		Weight::zero()
	}
	fn on_initialize_accounts_done(_n: u32) -> Weight {
		Weight::zero()
	}
	fn on_initialize_data_stage() -> Weight {
		Weight::zero()
	}
	fn on_initialize_sweep() -> Weight {
		Weight::zero()
	}
	fn on_initialize_ti_correction() -> Weight {
		Weight::zero()
	}
	fn on_initialize_reap_manager() -> Weight {
		Weight::zero()
	}
	fn withdraw_account() -> Weight {
		Self::unit()
	}
	fn migrate_proxy() -> Weight {
		Self::unit()
	}
	fn remove_announcement() -> Weight {
		Self::unit()
	}
	fn legacy_asset_traps() -> Weight {
		Weight::zero()
	}
	fn move_legacy_trap() -> Weight {
		Self::unit()
	}
	fn move_held_trap() -> Weight {
		Self::unit()
	}
	fn sweep_dust_account() -> Weight {
		Self::unit()
	}
	fn clear_drained_delegator() -> Weight {
		Self::unit()
	}
	fn send_xcm() -> Weight {
		Weight::from_parts(MessageWeight::get(), 0)
	}
}

impl pallet_rc2_migrator::Config for Test {
	type RuntimeEvent = RuntimeEvent;
	type SendXcm = RecordingRouter;
	type CtParaId = CtParaId;
	type AhParaId = AhParaId;
	type AhExistentialDeposit = AhExistentialDeposit;
	type CtFreeBuffer = CtFreeBuffer;
	type TimeProvider = MockTime;
	type CtOrigin = EnsureSignedBy<CoretimeAccount, AccountId>;
	type AdminOrigin = EnsureSignedBy<AdminAccount, AccountId>;
	type PreMigrationCalls = TaggedRemark<PRE_MIGRATION>;
	type IntraMigrationCalls = TaggedRemark<INTRA_MIGRATION>;
	type PostMigrationCalls = TaggedRemark<POST_MIGRATION>;
	type SweptAccounts = MockPots;
	type MaxManagerReapRetries = MaxManagerReapRetries;
	type SweepBeneficiary = SweepBeneficiary;
	type LegacyAssetTraps = LegacyAssetTraps;
	type AssetTrapAccount = TrapAccount;
	type MaxWeightPerBlock = MaxWeightPerBlock;
	type MaxBlockWeightUsed = MaxBlockWeightUsed;
	type WeightInfo = UnitWeights;
}

/// Tags for [`TaggedRemark`], one per call set.
pub const PRE_MIGRATION: u8 = 0;
pub const INTRA_MIGRATION: u8 = 1;
pub const POST_MIGRATION: u8 = 2;

/// Allows only a remark of the single byte `TAG`, so a test can tell which call set was consulted.
pub struct TaggedRemark<const TAG: u8>;

impl<const TAG: u8> Contains<RuntimeCall> for TaggedRemark<TAG> {
	fn contains(call: &RuntimeCall) -> bool {
		*call == tagged_remark(TAG)
	}
}

/// The remark that only the call set tagged `tag` allows.
pub fn tagged_remark(tag: u8) -> RuntimeCall {
	RuntimeCall::System(frame_system::Call::remark { remark: vec![tag] })
}

pub fn new_test_ext() -> sp_io::TestExternalities {
	SentXcm::set(vec![]);
	SendFails::set(false);
	MaxManagerReapRetries::reset();
	LegacyAssetTraps::set(vec![]);
	WorkPerBlock::reset();
	MaxBlockWork::reset();
	MessageWeight::reset();
	MockNow::set(BLOCK_TIME_MS);

	let storage = frame_system::GenesisConfig::<Test>::default().build_storage().unwrap();
	let mut ext = sp_io::TestExternalities::new(storage);
	ext.execute_with(|| {
		// Block 0 does not record events.
		System::set_block_number(1);
		configuration::ActiveConfig::<Test>::mutate(|c| {
			c.hrmp_recipient_deposit = HRMP_RECIPIENT_DEPOSIT;
			c.max_downward_message_size = DMP_MESSAGE_SIZE;
		});
	});
	ext
}

/// Run the next `n` blocks, advancing the clock like a real chain does.
///
/// The clock moves *after* the block's hooks, mirroring the timestamp inherent, which is an
/// extrinsic and so runs after `on_initialize`.
pub fn run_blocks(n: u64) {
	for _ in 0..n {
		run_block();
	}
}

/// Run the next block, see [`run_blocks`]. Returns what the stage machine says it weighs.
pub fn run_block() -> Weight {
	let now = System::block_number() + 1;
	System::set_block_number(now);
	let weight = <Rc2Migrator as OnInitialize<u64>>::on_initialize(now);
	MockNow::set(now.saturating_mul(BLOCK_TIME_MS));
	weight
}

/// A budget for `units` units of work, for a test that runs a stage's block by hand.
pub fn work(units: u64) -> crate::WorkBudget {
	crate::WorkBudget::new(Weight::from_parts(units, u64::MAX))
}

/// The mock clock's current value.
pub fn now_ms() -> u64 {
	MockTime::now()
}

pub type Stage = crate::MigrationStageOf<Test>;

pub fn assert_stage(expected: Stage) {
	assert_eq!(crate::RcMigrationStage::<Test>::get(), expected);
}

pub fn ah_dest() -> Location {
	Location::new(0, [Parachain(AH_PARA_ID)])
}

pub fn ct_dest() -> Location {
	Location::new(0, [Parachain(CT_PARA_ID)])
}

pub fn total_issuance() -> u128 {
	pallet_balances::TotalIssuance::<Test>::get()
}

/// The messages sent so far, destination and all.
pub fn sent() -> Vec<(Location, Xcm<()>)> {
	SentXcm::get()
}

/// Decode the `Transact` payload of the `n`th sent message as a Coretime runtime call.
pub fn sent_call(n: usize) -> crate::CtRuntimeCall {
	let (_, Xcm(instructions)) = sent().get(n).expect("message was sent").clone();
	for instruction in instructions {
		if let Instruction::Transact { call, .. } = instruction {
			return crate::CtRuntimeCall::decode(&mut call.encoded())
				.expect("payload decodes as a Coretime call");
		}
	}
	panic!("message {n} carried no Transact");
}

/// The expected teleport message to Asset Hub, with one deposit per `(account, amount)`.
pub fn teleport(deposits: &[(AccountId, u128)]) -> (Location, Xcm<()>) {
	let total: u128 = deposits.iter().map(|(_, amount)| amount).sum();
	let mut message = vec![
		UnpaidExecution { weight_limit: WeightLimit::Unlimited, check_origin: None },
		ReceiveTeleportedAsset((Location::parent(), total).into()),
	];
	message.extend(deposits.iter().map(|(who, amount)| DepositAsset {
		assets: AssetFilter::Definite((Location::parent(), *amount).into()),
		beneficiary: Location::new(
			0,
			[Junction::AccountId32 { network: None, id: who.clone().into() }],
		),
	}));
	(ah_dest(), Xcm(message))
}

/// Trap `trap` `times` more times as a legacy trap, under the key `pallet-xcm` gave one: the hash
/// of the claimer, in the current XCM version, and the assets, in the version they were trapped
/// in. Returns the key.
pub fn make_trap(trap: &AssetTrap, times: u32) -> H256 {
	let assets = VersionedAssets::from(Assets::from((Here, trap.amount)))
		.into_version(trap.version)
		.expect("the version is written");
	let hash = BlakeTwo256::hash_of(&(&trap.claimer, assets));
	AssetTraps::mutate(hash, |n| *n += times);
	hash
}

/// Add `trap` to the legacy traps the runtime lists.
pub fn list_trap(trap: &AssetTrap) {
	let mut listed = LegacyAssetTraps::get();
	listed.push(trap.clone());
	LegacyAssetTraps::set(listed);
}

/// The account `pallet-xcm` holds trapped assets in, `modl` + its pallet id.
pub fn trap_account() -> AccountId {
	PalletId(*b"py/xcmtp").into_account_truncating()
}

/// Set the trap account up the way `pallet-xcm` does: with the existential deposit.
pub fn set_up_trap_account() {
	fund(&trap_account(), ED);
}

/// The key `pallet-xcm` records a held trap of the native token under for `claimer`.
pub fn held_trap_key(claimer: impl Into<Location>) -> (VersionedLocation, VersionedAssetId) {
	(VersionedLocation::from(claimer.into()), VersionedAssetId::from(AssetId(Location::here())))
}

/// Trap `amount` more of the native token for `claimer` the way `pallet-xcm` does since it holds
/// trapped assets: put it in the trap account, and add it to the claimer's record.
pub fn make_held_trap(claimer: impl Into<Location>, amount: u128) {
	<Balances as Mutate<AccountId>>::mint_into(&trap_account(), amount)
		.expect("the trap account is set up");
	let (claimer, asset) = held_trap_key(claimer);
	HeldAssetTraps::mutate(claimer, asset, |held| *held += amount);
}

/// What `pallet-xcm` has on record as trapped for `claimer`, of the native token.
pub fn held_trap(claimer: impl Into<Location>) -> u128 {
	let (claimer, asset) = held_trap_key(claimer);
	HeldAssetTraps::get(claimer, asset)
}

/// The legacy trap a failed message from `claimer` left behind when it held `amount` of the
/// native token, in the current XCM version.
pub fn native_trap(claimer: impl Into<Location>, amount: u128) -> AssetTrap {
	AssetTrap { claimer: claimer.into(), version: XCM_VERSION, amount }
}

/// Give `who` exactly `amount` of free balance.
pub fn fund(who: &AccountId, amount: u128) {
	<Balances as Mutate<AccountId>>::set_balance(who, amount);
}

/// Reference `who` from another pallet, as session keys do for a validator.
pub fn add_consumer(who: &AccountId) {
	frame_system::Pallet::<Test>::inc_consumers(who).unwrap();
}

/// A para's sovereign account on the Relay Chain, `para` + id.
pub fn child_sov(para: u32) -> AccountId {
	ParaId::from(para).into_account_truncating()
}

/// A pallet (module) account, `modl` + pallet id.
pub fn pallet_account() -> AccountId {
	PalletId(*b"mock/pot").into_account_truncating()
}

/// A second pot, so Sweep has more than one to add up.
pub fn other_pot() -> AccountId {
	PalletId(*b"mock/pt2").into_account_truncating()
}

/// Replicates an account below the existential deposit: the balances pallet refuses to create
/// one, but they exist on chain, kept alive by another pallet's provider reference.
pub fn force_below_ed(who: &AccountId, free: u128) {
	assert!(free < ED);
	frame_system::Pallet::<Test>::inc_providers(who);
	frame_system::Account::<Test>::mutate(who, |a| a.data.free = free);
	pallet_balances::TotalIssuance::<Test>::mutate(|ti| *ti += free);
}

/// Register a para through the actual registrar path, which records `PARA_DEPOSIT` against the
/// manager and reserves it.
pub fn register_para(id: u32, manager: &AccountId) {
	paras_registrar::NextFreeParaId::<Test>::put(ParaId::from(id));
	Registrar::reserve(RuntimeOrigin::signed(manager.clone())).expect("manager can reserve");
}

/// Reserve a deposit on a para's sovereign, funded first so that its existential deposit stays
/// free.
fn reserve_on_sov(para: u32, deposit: u128) {
	let sov = child_sov(para);
	fund(&sov, free(&sov) + deposit + ED);
	reserve(&sov, deposit);
}

fn channel_id(sender: u32, recipient: u32) -> HrmpChannelId {
	HrmpChannelId { sender: sender.into(), recipient: recipient.into() }
}

/// An open HRMP channel with its deposits reserved on the sovereigns, the state the channel-open
/// handshake leaves behind. The handshake itself needs live paras and sessions.
pub fn open_channel(sender: u32, recipient: u32, sender_deposit: u128, recipient_deposit: u128) {
	reserve_on_sov(sender, sender_deposit);
	reserve_on_sov(recipient, recipient_deposit);
	parachains_hrmp::HrmpChannels::<Test>::insert(
		channel_id(sender, recipient),
		parachains_hrmp::HrmpChannel {
			max_capacity: 8,
			max_total_size: 4096,
			max_message_size: 1024,
			msg_count: 0,
			total_size: 0,
			mqc_head: None,
			sender_deposit,
			recipient_deposit,
		},
	);
}

/// A pending request to close a channel, as `hrmp_close_channel` leaves it until the next
/// session.
pub fn request_close(sender: u32, recipient: u32) {
	let id = channel_id(sender, recipient);
	parachains_hrmp::HrmpCloseChannelRequests::<Test>::insert(&id, ());
	parachains_hrmp::HrmpCloseChannelRequestsList::<Test>::mutate(|list| list.push(id));
}

/// A pending open-channel request with the sender's deposit reserved, as `hrmp_init_open_channel`
/// leaves it.
pub fn open_request(sender: u32, recipient: u32, deposit: u128) {
	reserve_on_sov(sender, deposit);
	let id = channel_id(sender, recipient);
	parachains_hrmp::HrmpOpenChannelRequests::<Test>::insert(
		&id,
		parachains_hrmp::HrmpOpenChannelRequest {
			confirmed: false,
			_age: 0,
			sender_deposit: deposit,
			max_message_size: 1024,
			max_capacity: 8,
			max_total_size: 4096,
		},
	);
	parachains_hrmp::HrmpOpenChannelRequestsList::<Test>::mutate(|list| list.push(id));
	parachains_hrmp::HrmpOpenChannelRequestCount::<Test>::mutate(ParaId::from(sender), |c| *c += 1);
}

/// Accept a pending request as `hrmp_accept_open_channel` does: the recipient's deposit is
/// reserved at the active configuration's value and recorded nowhere until the next session.
pub fn accept_request(sender: u32, recipient: u32) {
	reserve_on_sov(recipient, HRMP_RECIPIENT_DEPOSIT);
	parachains_hrmp::HrmpOpenChannelRequests::<Test>::mutate(
		channel_id(sender, recipient),
		|request| {
			request.as_mut().expect("request is pending").confirmed = true;
		},
	);
}

/// Grant a proxy through the real pallet, which reserves the deposit on the delegator, and bump
/// the nonce as a signed call would.
pub fn add_proxy(delegator: &AccountId, delegate: &AccountId, proxy_type: ProxyType) {
	add_proxy_proxied(delegator, delegate, proxy_type);
	// a signed call bumps the nonce, which tells a delegator from a pure proxy
	System::inc_account_nonce(delegator);
}

/// Create a pure proxy through the real pallet: the deposit is reserved on the creator and the
/// definition recorded under the pure. Returns the pure's account.
pub fn create_pure(creator: &AccountId) -> AccountId {
	Proxy::create_pure(RuntimeOrigin::signed(creator.clone()), ProxyType::Any, 0, 0)
		.expect("can create a pure proxy");
	Proxy::pure_account(creator, &ProxyType::Any, 0, None)
}

/// Add a definition to `real`'s set as a call proxied by its delegate does: the deposit it adds
/// is reserved on `real`, whose nonce stays as it is.
pub fn add_proxy_proxied(real: &AccountId, delegate: &AccountId, proxy_type: ProxyType) {
	Proxy::add_proxy(RuntimeOrigin::signed(real.clone()), delegate.clone(), proxy_type, 0)
		.expect("can add proxy");
}

/// Announce a proxied call through the real pallet, which reserves the deposit on the announcer.
/// `announcer` must already be a proxy of `real`.
pub fn announce(announcer: &AccountId, real: &AccountId) {
	Proxy::announce(RuntimeOrigin::signed(announcer.clone()), real.clone(), Default::default())
		.expect("can announce");
}

/// Start a 2-of-2 multisig operation through the real pallet, which reserves the deposit on the
/// depositor.
pub fn start_multisig(depositor: &AccountId, other: &AccountId) {
	Multisig::approve_as_multi(
		RuntimeOrigin::signed(depositor.clone()),
		2,
		vec![other.clone()],
		None,
		[1; 32],
		Weight::zero(),
	)
	.expect("can start a multisig operation");
}

/// Note a preimage through the real pallet, which takes the deposit as a named hold. Returns the
/// hash.
pub fn note_preimage(who: &AccountId, bytes: Vec<u8>) -> <Test as frame_system::Config>::Hash {
	Preimage::note_preimage(RuntimeOrigin::signed(who.clone()), bytes.clone())
		.expect("can note a preimage");
	<Test as frame_system::Config>::Hashing::hash(&bytes)
}

/// A named hold no pallet accounts for any more, as a pallet that left the Relay Chain in AHM v1
/// left behind.
pub fn stray_hold(who: &AccountId, amount: u128) {
	<Balances as MutateHold<AccountId>>::hold(&PreimageHoldReason::get(), who, amount)
		.expect("can hold");
}

/// What `who` has on hold under the preimage reason.
pub fn held(who: &AccountId) -> u128 {
	<Balances as InspectHold<AccountId>>::balance_on_hold(&PreimageHoldReason::get(), who)
}

pub fn free(who: &AccountId) -> u128 {
	pallet_balances::Pallet::<Test>::free_balance(who)
}

/// Lock part of `who`'s balance, as staking and vesting did before they left the Relay Chain.
pub fn lock(who: &AccountId, amount: u128) {
	<Balances as LockableCurrency<AccountId>>::set_lock(
		*b"testlock",
		who,
		amount,
		WithdrawReasons::all(),
	);
}

/// Reserve part of `who`'s balance the way the registrar, HRMP, proxy and multisig pallets take
/// their deposits on the Relay Chain: an unnamed reserve.
pub fn reserve(who: &AccountId, amount: u128) {
	<Balances as ReservableCurrency<AccountId>>::reserve(who, amount).unwrap();
}

/// Record on-demand revenue for the Coretime chain to claim, newest block first, as the on-demand
/// pallet keeps it. Its storage is private to that pallet, so it is written raw.
pub fn record_on_demand_revenue(per_block: Vec<u128>) {
	let key = frame_support::storage::storage_prefix(b"OnDemand", b"Revenue");
	frame_support::storage::unhashed::put(&key, &per_block);
}
