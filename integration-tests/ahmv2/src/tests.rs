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

//! Tests for the AHM v2 migration.
//!
//! Tests use the multi-thread tokio runtime because [`load`] spawns snapshot hydration onto a
//! worker; on the default single-thread runtime, `tokio::join!`-ed loads would run one after the
//! other.

use crate::{
	checks::{
		accounts::AccountsChecker,
		asset_traps::{self, AssetTrapsChecker},
		dust::SweepDustChecker,
		issuance::IssuanceChecker,
		manager::ManagerChecker,
		proxies::ProxiesChecker,
		session::ValidatorsChecker,
		sweep::SweepChecker,
		ti_correction::TiCorrectionChecker,
		ParaMigrationCheck, RcMigrationCheck,
	},
	mock::*,
};
use codec::{Decode, Encode};
use cumulus_pallet_parachain_system::MaxDmpMessageLenOf;
use cumulus_primitives_core::UpwardMessage;
use frame_support::{
	assert_ok,
	traits::{fungible::Mutate, Get},
	weights::Weight,
};
use network::constants::{system_parachain, time::MINUTES};
use pallet_message_queue::{
	Event::{Processed, ProcessingFailed},
	WeightInfo as _,
};
use pallet_rc2_migrator::{
	ah_claimer,
	test_utils::{
		largest_stage_messages, open_downward_queue, run_asset_trap_stage, StageMessages,
	},
	AssetTraps, BlockLimits, MigratedBalances, MigrationStage as RcStage, RcMigratedBalance,
	WeightInfo as _,
};
use sp_io::TestExternalities;
use sp_runtime::AccountId32;
use xcm::{latest::prelude::*, VersionedAssets, VersionedXcm};
use xcm_executor::{traits::WeightBounds, XcmExecutor};

/// An XCM program that executes `call` on the destination with the sender's sovereign-account
/// origin. Both the RC and the system parachains grant each other unpaid execution, so no fee
/// payment is needed.
fn unpaid_transact<Call: Encode>(call: Call) -> Xcm<()> {
	Xcm(vec![
		UnpaidExecution { weight_limit: Unlimited, check_origin: None },
		Transact {
			origin_kind: OriginKind::SovereignAccount,
			fallback_max_weight: None,
			call: call.encode().into(),
		},
	])
}

// One block-production test per chain, so a failure names the chain that broke.
// 10 blocks run the hooks against whatever the live snapshot carries; `next_block_*` asserts on
// every block that nothing fails processing and that the weight stays under 80% of the block
// limit.
#[tokio::test(flavor = "multi_thread")]
async fn relay_chain_produces_blocks() {
	load(Chain::Relay).await.execute_with(|| {
		for _ in 0..10 {
			next_block_rc();
		}
	});
}

#[tokio::test(flavor = "multi_thread")]
async fn coretime_produces_blocks() {
	load(Chain::Coretime).await.execute_with(|| {
		for _ in 0..10 {
			next_block_para::<CoretimePara>();
		}
	});
}

#[tokio::test(flavor = "multi_thread")]
async fn rc_and_coretime_exchange_messages() {
	message_round_trip::<CoretimePara>().await;
}

/// Assert that a `System::Remarked` event was emitted on runtime `T`.
fn assert_remarked<T: frame_system::Config>(chain: Chain)
where
	T::RuntimeEvent: TryInto<frame_system::Event<T>>,
{
	assert!(
		frame_system::Pallet::<T>::events().into_iter().any(|record| matches!(
			record.event.try_into(),
			Ok(frame_system::Event::<T>::Remarked { .. })
		)),
		"remark did not execute on {}",
		chain.name()
	);
}

/// Sends a `System::remark_with_event` from the RC to `P` and back, asserting on the destination
/// that the remark actually executed.
async fn message_round_trip<P: Para>()
where
	RuntimeCallFor<P>: From<frame_system::Call<P::Runtime>>,
{
	let (mut rc, mut para) = tokio::join!(load(Chain::Relay), load(P::CHAIN));

	// RC -> para.
	let call: RuntimeCallFor<P> =
		frame_system::Call::<P::Runtime>::remark_with_event { remark: b"ahmv2 dmp".to_vec() }
			.into();
	let xcm = unpaid_transact(call);
	let dmp = rc.execute_with(|| {
		send_dmp(P::PARA_ID.into(), xcm.clone());
		next_block_rc();
		take_dmp(P::PARA_ID.into())
	});
	// The live snapshot may have queued unrelated messages for this para, so only assert that
	// ours is among them.
	let encoded = VersionedXcm::from(xcm).encode();
	assert!(
		dmp.iter().any(|message| message.msg == encoded),
		"RC did not queue the DMP message for {}",
		P::CHAIN.name()
	);

	para.execute_with(|| {
		enqueue_dmp::<P>(dmp);
		next_block_para::<P>();
		assert_remarked::<P::Runtime>(P::CHAIN);
	});

	// para -> RC.
	let call: network::relay::RuntimeCall =
		frame_system::Call::remark_with_event { remark: b"ahmv2 ump".to_vec() }.into();
	let xcm = unpaid_transact(call);
	let ump = para.execute_with(|| {
		send_ump::<P>(xcm.clone());
		take_ump::<P>()
	});
	assert!(
		ump.contains(&VersionedXcm::from(xcm).encode()),
		"{} did not queue the UMP message for the RC",
		P::CHAIN.name()
	);

	rc.execute_with(|| {
		enqueue_ump(P::PARA_ID.into(), ump);
		next_block_rc();
		assert_remarked::<network::relay::Runtime>(Chain::Relay);
	});
}

/// A para the relay chain's barrier turns away outright, because it is not a system chain.
const OUTSIDER_PARA: u32 = 4242;

/// A system para that is not the Coretime chain. The barrier lets its message in, so the only
/// thing standing between it and the migration is `CtOrigin`.
/// Once data moves, the barrier admits only this para and the Coretime chain.
const SYSTEM_IMPOSTOR_PARA: u32 = system_parachain::ASSET_HUB_ID;

/// Schedule the migration and walk both chains through the handshake over their real queues: the
/// relay chain sends its start signal at the scheduled time, the Coretime chain opens and answers.
///
/// Returns that answer undelivered, so a test can decide who delivers it. `enqueue_dmp` decodes
/// the start signal with the real Coretime `RuntimeCall`, so a stale pallet or call index fails
/// here.
fn run_handshake(rc: &mut TestExternalities, ct: &mut TestExternalities) -> Vec<UpwardMessage> {
	// The relay chain is inert until governance schedules the migration, and stays inert until
	// the start block.
	let dmp = rc.execute_with(|| {
		assert_eq!(rc_stage(), RcStage::Pending);
		next_block_rc();
		assert_eq!(rc_stage(), RcStage::Pending, "an unscheduled migration must not start");

		// Two blocks' worth of time ahead: the block whose hooks first see a clock at or past
		// `start` is the third from here, since hooks run before the timestamp inherent.
		let start = now_ms_rc() + 2 * RC_BLOCK_TIME_MS;
		assert_ok!(pallet_rc2_migrator::Pallet::<network::relay::Runtime>::schedule_migration(
			network::relay::RuntimeOrigin::root(),
			start,
			WARM_UP,
			COOL_OFF,
			// the handshake never reaches TI Correction
			0,
		));

		next_block_rc();
		next_block_rc();
		assert_eq!(rc_stage(), RcStage::Scheduled { start }, "must not start before its time");

		next_block_rc();
		assert_eq!(rc_stage(), RcStage::WaitingForCt);
		take_dmp(CoretimePara::PARA_ID.into())
	});
	assert!(!dmp.is_empty(), "the relay chain queued no start signal for the Coretime chain");

	let ump = ct.execute_with(|| {
		assert_eq!(ct_stage(), pallet_ct_migrator::MigrationStage::Pending);
		enqueue_dmp::<CoretimePara>(dmp);
		next_block_para::<CoretimePara>();

		assert_eq!(ct_stage(), pallet_ct_migrator::MigrationStage::DataMigrationOngoing);
		take_ump::<CoretimePara>()
	});
	assert!(!ump.is_empty(), "the Coretime chain queued no answer for the relay chain");
	ump
}

/// The checkers of every stage, run on each chain before and after the migration.
type Checks = (
	AccountsChecker,
	ProxiesChecker,
	ValidatorsChecker,
	SweepChecker,
	SweepDustChecker,
	ManagerChecker,
	IssuanceChecker,
	TiCorrectionChecker,
	AssetTrapsChecker,
);

/// The account the full run appoints as manager.
const MANAGER: AccountId32 = AccountId32::new([0x4d; 32]);

/// Fund [`MANAGER`] with free balance only and appoint it for the Reap Manager stage.
fn appoint_manager() {
	type Rc = network::relay::Runtime;
	let balance = 100 * <Rc as pallet_balances::Config>::ExistentialDeposit::get();
	assert_ok!(pallet_balances::Pallet::<Rc>::mint_into(&MANAGER, balance));
	assert_ok!(pallet_rc2_migrator::Pallet::<Rc>::set_manager(
		network::relay::RuntimeOrigin::root(),
		Some(MANAGER),
	));
}

/// The migration, driven end to end over live Relay Chain, Coretime and Asset Hub state, with the
/// checks of every stage run before and after.
#[tokio::test(flavor = "multi_thread")]
async fn the_migration_runs_to_completion() {
	let (mut rc, mut ct, mut ah) =
		tokio::join!(load(Chain::Relay), load(CoretimePara::CHAIN), load(AssetHubPara::CHAIN));
	rc.execute_with(appoint_manager);
	rc.execute_with(asset_traps::make_test_traps);

	let rc_pre = rc.execute_with(<Checks as RcMigrationCheck>::pre_check);
	let ct_pre =
		ct.execute_with(|| <Checks as ParaMigrationCheck<CoretimePara>>::pre_check(&rc_pre));
	let ah_pre =
		ah.execute_with(|| <Checks as ParaMigrationCheck<AssetHubPara>>::pre_check(&rc_pre));

	{
		let mut to_ah = dmp_sink::<AssetHubPara>(&mut ah);
		walk_migration(
			&mut rc,
			&mut ct,
			&mut [(AssetHubPara::PARA_ID.into(), &mut to_ah)],
			|| (),
			|| (),
		);
	}
	ah.execute_with(drain_dmp::<AssetHubPara>);

	let rc_post = rc.execute_with(|| <Checks as RcMigrationCheck>::post_check(&rc_pre));
	ct.execute_with(|| {
		<Checks as ParaMigrationCheck<CoretimePara>>::post_check(&rc_pre, &rc_post, ct_pre)
	});
	ah.execute_with(|| {
		<Checks as ParaMigrationCheck<AssetHubPara>>::post_check(&rc_pre, &rc_post, ah_pre)
	});
}

/// Readiness is only accepted from the Coretime chain.
#[tokio::test(flavor = "multi_thread")]
async fn readiness_from_another_parachain_is_refused() {
	let (mut rc, mut ct) = tokio::join!(load(Chain::Relay), load(CoretimePara::CHAIN));

	// GIVEN a relay chain waiting for the Coretime chain to be ready
	let ump = run_handshake(&mut rc, &mut ct);

	// WHEN a para that is not a system chain sends that same message. THEN the barrier turns it
	// away before it executes, and the relay chain is still waiting.
	rc.execute_with(|| {
		drain_inbound_queues(OUTSIDER_PARA);
		drain_inbound_queues(SYSTEM_IMPOSTOR_PARA);
		enqueue_ump(OUTSIDER_PARA.into(), ump.clone());
		assert_eq!(
			ump_outcome(OUTSIDER_PARA),
			Some(false),
			"the barrier must refuse a message from a para that is not a system chain"
		);
		assert_eq!(rc_stage(), RcStage::WaitingForCt);
	});

	// WHEN a system para sends it. THEN the barrier admits the message and `Transact` runs, so
	// this is `CtOrigin` refusing the call rather than the barrier refusing the message -- and
	// the `ExpectTransactStatus` that follows the call turns that refusal into a failed message.
	rc.execute_with(|| {
		enqueue_ump(SYSTEM_IMPOSTOR_PARA.into(), ump);
		assert_eq!(
			ump_outcome(SYSTEM_IMPOSTOR_PARA),
			Some(false),
			"a refused call must fail the message, not report success"
		);
		assert_eq!(rc_stage(), RcStage::WaitingForCt);
	});
}

/// Run relay-chain blocks until `para`'s upward queue is empty, and say how many it took.
/// `None` if it was still not empty after `limit` blocks.
fn blocks_to_drain_ump(para: u32, limit: u32) -> Option<u32> {
	for blocks in 0..limit {
		if !has_queued_ump(para) {
			return Some(blocks);
		}
		next_block_rc_unchecked();
	}
	None
}

/// Empty `para`'s queue
fn drain_inbound_queues(para: u32) {
	blocks_to_drain_ump(para, 5 * MINUTES)
		.unwrap_or_else(|| panic!("para {para}'s queue did not drain"));
}

/// Whether `para`'s upward queue still holds an undelivered page.
fn has_queued_ump(para: u32) -> bool {
	let queue = UmpOrigin::Ump(UmpQueue::Para(para.into()));
	pallet_message_queue::Pages::<network::relay::Runtime>::iter_keys()
		.any(|(origin, _page)| origin == queue)
}

/// Run relay-chain blocks until the message queue reports on a message from `para`'s upward queue,
/// and say whether the executor accepted it. `None` if none was reported at all.
fn ump_outcome(para: u32) -> Option<bool> {
	let queue = UmpOrigin::Ump(UmpQueue::Para(para.into()));

	for _ in 0..10 {
		next_block_rc_unchecked();
		for record in frame_system::Pallet::<network::relay::Runtime>::events() {
			match record.event {
				network::relay::RuntimeEvent::MessageQueue(Processed {
					origin, success, ..
				}) if origin == queue => return Some(success),
				network::relay::RuntimeEvent::MessageQueue(ProcessingFailed { origin, .. })
					if origin == queue =>
					return Some(false),
				_ => (),
			}
		}
	}
	None
}

/// An asset trap of the relay chain becomes one of Asset Hub's. The message the relay chain sends
/// for it has Asset Hub's own `pallet-xcm` trap the amount for the same claimer, whether or not
/// Asset Hub has an account for that claimer, and an account claims its own there.
///
/// Runs on fresh state of both chains, with no snapshot.
#[test]
fn an_asset_trap_moves_from_the_relay_chain_to_asset_hub_for_its_claimer() {
	type Rc = network::relay::Runtime;
	type Ah = network::ah::Runtime;
	let units = network::constants::currency::UNITS;
	let alice = AccountId32::new([0xa1; 32]);
	// The way `pallet-xcm` names an account that signs, on both chains.
	let this_network = network::relay::xcm_config::ThisNetwork::get();
	let account: Location =
		Junction::AccountId32 { network: Some(this_network), id: alice.clone().into() }.into();
	// A location Asset Hub derives no account for.
	let inside_a_para = [Parachain(3999), PalletInstance(50), GeneralIndex(7)];
	// A legacy trap the runtime lists.
	let listed = <Rc as pallet_rc2_migrator::Config>::LegacyAssetTraps::get()
		.into_iter()
		.next()
		.expect("the runtime lists legacy traps");
	let listed_claimer = ah_claimer(&listed.claimer, AssetHubPara::PARA_ID)
		.expect("a listed claimer has a name on Asset Hub");

	// GIVEN the relay chain's `pallet-xcm` holds that legacy trap, a held trap for an account,
	// and a held trap for a location inside a parachain.
	let messages = TestExternalities::default().execute_with(|| {
		assert_ok!(pallet_xcm::Pallet::<Rc>::force_default_xcm_version(
			network::relay::RuntimeOrigin::root(),
			Some(XCM_VERSION),
		));
		open_downward_queue::<Rc>(AssetHubPara::PARA_ID);
		AssetTraps::insert(listed.hash().expect("a listed trap has a key"), 1);
		asset_traps::make_held_traps(&[
			(account.clone(), 3 * units),
			(Location::new(0, inside_a_para), units),
		]);

		// WHEN the asset trap stage runs to its end.
		RcMigratedBalance::<Rc>::put(MigratedBalances {
			kept: pallet_balances::TotalIssuance::<Rc>::get(),
			..Default::default()
		});
		run_asset_trap_stage::<Rc>();
		assert_eq!(rc_stage(), RcStage::Sweep);
		assert_eq!(AssetTraps::iter().count(), 0);
		assert_eq!(pallet_xcm::HeldAssetTraps::<Rc>::iter().count(), 0);
		take_dmp(AssetHubPara::PARA_ID.into())
	});
	assert_eq!(messages.len(), 3, "one message per trap");
	let moved = listed.amount + 4 * units;

	TestExternalities::default().execute_with(|| {
		// GIVEN Asset Hub's trap account, set up the way the `pallet-xcm` migration does, and its
		// checking account, which pays out what the relay chain teleports in.
		let trap_account = pallet_xcm::Pallet::<Ah>::trap_account().expect("the location converts");
		let ed = <Ah as pallet_balances::Config>::ExistentialDeposit::get();
		assert_ok!(pallet_balances::Pallet::<Ah>::mint_into(&trap_account, ed));
		let checking = pallet_xcm::Pallet::<Ah>::check_account();
		assert_ok!(pallet_balances::Pallet::<Ah>::mint_into(&checking, ed + moved));
		let balance = |who: &AccountId32| frame_system::Account::<Ah>::get(who).data.free;
		let held = |claimer: &Location| {
			pallet_xcm::Pallet::<Ah>::held_asset_trap(claimer, &AssetId(Location::parent()))
		};

		// WHEN Asset Hub executes what the relay chain sent it.
		for message in messages {
			let message = VersionedXcm::<network::ah::RuntimeCall>::decode(&mut &message.msg[..])
				.expect("the relay chain sends an XCM");
			let outcome = XcmExecutor::<network::ah::xcm_config::XcmConfig>::prepare_and_execute(
				Location::parent(),
				message.try_into().expect("in a version Asset Hub reads"),
				&mut [0u8; 32],
				Weight::MAX,
				Weight::MAX,
			);
			assert_ok!(outcome.ensure_complete());
		}

		// THEN its `pallet-xcm` holds all three in its trap account, each on record for its
		// claimer as Asset Hub names it.
		assert_eq!(balance(&trap_account), ed + moved);
		assert_eq!(balance(&checking), ed);
		assert_eq!(held(&listed_claimer), listed.amount);
		assert_eq!(held(&account), 3 * units);
		assert_eq!(held(&Location::new(1, inside_a_para)), units);

		// WHEN the account claims its trap, signing as the same account. THEN it has it.
		assert_ok!(pallet_xcm::Pallet::<Ah>::claim_assets(
			network::ah::RuntimeOrigin::signed(alice.clone()),
			Box::new(VersionedAssets::from(Assets::from((Location::parent(), 3 * units)))),
			Box::new(account.clone().into()),
		));
		assert_eq!(balance(&alice), 3 * units);
		assert_eq!(held(&account), 0);
		assert_eq!(balance(&trap_account), ed + moved - 3 * units);
	});
}

/// Sweep Dust sends an account's dust to its owner on Asset Hub only if it is worth at least Asset
/// Hub's existential deposit, so the relay chain's copy of that deposit must be Asset Hub's.
#[test]
fn the_relay_chain_knows_asset_hubs_existential_deposit() {
	assert_eq!(
		<network::relay::Runtime as pallet_rc2_migrator::Config>::AhExistentialDeposit::get(),
		network::ah::ExistentialDeposit::get(),
	);
}

type CtWeigher = <network::ct::xcm_config::XcmConfig as xcm_executor::Config>::Weigher;
type AhWeigher = <network::ah::xcm_config::XcmConfig as xcm_executor::Config>::Weigher;
type CtQueueWeight = <network::ct::Runtime as pallet_message_queue::Config>::WeightInfo;
type AhQueueWeight = <network::ah::Runtime as pallet_message_queue::Config>::WeightInfo;
type RcMigratorWeight = <network::relay::Runtime as pallet_rc2_migrator::Config>::WeightInfo;

/// The message of each kind the data stages send, in batches of `items` items or of as many as
/// a message takes, as a relay chain with nothing else in it sends them.
fn stage_messages(items: Option<u32>) -> StageMessages {
	TestExternalities::default().execute_with(|| {
		// The router writes a message in the version it knows the destination to read.
		assert_ok!(pallet_xcm::Pallet::<network::relay::Runtime>::force_default_xcm_version(
			network::relay::RuntimeOrigin::root(),
			Some(XCM_VERSION),
		));
		largest_stage_messages::<network::relay::Runtime>(items)
	})
}

/// What `message`, as the relay chain queued it, weighs for the chain that executes it.
fn weigh<Call, Weigher: WeightBounds<Call>>(message: &[u8]) -> Weight
where
	VersionedXcm<Call>: Decode,
	Xcm<Call>: TryFrom<VersionedXcm<Call>>,
{
	let message =
		VersionedXcm::<Call>::decode(&mut &message[..]).expect("the relay chain sends an XCM");
	let mut message = Xcm::try_from(message).ok().expect("in a version the receiving chain reads");
	Weigher::weight(&mut message, Weight::MAX).expect("the receiving chain can weigh the message")
}

/// What the message queue of a chain may take at the start of a block.
fn queue_budget<T: pallet_message_queue::Config>() -> Weight {
	T::ServiceWeight::get().expect("the chain processes messages at the start of a block")
}

/// A message that weighs more than the queue of the receiving chain may take at once is set
/// aside as overweight, for somebody to execute by hand. So the largest message a stage can send
/// has to weigh less, whatever the limits are set to.
#[test]
fn no_stage_message_is_overweight_for_the_chain_that_receives_it() {
	let messages = stage_messages(None);

	// The weights and the budgets are read as the receiving chains have them at genesis.
	TestExternalities::default().execute_with(|| {
		// Half of what the queue may take: the rest covers its own bookkeeping many times over.
		let ct_budget = queue_budget::<network::ct::Runtime>() / 2;
		let ah_budget = queue_budget::<network::ah::Runtime>() / 2;

		for (kind, message) in [("accounts", &messages.accounts), ("proxies", &messages.proxies)] {
			let weight = weigh::<network::ct::RuntimeCall, CtWeigher>(message);
			assert!(weight.all_lte(ct_budget), "{kind}: {weight:?} is above {ct_budget:?}");
		}
		for (kind, message) in [("balances", &messages.balances), ("asset trap", &messages.trap)] {
			let weight = weigh::<network::ah::RuntimeCall, AhWeigher>(message);
			assert!(weight.all_lte(ah_budget), "{kind}: {weight:?} is above {ah_budget:?}");
		}
	});
}

/// At the default limits, the messages a stage sends a chain while that chain makes one block
/// fit what its queue takes at the start of a block, storage proof included. So the chain keeps
/// up with the migration, and has the rest of its block for anything else.
#[test]
fn the_default_limits_send_what_the_receiving_chains_process() {
	let limits = BlockLimits::default();
	let messages = stage_messages(Some(limits.items_per_xcm));

	// The weights and the budgets are read as the receiving chains have them at genesis.
	TestExternalities::default().execute_with(|| {
		// The Coretime chain makes a block every few relay chain blocks, and finds the messages
		// of all of them.
		let relay_blocks: u32 =
			<network::ct::Runtime as pallet_ct_migrator::Config>::RcBlockTimeRatio::get();
		let per_block = u64::from(limits.xcm_per_block * relay_blocks);
		let budget = queue_budget::<network::ct::Runtime>();
		for (kind, message) in [("accounts", &messages.accounts), ("proxies", &messages.proxies)] {
			let weight = weigh::<network::ct::RuntimeCall, CtWeigher>(message)
				.saturating_add(CtQueueWeight::service_page_item())
				.saturating_mul(per_block);
			assert!(weight.all_lte(budget), "{kind}: {weight:?} a block is above {budget:?}");
		}

		// Asset Hub makes at least a block for every relay chain block.
		let per_block = u64::from(limits.xcm_per_block);
		let budget = queue_budget::<network::ah::Runtime>();
		for (kind, message) in [("balances", &messages.balances), ("asset trap", &messages.trap)] {
			let weight = weigh::<network::ah::RuntimeCall, AhWeigher>(message)
				.saturating_add(AhQueueWeight::service_page_item())
				.saturating_mul(per_block);
			assert!(weight.all_lte(budget), "{kind}: {weight:?} a block is above {budget:?}");
		}
	});
}

/// At the default limits, a block of a data stage that fills its messages is within the work
/// budget, even after a message queue that took all it may. So it is the limits on messages that
/// end such a block, and the budget only ends one that works on what sends little: accounts left
/// for a later stage, traps claimed since.
#[test]
fn a_block_that_fills_its_messages_at_the_default_limits_fits_the_work_budget() {
	type Migrator = network::relay::Runtime;
	let limits = BlockLimits::default();
	// what the block has left for the migrator once the message queue took all it may
	let left = <Migrator as pallet_rc2_migrator::Config>::MaxBlockWeightUsed::get()
		.saturating_sub(queue_budget::<network::relay::Runtime>());
	let budget = <Migrator as pallet_rc2_migrator::Config>::MaxWeightPerBlock::get().min(left);
	let messages = u64::from(limits.xcm_per_block);
	let items = u64::from(limits.items_per_block());

	// a stage that sends batches of items to `chains` chains, an item for each `unit` of work
	let batches = |chains: u64, unit: Weight| {
		RcMigratorWeight::on_initialize_data_stage()
			.saturating_add(RcMigratorWeight::send_xcm().saturating_mul(chains * messages))
			.saturating_add(unit.saturating_mul(items))
	};
	// the asset trap stage, which sends each trap in a message of its own
	let traps = RcMigratorWeight::on_initialize_data_stage()
		.saturating_add(RcMigratorWeight::legacy_asset_traps())
		.saturating_add(
			RcMigratorWeight::move_legacy_trap()
				.max(RcMigratorWeight::move_held_trap())
				.saturating_mul(messages),
		);

	for (stage, weight) in [
		("accounts", batches(2, RcMigratorWeight::withdraw_account())),
		("proxies", batches(1, RcMigratorWeight::migrate_proxy())),
		("sweep dust", batches(1, RcMigratorWeight::sweep_dust_account())),
		("asset traps", traps),
	] {
		assert!(weight.all_lte(budget), "{stage}: {weight:?} is above {budget:?}");
	}
}

/// The soft limit on a message is below what the message queue of each receiving chain takes.
#[test]
fn the_soft_message_limit_is_below_what_the_receiving_chains_take() {
	let ct = MaxDmpMessageLenOf::<network::ct::Runtime>::get();
	let ah = MaxDmpMessageLenOf::<network::ah::Runtime>::get();
	assert!(BlockLimits::MAX_XCM_SIZE < ct.min(ah));
}
