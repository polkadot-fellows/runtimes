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
		hrmp::{back_hrmp_records_with_reserves, HrmpChecker},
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
use codec::Encode;
use cumulus_pallet_parachain_system::MaxDmpMessageLenOf;
use cumulus_primitives_core::{relay_chain::HrmpChannelId, ParaId, UpwardMessage};
use frame_support::{
	assert_ok, hypothetically,
	traits::{
		fungible::{InspectHold, Mutate},
		Get, PalletInfoAccess, UnfilteredDispatchable,
	},
};
use hrmp_primitives::{
	ChannelId, DepositError, DepositSide, MessageToPara, MessageToParaV1, MessageToRelay,
	MessageToRelayV1,
};
use migrator_types::sibling_account;
use network::constants::{currency::UNITS, system_parachain, time::MINUTES};
use pallet_message_queue::Event::{Processed, ProcessingFailed};
use pallet_rc2_migrator::{BlockLimits, MigrationStage as RcStage};
use runtime_parachains::{configuration::ActiveConfig, hrmp, Origin as ParachainOrigin};
use sp_io::TestExternalities;
use sp_runtime::{traits::AccountIdConversion, AccountId32};
use xcm::{latest::prelude::*, VersionedXcm};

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
	HrmpChecker,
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

	// GIVEN every para reserves what its HRMP records say, which the live state falls short of.
	rc.execute_with(back_hrmp_records_with_reserves);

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
			asset_traps::test_traps().into_iter().map(|(trap, _)| trap).collect(),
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

/// The relay chain leaves unpaid any asset trap worth less than Asset Hub's existential deposit,
/// so its copy of that deposit must be Asset Hub's.
#[test]
fn the_relay_chain_knows_asset_hubs_existential_deposit() {
	assert_eq!(
		<network::relay::Runtime as pallet_rc2_migrator::Config>::AhExistentialDeposit::get(),
		network::ah::ExistentialDeposit::get(),
	);
}

/// The soft limit on a message is below what the message queue of each receiving chain takes.
#[test]
fn the_soft_message_limit_is_below_what_the_receiving_chains_take() {
	let ct = MaxDmpMessageLenOf::<network::ct::Runtime>::get();
	let ah = MaxDmpMessageLenOf::<network::ah::Runtime>::get();
	assert!(BlockLimits::MAX_XCM_SIZE < ct.min(ah));
}

/// The call each chain encodes for the other's HRMP deposit pallet is the call the other decodes.
#[test]
fn the_hrmp_deposit_messages_are_the_calls_the_other_chain_decodes() {
	// The relay chain encodes the pallet index, the call index and the message.
	let to_para = MessageToPara::V1(MessageToParaV1::SetDeposits {
		id: 7,
		channel: ChannelId { sender: 2000, recipient: 2001 },
		sender: Some(10),
		recipient: None,
	});
	assert_eq!(
		(
			system_parachain::coretime::HRMP_PARA_PALLET_INDEX,
			pallet_hrmp_para::RECEIVE_CALL_INDEX,
			to_para.clone()
		)
			.encode(),
		network::ct::RuntimeCall::HrmpPara(pallet_hrmp_para::Call::receive { message: to_para })
			.encode(),
	);
	assert_eq!(
		system_parachain::coretime::HRMP_PARA_PALLET_INDEX as usize,
		<network::ct::HrmpPara as PalletInfoAccess>::index()
	);

	// The Coretime chain does the same.
	let to_relay = MessageToRelay::V1(MessageToRelayV1::DepositsSet {
		id: 7,
		result: Err(DepositError::InsufficientFunds),
	});
	assert_eq!(
		(
			network::constants::HRMP_RELAY_PALLET_INDEX,
			pallet_hrmp_relay::RECEIVE_CALL_INDEX,
			to_relay.clone()
		)
			.encode(),
		network::relay::RuntimeCall::HrmpRelay(pallet_hrmp_relay::Call::receive {
			message: to_relay
		})
		.encode(),
	);
	assert_eq!(
		network::constants::HRMP_RELAY_PALLET_INDEX as usize,
		<network::relay::HrmpRelay as PalletInfoAccess>::index()
	);
}

type Rc = network::relay::Runtime;
type Ct = network::ct::Runtime;

fn para_origin(para: u32) -> network::relay::RuntimeOrigin {
	ParachainOrigin::Parachain(para.into()).into()
}

fn channel_id(sender: u32, recipient: u32) -> HrmpChannelId {
	HrmpChannelId { sender: sender.into(), recipient: recipient.into() }
}

fn open_channel(recipient: u32) -> network::relay::RuntimeCall {
	hrmp::Call::<Rc>::hrmp_init_open_channel {
		recipient: recipient.into(),
		proposed_max_capacity: 1,
		proposed_max_message_size: 1,
	}
	.into()
}

fn accept_channel(sender: u32) -> network::relay::RuntimeCall {
	hrmp::Call::<Rc>::hrmp_accept_open_channel { sender: sender.into() }.into()
}

/// Two paras, neither a system chain, that can open a channel in each direction: live, not yet
/// connected, and below their channel limits. Found by trying, with the deposits paid for.
fn two_unconnected_paras() -> (u32, u32) {
	// Every registered para: with coretime, most of them are on demand.
	let mut paras: Vec<u32> = runtime_parachains::paras::Heads::<Rc>::iter_keys()
		.filter(|para| runtime_parachains::paras::Pallet::<Rc>::is_valid_para(*para))
		.map(u32::from)
		.filter(|para| *para >= 2000)
		.collect();
	paras.sort();
	let fund = |para: u32| {
		let sovereign: AccountId32 = ParaId::from(para).into_account_truncating();
		assert_ok!(pallet_balances::Pallet::<Rc>::mint_into(&sovereign, 1_000_000 * UNITS));
	};
	// Why the pairs that cannot were refused, and how many of them for each reason.
	let mut refusals = std::collections::BTreeMap::<String, u32>::new();
	for a in &paras {
		for b in paras.iter().filter(|b| *b != a) {
			let both_ways = hypothetically!({
				fund(*a);
				fund(*b);
				[(a, b), (b, a)].into_iter().try_for_each(|(from, to)| {
					open_channel(*to).dispatch_bypass_filter(para_origin(*from))?;
					accept_channel(*from).dispatch_bypass_filter(para_origin(*to))?;
					Ok::<_, frame_support::dispatch::DispatchErrorWithPostInfo>(())
				})
			});
			match both_ways {
				Ok(()) => return (*a, *b),
				Err(e) => *refusals.entry(format!("{:?}", e.error)).or_default() += 1,
			}
		}
	}
	panic!("no two of {} paras can open a channel in each direction: {refusals:?}", paras.len());
}

/// What `para` has on hold on the Coretime chain for its channels.
fn held_for_channels(para: u32) -> u128 {
	let reason: network::ct::RuntimeHoldReason =
		pallet_hrmp_para::HoldReason::ChannelDeposit.into();
	pallet_balances::Pallet::<Ct>::balance_on_hold(&reason, &sibling_account(para))
}

/// What the Coretime chain records for one side of the channel from `sender` to `recipient`.
fn deposit_on_coretime(sender: u32, recipient: u32, side: DepositSide) -> Option<u128> {
	pallet_hrmp_para::Deposits::<Ct>::get((ChannelId { sender, recipient }, side))
		.map(|deposit| deposit.amount)
}

/// Dispatch `call` on the relay chain as `para`, through the call filter.
///
/// How a para's message gets executed there after the migration is not part of this: a para has
/// nothing left to pay with, and nothing lets its message in for free yet (`TODO(ahm-v2)` in the
/// relay chain's `DenyOnceDataMigrationStarts`).
// TODO(ahm-v2): send the call as the para's own message instead, executed without payment by
// the `unpaid_transact` pallet, once that pallet is in with the next polkadot-sdk release.
fn dispatch_as_para(para: u32, call: network::relay::RuntimeCall) {
	use sp_runtime::traits::Dispatchable;
	assert_ok!(call.dispatch(para_origin(para)));
}

/// Dispatch `call` on the relay chain as `para`, carry what the relay chain then asks of the
/// Coretime chain there, and its answer back. Every message must execute on the chain it reaches.
fn hrmp_round_trip(
	rc: &mut TestExternalities,
	ct: &mut TestExternalities,
	para: u32,
	call: network::relay::RuntimeCall,
) {
	let ct_para: ParaId = CoretimePara::PARA_ID.into();
	let dmp = rc.execute_with(|| {
		dispatch_as_para(para, call);
		take_dmp(ct_para)
	});
	let ump = ct.execute_with(|| {
		enqueue_dmp::<CoretimePara>(dmp);
		next_block_para::<CoretimePara>();
		take_ump::<CoretimePara>()
	});
	rc.execute_with(|| {
		enqueue_ump(ct_para, ump);
		next_block_rc();
	});
}

/// HRMP through the migration and after it, over live Relay Chain and Coretime state: the
/// deposits move to the Coretime chain, and once the migration is done a para's HRMP calls on the
/// relay chain have its deposits taken and given back on the Coretime chain, over the real queues
/// of both chains.
#[tokio::test(flavor = "multi_thread")]
async fn hrmp_deposits_are_held_on_coretime_once_the_migration_is_done() {
	let (mut rc, mut ct) = tokio::join!(load(Chain::Relay), load(CoretimePara::CHAIN));

	// GIVEN every para reserves what its HRMP records say, which the live state falls short of.
	rc.execute_with(back_hrmp_records_with_reserves);

	let (alice, bob) = rc.execute_with(two_unconnected_paras);
	let rc_pre = rc.execute_with(<HrmpChecker as RcMigrationCheck>::pre_check);
	let ct_pre =
		ct.execute_with(|| <HrmpChecker as ParaMigrationCheck<CoretimePara>>::pre_check(&rc_pre));

	// WHEN the migration runs. THEN every deposit the relay chain records is held on the
	// Coretime chain, and the relay chain's records are as they were.
	walk_migration(&mut rc, &mut ct, vec![], &mut [], || (), || ());
	let rc_post = rc.execute_with(|| <HrmpChecker as RcMigrationCheck>::post_check(&rc_pre));
	ct.execute_with(|| {
		<HrmpChecker as ParaMigrationCheck<CoretimePara>>::post_check(&rc_pre, &rc_post, ct_pre)
	});

	// GIVEN a channel costs each side 10 units, and both paras have that on the Coretime chain.
	// Neither has that left on the relay chain.
	let price = 10 * UNITS;
	rc.execute_with(|| {
		ActiveConfig::<Rc>::mutate(|config| {
			config.hrmp_sender_deposit = price;
			config.hrmp_recipient_deposit = price;
		});
		for para in [alice, bob] {
			let sovereign: AccountId32 = ParaId::from(para).into_account_truncating();
			assert!(frame_system::Account::<Rc>::get(&sovereign).data.total() < price);
		}
	});
	let (alice_held, bob_held) = ct.execute_with(|| {
		for para in [alice, bob] {
			assert_ok!(pallet_balances::Pallet::<Ct>::mint_into(&sibling_account(para), 3 * price));
		}
		(held_for_channels(alice), held_for_channels(bob))
	});

	// WHEN Alice asks the relay chain for a channel to Bob. THEN the relay chain asks the
	// Coretime chain for her deposit, and waits for the answer before it records the request.
	let dmp = rc.execute_with(|| {
		dispatch_as_para(alice, open_channel(bob));
		assert_eq!(pallet_hrmp_relay::PendingRequests::<Rc>::iter().count(), 1);
		assert!(!hrmp::HrmpOpenChannelRequests::<Rc>::contains_key(channel_id(alice, bob)));
		take_dmp(CoretimePara::PARA_ID.into())
	});
	assert!(!dmp.is_empty(), "the relay chain asked nothing of the Coretime chain");

	// WHEN the Coretime chain gets the request. THEN it holds the deposit on Alice's sibling
	// account and answers.
	let ump = ct.execute_with(|| {
		enqueue_dmp::<CoretimePara>(dmp);
		next_block_para::<CoretimePara>();
		assert_eq!(held_for_channels(alice), alice_held + price);
		assert_eq!(deposit_on_coretime(alice, bob, DepositSide::Sender), Some(price));
		take_ump::<CoretimePara>()
	});
	assert!(!ump.is_empty(), "the Coretime chain did not answer");

	// WHEN the answer reaches the relay chain. THEN the request is recorded, with the deposit.
	rc.execute_with(|| {
		enqueue_ump(CoretimePara::PARA_ID.into(), ump);
		next_block_rc();
		assert_eq!(pallet_hrmp_relay::PendingRequests::<Rc>::iter().count(), 0);
		let request = hrmp::HrmpOpenChannelRequests::<Rc>::get(channel_id(alice, bob))
			.expect("the request is recorded");
		assert_eq!((request.sender_deposit, request.confirmed), (price, false));
	});

	// WHEN Bob accepts. THEN his deposit is held on the Coretime chain and the request is
	// confirmed.
	hrmp_round_trip(&mut rc, &mut ct, bob, accept_channel(alice));
	ct.execute_with(|| {
		assert_eq!(held_for_channels(bob), bob_held + price);
		assert_eq!(deposit_on_coretime(alice, bob, DepositSide::Recipient), Some(price));
	});
	rc.execute_with(|| {
		let request = hrmp::HrmpOpenChannelRequests::<Rc>::get(channel_id(alice, bob))
			.expect("the request is recorded");
		assert!(request.confirmed);
	});

	// WHEN Bob asks for a channel to Alice and then cancels his request. THEN his deposit is
	// held, and given back.
	hrmp_round_trip(&mut rc, &mut ct, bob, open_channel(alice));
	ct.execute_with(|| {
		assert_eq!(held_for_channels(bob), bob_held + 2 * price);
		assert_eq!(deposit_on_coretime(bob, alice, DepositSide::Sender), Some(price));
	});
	let open_requests = rc.execute_with(|| {
		assert!(hrmp::HrmpOpenChannelRequests::<Rc>::contains_key(channel_id(bob, alice)));
		hrmp::HrmpOpenChannelRequestsList::<Rc>::decode_len().unwrap_or_default() as u32
	});
	let cancel = hrmp::Call::<Rc>::hrmp_cancel_open_request {
		channel_id: channel_id(bob, alice),
		open_requests,
	};
	hrmp_round_trip(&mut rc, &mut ct, bob, cancel.into());
	rc.execute_with(|| {
		assert!(!hrmp::HrmpOpenChannelRequests::<Rc>::contains_key(channel_id(bob, alice)));
	});
	ct.execute_with(|| {
		assert_eq!(held_for_channels(bob), bob_held + price);
		assert_eq!(deposit_on_coretime(bob, alice, DepositSide::Sender), None);
	});

	// GIVEN a channel now costs more than Bob has.
	// WHEN he asks for one again. THEN the Coretime chain refuses the deposit, and the relay
	// chain records nothing.
	rc.execute_with(|| {
		ActiveConfig::<Rc>::mutate(|config| config.hrmp_sender_deposit = u128::MAX / 2);
	});
	hrmp_round_trip(&mut rc, &mut ct, bob, open_channel(alice));
	rc.execute_with(|| {
		assert_eq!(pallet_hrmp_relay::PendingRequests::<Rc>::iter().count(), 0);
		assert!(!hrmp::HrmpOpenChannelRequests::<Rc>::contains_key(channel_id(bob, alice)));
		let refused = hrmp::Event::<Rc>::DepositRefused {
			channel_id: channel_id(bob, alice),
			error: hrmp::deposits::DepositError::InsufficientFunds,
		};
		frame_system::Pallet::<Rc>::assert_has_event(refused.into());
	});
	ct.execute_with(|| {
		assert_eq!(held_for_channels(bob), bob_held + price);
		assert_eq!(deposit_on_coretime(bob, alice, DepositSide::Sender), None);
	});
}
