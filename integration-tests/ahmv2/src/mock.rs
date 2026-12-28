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

//! Test harness: snapshot loading, manual block production and manual DMP/UMP message shuttling
//! between the Relay Chain, the Coretime chain and Asset Hub.

use codec::{Decode, Encode};
use cumulus_primitives_core::{
	AggregateMessageOrigin as ParachainMessageOrigin, InboundDownwardMessage, ParaId,
	UpwardMessage, UpwardMessageSender,
};
use frame_support::{
	assert_ok,
	dispatch::{DispatchClass, GetDispatchInfo},
	hypothetically,
	traits::{EnqueueMessage, Get, OnFinalize, OnInitialize, ProcessMessage, QueueFootprintQuery},
	weights::Weight,
};
use frame_system::pallet_prelude::BlockNumberFor;
use network::{
	constants::system_parachain,
	relay::{Block as RelayBlock, Runtime as RelayRuntime},
};
use pallet_ct_migrator::MigrationStage as CtStage;
use pallet_rc2_migrator::MigrationStage as RcStage;
use remote_externalities::{Builder, Mode, OfflineConfig};
pub use runtime_parachains::inclusion::{
	AggregateMessageOrigin as UmpOrigin, UmpQueueId as UmpQueue,
};
use runtime_parachains::{
	configuration::ActiveConfig,
	dmp::{self, inbound_downward_queue::InboundDownwardQueue},
};
use sp_core::H256;
use sp_io::TestExternalities;
use sp_runtime::{traits::One, BoundedVec};
use tokio::sync::OnceCell;
use xcm::{
	latest::prelude::{Instruction, Xcm},
	VersionedXcm,
};

/// The runtimes under test, chosen by the network feature.
///
/// Everything else in this crate goes through these aliases, so the suite is written once and runs
/// against either network. Nothing outside this module may name a network directly. Enabling both
/// networks resolves to Kusama rather than failing.
#[cfg(all(feature = "polkadot", not(feature = "kusama")))]
pub mod network {
	pub use asset_hub_polkadot_runtime as ah;
	pub use coretime_polkadot_runtime as ct;
	pub use polkadot_runtime as relay;
	pub use polkadot_runtime_constants as constants;

	pub const RELAY_NAME: &str = "Polkadot Relay";
	pub const CT_NAME: &str = "Polkadot Coretime";
	pub const AH_NAME: &str = "Polkadot Asset Hub";
}

#[cfg(feature = "kusama")]
pub mod network {
	pub use asset_hub_kusama_runtime as ah;
	pub use coretime_kusama_runtime as ct;
	pub use kusama_runtime as relay;
	pub use kusama_runtime_constants as constants;

	pub const RELAY_NAME: &str = "Kusama Relay";
	pub const CT_NAME: &str = "Kusama Coretime";
	pub const AH_NAME: &str = "Kusama Asset Hub";
}

pub type RuntimeCallFor<P> = <<P as Para>::Runtime as frame_system::Config>::RuntimeCall;
type MqPallet<P> = pallet_message_queue::Pallet<<P as Para>::Runtime>;

/// A parachain that takes part in the migration.
///
/// Block production and message shuttling are generic over this, so each chain is one impl.
pub trait Para {
	type Runtime: frame_system::Config<
			RuntimeEvent: TryInto<pallet_message_queue::Event<Self::Runtime>>
			                  + TryInto<frame_system::Event<Self::Runtime>>,
			RuntimeCall: GetDispatchInfo,
		> + pallet_message_queue::Config<
			MessageProcessor: ProcessMessage<Origin = ParachainMessageOrigin>,
		> + cumulus_pallet_parachain_system::Config;
	const PARA_ID: u32;
	const CHAIN: Chain;
}

pub struct CoretimePara;
impl Para for CoretimePara {
	type Runtime = network::ct::Runtime;
	const PARA_ID: u32 = system_parachain::BROKER_ID;
	const CHAIN: Chain = Chain::Coretime;
}

pub struct AssetHubPara;
impl Para for AssetHubPara {
	type Runtime = network::ah::Runtime;
	const PARA_ID: u32 = system_parachain::ASSET_HUB_ID;
	const CHAIN: Chain = Chain::AssetHub;
}

// ---------------------------------------------------------------------------
// Snapshot loading
// ---------------------------------------------------------------------------

/// Raw key-value snapshot plus state root, as produced by `try-runtime create-snapshot`.
///
/// Cached in this form because `TestExternalities` is not `Clone`; each test re-hydrates its own
/// externalities from the cached raw snapshot.
pub type RawSnapshot = (Vec<(Vec<u8>, (Vec<u8>, i32))>, H256);

static RC_CACHE: OnceCell<RawSnapshot> = OnceCell::const_new();
static CT_CACHE: OnceCell<RawSnapshot> = OnceCell::const_new();
static AH_CACHE: OnceCell<RawSnapshot> = OnceCell::const_new();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chain {
	Relay,
	Coretime,
	AssetHub,
}

impl Chain {
	/// Name for assertion and error messages.
	pub const fn name(self) -> &'static str {
		match self {
			Chain::Relay => network::RELAY_NAME,
			Chain::Coretime => network::CT_NAME,
			Chain::AssetHub => network::AH_NAME,
		}
	}

	/// Log target, so `RUST_LOG=runtime=debug` shows both chains.
	pub const fn log_target(self) -> &'static str {
		match self {
			Chain::Relay => "runtime::relay",
			Chain::Coretime => "runtime::coretime",
			Chain::AssetHub => "runtime::asset-hub",
		}
	}

	pub const fn snap_env(self) -> &'static str {
		match self {
			Chain::Relay => "SNAP_RC",
			Chain::Coretime => "SNAP_CT",
			Chain::AssetHub => "SNAP_AH",
		}
	}

	fn cache(self) -> &'static OnceCell<RawSnapshot> {
		match self {
			Chain::Relay => &RC_CACHE,
			Chain::Coretime => &CT_CACHE,
			Chain::AssetHub => &AH_CACHE,
		}
	}

	fn missing_snapshot_help(self) -> String {
		format!(
			"\n\nSnapshot for the {} chain is missing or unreadable ({} is unset or wrong).\n\
			Run `just test` in integration-tests/ahmv2; it creates any missing snapshot first.\n",
			self.name(),
			self.snap_env(),
		)
	}
}

/// Load the externalities of one chain from its snapshot.
///
/// Runs on a worker thread so that `tokio::join!`-ed loads actually run in parallel. Panics
/// with instructions if the snapshot is not available.
pub async fn load(chain: Chain) -> TestExternalities {
	tokio::spawn(async move {
		sp_tracing::try_init_simple();
		let snapshot = chain
			.cache()
			.get_or_init(|| async move { load_snapshot_uncached(chain).await })
			.await;
		TestExternalities::from_raw_snapshot(
			snapshot.0.clone(),
			snapshot.1,
			sp_storage::StateVersion::V1,
		)
	})
	.await
	.unwrap_or_else(|e| panic!("failed to load the {} snapshot: {e}", chain.name()))
}

async fn load_snapshot_uncached(chain: Chain) -> RawSnapshot {
	let path = std::env::var(chain.snap_env())
		.unwrap_or_else(|_| panic!("{}", chain.missing_snapshot_help()));
	let abs = std::path::absolute(&path).expect("Could not get absolute path");
	assert!(abs.exists(), "No file at {}.{}", abs.display(), chain.missing_snapshot_help());

	log::info!(
		target: chain.log_target(),
		"Loading {} snapshot from {}",
		chain.name(),
		abs.display()
	);
	// The `Block` type is only used for header decoding in online mode; `RelayBlock` works for
	// every chain when loading offline snapshots.
	let ext = Builder::<RelayBlock>::default()
		.mode(Mode::Offline(OfflineConfig { state_snapshot: abs.display().to_string().into() }))
		.build()
		.await
		.unwrap_or_else(|e| {
			panic!("Corrupt snapshot at {}: {e:?}{}", abs.display(), chain.missing_snapshot_help())
		});

	ext.inner_ext.into_raw_snapshot()
}

// ---------------------------------------------------------------------------
// Block production
// ---------------------------------------------------------------------------

/// Execute the next Relay Chain block.
///
/// Only runs the hooks the tests rely on: `MessageQueue`, so inbound messages are processed, and
/// the migrator, which drives the migration. Their order mirrors `construct_runtime!`, where the
/// migrator sits below `MessageQueue` so that its `on_initialize` sees the block's inbound
/// messages, and what processing them weighed.
pub fn next_block_rc() {
	next_block_rc_with(InboundMessages::MustSucceed)
}

/// Execute the next Relay Chain block without asserting on its inbound messages.
pub fn next_block_rc_unchecked() {
	next_block_rc_with(InboundMessages::Unchecked)
}

fn next_block_rc_with(inbound: InboundMessages) {
	next_block::<RelayRuntime>(Chain::Relay, inbound, |now| {
		let weight = <network::relay::MessageQueue as OnInitialize<_>>::on_initialize(now);
		// `frame-executive` registers the weight of each hook as it returns, and the migrator
		// reads what the block used before it.
		frame_system::Pallet::<RelayRuntime>::register_extra_weight_unchecked(
			weight,
			DispatchClass::Mandatory,
		);
		let weight = weight
			.saturating_add(<network::relay::Rc2Migrator as OnInitialize<_>>::on_initialize(now));
		<network::relay::MessageQueue as OnFinalize<_>>::on_finalize(now);
		// The timestamp inherent is an extrinsic, so it lands after `on_initialize`: a block's
		// hooks see the previous block's clock.
		advance_timestamp_rc();
		weight
	});
}

/// Relay-chain block time, so the harness clock advances the way the real one does.
pub const RC_BLOCK_TIME_MS: u64 = 6_000;

/// Move the Relay Chain clock on by one block
fn advance_timestamp_rc() {
	let now = pallet_timestamp::Now::<RelayRuntime>::get();
	pallet_timestamp::Now::<RelayRuntime>::put(now + RC_BLOCK_TIME_MS);
}

/// The Relay Chain's current timestamp, in milliseconds
pub fn now_ms_rc() -> u64 {
	pallet_timestamp::Now::<RelayRuntime>::get()
}

/// Set the Relay Chain's block number
pub fn set_block_number_rc(now: BlockNumberFor<RelayRuntime>) {
	frame_system::Pallet::<RelayRuntime>::set_block_number(now);
}

/// Execute the next block on parachain `P`
pub fn next_block_para<P: Para>() {
	next_block::<P::Runtime>(P::CHAIN, InboundMessages::MustSucceed, |now| {
		let weight = <MqPallet<P> as OnInitialize<_>>::on_initialize(now);
		<MqPallet<P> as OnFinalize<_>>::on_finalize(now);
		weight
	});
}

/// What a produced block expects of the messages it processes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InboundMessages {
	/// Every message the block processes must be accepted and execute without error.
	MustSucceed,
	/// The caller asserts on the outcome itself, per message origin.
	Unchecked,
}

/// Shared block-execution skeleton: bump the block number, reset events, run the chain's hooks,
/// then assert that the messages processed met `inbound` and that the consumed weight stays below
/// 80% of the block limit.
fn next_block<T>(
	chain: Chain,
	inbound: InboundMessages,
	hooks: impl FnOnce(BlockNumberFor<T>) -> Weight,
) where
	T: frame_system::Config + pallet_message_queue::Config,
	<T as frame_system::Config>::RuntimeEvent: TryInto<pallet_message_queue::Event<T>>,
{
	let name = chain.name();
	let now = frame_system::Pallet::<T>::block_number() + One::one();
	log::debug!(target: chain.log_target(), "Executing block: {now:?}");
	frame_system::Pallet::<T>::set_block_number(now);
	frame_system::Pallet::<T>::reset_events();
	// A block starts with nothing used, and not with what the last block of the snapshot used.
	frame_system::BlockWeight::<T>::kill();
	let weight = hooks(now);

	// A message that does not decode is discarded as `ProcessingFailed`. One the barrier turned
	// away, or whose XCM errored mid-execution, is `Processed` with `success: false`. A `Transact`
	// whose call fails is neither on its own -- the migrators follow every `Transact` with
	// `ExpectTransactStatus` so that it becomes the latter.
	let rejected: Vec<_> = frame_system::Pallet::<T>::events()
		.into_iter()
		.filter_map(|record| match record.event.try_into() {
			Ok(event @ pallet_message_queue::Event::Processed { success: false, .. }) |
			Ok(event @ pallet_message_queue::Event::ProcessingFailed { .. }) => Some(event),
			_ => None,
		})
		.collect();

	match inbound {
		InboundMessages::Unchecked => (),
		InboundMessages::MustSucceed =>
			assert!(rejected.is_empty(), "{name}: message processing failure: {rejected:?}"),
	}

	let limit = <T as frame_system::Config>::BlockWeights::get().max_block;
	log::debug!(target: chain.log_target(), "Block {now:?} weighs {weight:?}");
	assert!(
		weight.all_lte(limit / 5 * 4),
		"{name}: weight exceeded 80% of limit: {weight:?}, limit: {limit:?}"
	);
}

// ---------------------------------------------------------------------------
// Message shuttling
// ---------------------------------------------------------------------------

/// Queue a DMP message on the Relay Chain destined for `para`.
///
/// This is the same code path that the RC-side XCM router uses, so anything queued here is
/// indistinguishable from a message sent by a pallet on the RC.
pub fn send_dmp(para: ParaId, xcm: Xcm<()>) {
	let config = ActiveConfig::<RelayRuntime>::get();
	dmp::Pallet::<RelayRuntime>::queue_downward_message(
		&config,
		para,
		VersionedXcm::from(xcm).encode(),
	)
	.expect("can queue DMP message");
}

/// Send an UMP message from parachain `P` to the Relay Chain.
pub fn send_ump<P: Para>(xcm: Xcm<()>) {
	<cumulus_pallet_parachain_system::Pallet<P::Runtime> as UpwardMessageSender>::send_upward_message(
		VersionedXcm::from(xcm).encode(),
	)
	.expect("can send UMP message");
}

/// Take all DMP messages that the Relay Chain has queued for `para`.
pub fn take_dmp(para: ParaId) -> Vec<InboundDownwardMessage> {
	let msgs = InboundDownwardQueue::<RelayRuntime>::peek_all_do_not_call_in_consensus(para);
	InboundDownwardQueue::<RelayRuntime>::drop_front_n(para, msgs.len() as u64);
	msgs
}

/// Take all UMP messages that parachain `P` has queued for the Relay Chain.
pub fn take_ump<P: Para>() -> Vec<UpwardMessage> {
	cumulus_pallet_parachain_system::PendingUpwardMessages::<P::Runtime>::take()
}

/// Enqueue DMP messages on the message queue of parachain `P`.
pub fn enqueue_dmp<P: Para>(msgs: Vec<InboundDownwardMessage>) {
	log::info!(target: P::CHAIN.log_target(), "Received {} DMP messages from RC", msgs.len());
	for msg in msgs {
		sanity_check_xcm::<RuntimeCallFor<P>>(&msg.msg);

		let bounded: BoundedVec<u8, _> = msg.msg.try_into().expect("DMP message too big");
		MqPallet::<P>::enqueue_message(bounded.as_bounded_slice(), ParachainMessageOrigin::Parent);
	}
}

/// Enqueue UMP messages from `para` on the Relay Chain message queue.
pub fn enqueue_ump(para: ParaId, msgs: Vec<UpwardMessage>) {
	log::info!(
		target: Chain::Relay.log_target(),
		"Received {} UMP messages from para {}",
		msgs.len(),
		u32::from(para)
	);
	for msg in msgs {
		sanity_check_xcm::<network::relay::RuntimeCall>(&msg);

		let bounded: BoundedVec<u8, _> = msg.try_into().expect("UMP message too big");
		network::relay::MessageQueue::enqueue_message(
			bounded.as_bounded_slice(),
			UmpOrigin::Ump(UmpQueue::Para(para)),
		);
	}
}

/// Decode a forwarded XCM and, for every `Transact` in it, check that the receiving runtime can
/// decode the inner call.
// Catches encode/decode drift between the chains.
fn sanity_check_xcm<Call: Decode + GetDispatchInfo>(msg: &[u8]) {
	let versioned = VersionedXcm::<Call>::decode(&mut &msg[..]).expect("Must decode forwarded XCM");
	let xcm: Xcm<Call> =
		versioned.try_into().expect("Must convert forwarded XCM to latest version");
	for instruction in xcm.0 {
		if let Instruction::Transact { call, .. } = instruction {
			let _call: Call = Decode::decode(&mut &call.encoded()[..])
				.expect("Receiving runtime must decode the Transact call");
		}
	}
}

// ---------------------------------------------------------------------------
// The migration, end to end
// ---------------------------------------------------------------------------

/// The windows the walk schedules with.
pub const WARM_UP: u32 = 10;
pub const COOL_OFF: u32 = 10;

pub fn rc_stage() -> pallet_rc2_migrator::MigrationStageOf<RelayRuntime> {
	pallet_rc2_migrator::RcMigrationStage::<RelayRuntime>::get()
}

pub fn ct_stage() -> CtStage {
	pallet_ct_migrator::CtMigrationStage::<network::ct::Runtime>::get()
}

/// A para besides the Coretime chain that the relay chain sends to during the data stages, with
/// what delivers a block's messages to it.
pub type Destination<'a> = (ParaId, &'a mut dyn FnMut(Vec<InboundDownwardMessage>));

/// Deliver each block's messages to `P` and run a block there, for [`walk_migration`]'s
/// destinations. Drain `P` with [`drain_dmp`] after the walk.
pub fn dmp_sink<P: Para>(
	ext: &mut TestExternalities,
) -> impl FnMut(Vec<InboundDownwardMessage>) + '_ {
	move |dmp| {
		ext.execute_with(|| {
			enqueue_dmp::<P>(dmp);
			next_block_para::<P>();
		})
	}
}

/// The relay chain's issuance that no account holds, measured the way it would be off-chain
/// before scheduling the migration.
pub fn unheld_issuance_rc() -> u128 {
	let held: u128 = frame_system::Account::<RelayRuntime>::iter()
		.map(|(_, info)| info.data.total())
		.sum();
	pallet_balances::TotalIssuance::<RelayRuntime>::get().saturating_sub(held)
}

/// Walk both chains from `Pending` to `MigrationDone` over their real queues.
///
/// After each data block, deliver the relay chain's messages to Coretime and hand messages for
/// each of `others` to that para's delivery.
/// After the cool-off, run the manager reap and deliver its payout, then deliver the unlock
/// signal to Coretime.
///
/// `probe_rc` runs inside the relay chain at every stage the walk passes, `probe_ct` inside the
/// Coretime chain at each of its stages. Each probe runs in a storage layer that is rolled back,
/// so it can change state without moving the walk.
pub fn walk_migration(
	rc: &mut TestExternalities,
	ct: &mut TestExternalities,
	others: &mut [Destination],
	probe_rc: impl Fn(),
	probe_ct: impl Fn(),
) {
	let probe_rc = || hypothetically!(probe_rc());
	let probe_ct = || hypothetically!(probe_ct());
	let ct_para: ParaId = CoretimePara::PARA_ID.into();

	// The relay chain schedules the start and sends its start signal.
	let dmp = rc.execute_with(|| {
		assert_eq!(rc_stage(), RcStage::Pending);
		probe_rc();

		// The block whose hooks first see a clock at or past `start` is the third from here,
		// since hooks run before the timestamp inherent.
		let start = now_ms_rc() + 2 * RC_BLOCK_TIME_MS;
		assert_ok!(pallet_rc2_migrator::Pallet::<RelayRuntime>::schedule_migration(
			network::relay::RuntimeOrigin::root(),
			start,
			WARM_UP,
			COOL_OFF,
			unheld_issuance_rc(),
		));
		next_block_rc();
		next_block_rc();
		assert_eq!(rc_stage(), RcStage::Scheduled { start });
		probe_rc();

		next_block_rc();
		assert_eq!(rc_stage(), RcStage::WaitingForCt);
		probe_rc();
		take_dmp(ct_para)
	});

	// The Coretime chain opens and answers.
	let ump = ct.execute_with(|| {
		assert_eq!(ct_stage(), CtStage::Pending);
		probe_ct();
		enqueue_dmp::<CoretimePara>(dmp);
		next_block_para::<CoretimePara>();
		assert_eq!(ct_stage(), CtStage::DataMigrationOngoing);
		probe_ct();
		take_ump::<CoretimePara>()
	});

	// The relay chain warms up and opens the data stages.
	rc.execute_with(|| {
		enqueue_ump(ct_para, ump);
		next_block_rc();
		let RcStage::WarmUp { end_at } = rc_stage() else {
			panic!("readiness did not admit the machine to the warm-up: {:?}", rc_stage())
		};
		probe_rc();

		set_block_number_rc(end_at - 1);
		next_block_rc();
		assert_eq!(rc_stage(), RcStage::AccountsInit);
	});

	// The data stages run until the cool-off opens, each block's messages delivered as they are
	// sent.
	let other_paras: Vec<ParaId> = others.iter().map(|(para, _)| *para).collect();
	let max_blocks = rc.execute_with(|| {
		// Accounts and Sweep Dust each walk System::Account. Proxy drains definitions and
		// announcements, and Sweep Dust clears at most one saved entry per proxy set.
		let accounts = frame_system::Account::<RelayRuntime>::iter_keys().count();
		let proxies = pallet_proxy::Proxies::<RelayRuntime>::iter_keys().count();
		let announcements = pallet_proxy::Announcements::<RelayRuntime>::iter_keys().count();
		// The asset trap stage walks the legacy traps the runtime lists, then the held traps. Each
		// trap it moves takes a message.
		let asset_traps = <RelayRuntime as pallet_rc2_migrator::Config>::LegacyAssetTraps::get()
			.len() + pallet_rc2_migrator::HeldAssetTraps::iter_keys().count();
		let limits = pallet_rc2_migrator::Limits::<RelayRuntime>::get();
		let per_block = limits.items_per_block() as usize;
		// Allow for partial batches, stage transitions, and the fixed-cost stages.
		(2 * accounts + 2 * proxies + announcements).div_ceil(per_block) +
			asset_traps.div_ceil(limits.xcm_per_block as usize) +
			30
	});
	let mut blocks = 0;
	let cool_off_end = loop {
		let (cool_off_end, to_ct, to_others) = rc.execute_with(|| {
			probe_rc();
			if let RcStage::CoolOff { end_at } = rc_stage() {
				return (Some(end_at), vec![], vec![]);
			}
			assert!(
				blocks < max_blocks,
				"the data stages did not reach the cool-off: {:?}",
				rc_stage()
			);
			next_block_rc();
			let to_others = other_paras.iter().map(|para| take_dmp(*para)).collect();
			(None, take_dmp(ct_para), to_others)
		});
		if let Some(end_at) = cool_off_end {
			break end_at;
		}
		blocks += 1;

		if !to_ct.is_empty() {
			let ump = ct.execute_with(|| {
				enqueue_dmp::<CoretimePara>(to_ct);
				next_block_para::<CoretimePara>();
				take_ump::<CoretimePara>()
			});
			rc.execute_with(|| enqueue_ump(ct_para, ump));
		}
		for ((_, deliver), dmp) in others.iter_mut().zip(to_others) {
			if !dmp.is_empty() {
				deliver(dmp);
			}
		}
	};
	ct.execute_with(drain_dmp::<CoretimePara>);

	// The relay reaps the manager while Coretime is still locked.
	let to_others: Vec<_> = rc.execute_with(|| {
		set_block_number_rc(cool_off_end - 1);
		next_block_rc();
		assert_eq!(rc_stage(), RcStage::ReapManager { retries: 0 });
		probe_rc();
		next_block_rc();
		assert_eq!(rc_stage(), RcStage::SendEndLockdown);
		probe_rc();
		assert!(take_dmp(ct_para).is_empty());
		other_paras.iter().map(|para| take_dmp(*para)).collect()
	});
	for ((_, deliver), dmp) in others.iter_mut().zip(to_others) {
		if !dmp.is_empty() {
			deliver(dmp);
		}
	}

	let dmp = rc.execute_with(|| {
		next_block_rc();
		assert_eq!(rc_stage(), RcStage::MigrationDone);
		probe_rc();
		take_dmp(ct_para)
	});
	ct.execute_with(|| {
		assert_eq!(ct_stage(), CtStage::DataMigrationOngoing);
		enqueue_dmp::<CoretimePara>(dmp);
		next_block_para::<CoretimePara>();
		assert_eq!(ct_stage(), CtStage::MigrationDone);
		probe_ct();
	});
}

/// Run blocks on parachain `P` until its downward queue has nothing left to process. Pages that
/// only hold overweight messages stay, but are not processed again.
pub fn drain_dmp<P: Para>() {
	for _ in 0..100 {
		if MqPallet::<P>::footprint(ParachainMessageOrigin::Parent).ready_pages == 0 {
			return;
		}
		next_block_para::<P>();
	}
	panic!("{}'s downward queue did not drain", P::CHAIN.name());
}
