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
	traits::{fungible::Mutate, Get, OnInitialize},
};
use network::constants::{system_parachain, time::MINUTES};
use pallet_message_queue::Event::{Processed, ProcessingFailed};
use pallet_rc2_migrator::{
	BlockLimits, MigratedBalances, MigrationStage as RcStage, RcMigratedBalance, RcMigrationStage,
};
use runtime_parachains::configuration::ActiveConfig;
use sp_io::TestExternalities;
use sp_runtime::AccountId32;
use xcm::{latest::prelude::*, VersionedAssetId, VersionedAssets, VersionedLocation, VersionedXcm};
use xcm_executor::{traits::ConvertLocation, XcmExecutor};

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

/// A payout to a location Asset Hub cannot resolve to an account fails the message it is in, with
/// every other payout in it. So Asset Hub must have an account for every kind of beneficiary the
/// relay chain pays a legacy asset trap to.
#[test]
fn asset_hub_has_an_account_for_every_beneficiary_the_relay_chain_pays() {
	// On a network of its own, which Asset Hub's account conversion would not take as it is.
	let account =
		Junction::AccountId32 { network: Some(NetworkId::Ethereum { chain_id: 1 }), id: [1; 32] };
	let para = Parachain(3999);
	TestExternalities::default().execute_with(|| {
		for claimer in [
			Location::new(0, [account]),
			Location::new(0, [Parachain(AssetHubPara::PARA_ID), account]),
			Location::new(0, [para]),
			Location::new(0, [para, PalletInstance(50)]),
			Location::new(0, [para, account]),
			Location::new(0, [para, AccountKey20 { network: None, key: [2; 20] }]),
			Location::new(0, [para, Plurality { id: BodyId::Index(3), part: BodyPart::Voice }]),
			Location::new(0, [para, Plurality { id: BodyId::Treasury, part: BodyPart::Voice }]),
		] {
			let beneficiary =
				pallet_rc2_migrator::ah_beneficiary(&claimer.clone().into(), AssetHubPara::PARA_ID)
					.unwrap_or_else(|| panic!("the relay chain pays {claimer:?}"));
			assert!(
				network::ah::xcm_config::LocationToAccountId::convert_location(&beneficiary)
					.is_some(),
				"Asset Hub has no account for {beneficiary:?}"
			);
		}
	});
}

/// A held asset trap of the relay chain becomes one of Asset Hub's. The message the relay chain
/// sends for it has Asset Hub's own `pallet-xcm` trap the amount for the same claimer, whether or
/// not Asset Hub has an account for that claimer, and an account claims its own there.
///
/// Runs on fresh state of both chains, with no snapshot.
#[test]
fn a_held_trap_moves_from_the_relay_chain_to_asset_hub_for_its_claimer() {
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

	// GIVEN the relay chain's `pallet-xcm` holds a trap for an account, and one for a location
	// inside a parachain.
	let messages = TestExternalities::default().execute_with(|| {
		assert_ok!(pallet_xcm::Pallet::<Rc>::force_default_xcm_version(
			network::relay::RuntimeOrigin::root(),
			Some(XCM_VERSION),
		));
		ActiveConfig::<Rc>::mutate(|config| config.max_downward_message_size = 51_200);
		runtime_parachains::dmp::Pallet::<Rc>::make_parachain_reachable(AssetHubPara::PARA_ID);
		let trap_account = <Rc as pallet_rc2_migrator::Config>::AssetTrapAccount::get();
		let ed = <Rc as pallet_balances::Config>::ExistentialDeposit::get();
		assert_ok!(pallet_balances::Pallet::<Rc>::mint_into(&trap_account, ed + 4 * units));
		for (claimer, amount) in
			[(account.clone(), 3 * units), (Location::new(0, inside_a_para), units)]
		{
			pallet_xcm::HeldAssetTraps::<Rc>::insert(
				VersionedLocation::from(claimer),
				VersionedAssetId::from(AssetId(Location::here())),
				amount,
			);
		}

		// WHEN the asset trap stage runs, past the legacy traps the runtime lists.
		RcMigratedBalance::<Rc>::put(MigratedBalances {
			kept: pallet_balances::TotalIssuance::<Rc>::get(),
			..Default::default()
		});
		RcMigrationStage::<Rc>::put(RcStage::PayAssetTraps { next: u32::MAX });
		pallet_rc2_migrator::Pallet::<Rc>::on_initialize(1);
		assert_eq!(rc_stage(), RcStage::Sweep);
		assert_eq!(pallet_xcm::HeldAssetTraps::<Rc>::iter().count(), 0);
		take_dmp(AssetHubPara::PARA_ID.into())
	});
	assert_eq!(messages.len(), 2, "one message per held trap");

	TestExternalities::default().execute_with(|| {
		// GIVEN Asset Hub's trap account, set up the way the `pallet-xcm` migration does, and its
		// checking account, which pays out what the relay chain teleports in.
		let trap_account = pallet_xcm::Pallet::<Ah>::trap_account().expect("the location converts");
		let ed = <Ah as pallet_balances::Config>::ExistentialDeposit::get();
		assert_ok!(pallet_balances::Pallet::<Ah>::mint_into(&trap_account, ed));
		let checking = pallet_xcm::Pallet::<Ah>::check_account();
		assert_ok!(pallet_balances::Pallet::<Ah>::mint_into(&checking, ed + 4 * units));
		let balance = |who: &AccountId32| frame_system::Account::<Ah>::get(who).data.free;
		let held = |claimer: &Location| {
			pallet_xcm::HeldAssetTraps::<Ah>::get(
				VersionedLocation::from(claimer.clone()),
				VersionedAssetId::from(AssetId(Location::parent())),
			)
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

		// THEN its `pallet-xcm` holds both in its trap account, each on record for its claimer as
		// Asset Hub names it.
		assert_eq!(balance(&trap_account), ed + 4 * units);
		assert_eq!(balance(&checking), ed);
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
		assert_eq!(balance(&trap_account), ed + units);
	});
}

/// The relay chain pays to a fallback any asset trap worth less than Asset Hub's existential
/// deposit, so its copy of that deposit must be Asset Hub's.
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
