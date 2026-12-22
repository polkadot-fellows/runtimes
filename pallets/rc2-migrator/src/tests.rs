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

use crate::{
	mock::*, xcm_config::NothingOnceDataMigrationStarts, AssetTrap, AssetTraps, BlockLimits,
	CtMigratorCall, CtRuntimeCall, DenySignedOnceMigrationStarts, Error, Event, HeldAssetTraps,
	Limits, Manager, MaxTiCorrection, MigratedBalances, MigrationPhase, Paused, RcMigratedBalance,
	RcMigrationStage,
};
use codec::{Encode, MaxEncodedLen};
use frame_support::{
	assert_noop, assert_ok,
	dispatch::{GetDispatchInfo, Pays},
	hypothetically,
	traits::{ContainsPair, Everything, GetCallName, UnfilteredDispatchable},
};
use migrator_types::{
	PortableAccount, PortableHold, PortableHoldReason, PortableProxy, PortableProxyDelegate,
	PortableProxyType,
};
use runtime_parachains::configuration;
use sp_core::H256;
use sp_runtime::{
	traits::{Dispatchable, TransactionExtension, TxBaseImplication},
	transaction_validity::{InvalidTransaction, TransactionSource, TransactionValidityError},
	DispatchError::BadOrigin,
};
use xcm::{prelude::*, IdentifyVersion};

fn stage() -> Stage {
	RcMigrationStage::<Test>::get()
}

/// Put the machine at `stage` directly.
fn set_stage(stage: Stage) {
	RcMigrationStage::<Test>::put(stage);
}

/// The data stages in the order the machine walks them, between the warm-up and the cool-off.
fn data_stages() -> Vec<Stage> {
	vec![
		Stage::AccountsInit,
		Stage::AccountsOngoing { last_key: None },
		Stage::AccountsDone,
		Stage::ProxyInit,
		Stage::ProxyOngoing,
		Stage::ProxyDone,
		Stage::RegistrarInit,
		Stage::RegistrarOngoing { last_key: None },
		Stage::RegistrarDone,
		Stage::HrmpInit,
		Stage::HrmpOngoing { last_key: None },
		Stage::HrmpDone,
		Stage::PayAssetTraps { next: 0 },
		Stage::Sweep,
		Stage::SweepDust { last_key: None },
		Stage::TiCorrection,
	]
}

/// Every stage, in the order the machine walks them.
fn all_stages() -> Vec<Stage> {
	[
		Stage::Pending,
		Stage::Scheduled { start: 10 },
		Stage::WaitingForCt,
		Stage::WarmUp { end_at: 10 },
	]
	.into_iter()
	.chain(data_stages())
	.chain([
		Stage::CoolOff { end_at: 10 },
		Stage::ReapManager { retries: 0 },
		Stage::SendEndLockdown,
		Stage::MigrationDone,
	])
	.collect()
}

/// Blocks from the end of the warm-up to the opening of the cool-off: one per data stage.
fn data_stage_blocks() -> u64 {
	data_stages().len() as u64
}

/// The stage transitions emitted so far, oldest first.
fn transitions() -> Vec<(Stage, Stage)> {
	System::events()
		.into_iter()
		.filter_map(|record| match record.event {
			RuntimeEvent::Rc2Migrator(Event::StageTransition { old, new }) => Some((old, new)),
			_ => None,
		})
		.collect()
}

#[test]
fn a_pending_migration_does_nothing_at_all() {
	// GIVEN a runtime that has never scheduled a migration.
	new_test_ext().execute_with(|| {
		assert_stage(Stage::Pending);

		// WHEN blocks pass.
		run_blocks(20);

		// THEN the machine has not moved, nothing was sent, and no event was emitted.
		assert_stage(Stage::Pending);
		assert_eq!(sent().len(), 0);
		assert_eq!(transitions(), vec![]);
	});
}

#[test]
fn the_admin_origin_or_the_manager_schedules_and_only_into_the_future() {
	new_test_ext().execute_with(|| {
		// WHEN a signed account with no appointment tries to schedule. THEN it is refused.
		assert_noop!(
			Rc2Migrator::schedule_migration(
				RuntimeOrigin::signed(ALICE),
				10,
				WARM_UP,
				COOL_OFF,
				MAX_TI_CORRECTION
			),
			BadOrigin
		);
		// Being the Coretime chain confers no scheduling power either.
		assert_noop!(
			Rc2Migrator::schedule_migration(
				RuntimeOrigin::signed(CORETIME),
				10,
				WARM_UP,
				COOL_OFF,
				MAX_TI_CORRECTION
			),
			BadOrigin
		);

		// WHEN root schedules the present moment or earlier. THEN it is refused: a start already
		// past would begin the migration on the very next block.
		let now = now_ms();
		assert_noop!(
			Rc2Migrator::schedule_migration(
				RuntimeOrigin::root(),
				now,
				WARM_UP,
				COOL_OFF,
				MAX_TI_CORRECTION
			),
			Error::<Test>::StartInPast
		);
		assert_noop!(
			Rc2Migrator::schedule_migration(
				RuntimeOrigin::root(),
				now - 1,
				WARM_UP,
				COOL_OFF,
				MAX_TI_CORRECTION
			),
			Error::<Test>::StartInPast
		);

		// WHEN root schedules a future moment. THEN the machine is armed.
		let start = now + 5 * BLOCK_TIME_MS;
		assert_ok!(Rc2Migrator::schedule_migration(
			RuntimeOrigin::root(),
			start,
			WARM_UP,
			COOL_OFF,
			MAX_TI_CORRECTION
		));
		assert_stage(Stage::Scheduled { start });
		assert_eq!(MaxTiCorrection::<Test>::get(), MAX_TI_CORRECTION);

		// WHEN root schedules again. THEN it is refused, so a second governance call cannot
		// silently move a start date that is already committed.
		assert_noop!(
			Rc2Migrator::schedule_migration(
				RuntimeOrigin::root(),
				start + BLOCK_TIME_MS,
				WARM_UP,
				COOL_OFF,
				MAX_TI_CORRECTION
			),
			Error::<Test>::AlreadyScheduled
		);

		// GIVEN the machine pending again and Alice appointed manager.
		assert_ok!(Rc2Migrator::cancel_migration(RuntimeOrigin::root()));
		assert_stage(Stage::Pending);
		assert_ok!(Rc2Migrator::set_manager(RuntimeOrigin::root(), Some(ALICE)));

		// WHEN the manager schedules the present moment. THEN it is refused like it is for root.
		assert_noop!(
			Rc2Migrator::schedule_migration(
				RuntimeOrigin::signed(ALICE),
				now,
				WARM_UP,
				COOL_OFF,
				MAX_TI_CORRECTION
			)
			.map_err(|e| e.error),
			Error::<Test>::StartInPast
		);

		// WHEN the manager schedules a future moment. THEN the machine is armed: the manager has
		// the same scheduling power as the admin origin.
		assert_ok!(Rc2Migrator::schedule_migration(
			RuntimeOrigin::signed(ALICE),
			start,
			WARM_UP,
			COOL_OFF,
			MAX_TI_CORRECTION
		));
		assert_stage(Stage::Scheduled { start });
	});
}

#[test]
fn the_manager_drives_the_migration_but_cannot_appoint_one() {
	new_test_ext().execute_with(|| {
		// WHEN a signed account appoints itself. THEN it is refused.
		assert_noop!(
			Rc2Migrator::set_manager(RuntimeOrigin::signed(ALICE), Some(ALICE)),
			BadOrigin
		);

		// GIVEN Alice appointed manager by the admin origin.
		assert_ok!(Rc2Migrator::set_manager(RuntimeOrigin::signed(ADMIN), Some(ALICE)));
		assert_eq!(Manager::<Test>::get(), Some(ALICE));
		System::assert_last_event(Event::ManagerSet { old: None, new: Some(ALICE) }.into());

		// WHEN the manager schedules and cancels. THEN both are accepted.
		let start = now_ms() + 5 * BLOCK_TIME_MS;
		assert_ok!(Rc2Migrator::schedule_migration(
			RuntimeOrigin::signed(ALICE),
			start,
			WARM_UP,
			COOL_OFF,
			MAX_TI_CORRECTION
		));
		assert_stage(Stage::Scheduled { start });
		assert_ok!(Rc2Migrator::cancel_migration(RuntimeOrigin::signed(ALICE)));
		assert_stage(Stage::Pending);

		// GIVEN a running machine. WHEN the manager pauses, forces and resumes. THEN all three are
		// accepted: the manager has the admin origin's powers over the machine.
		set_stage(Stage::WaitingForCt);
		assert_ok!(Rc2Migrator::pause_migration(RuntimeOrigin::signed(ALICE)));
		assert_ok!(Rc2Migrator::force_set_stage(
			RuntimeOrigin::signed(ALICE),
			Stage::WarmUp { end_at: 10 }
		));
		assert_stage(Stage::WarmUp { end_at: 10 });
		assert_ok!(Rc2Migrator::resume_migration(RuntimeOrigin::signed(ALICE)));

		// WHEN the manager appoints a manager. THEN it is refused, so the appointment stays with
		// the admin origin alone.
		assert_noop!(
			Rc2Migrator::set_manager(RuntimeOrigin::signed(ALICE), Some(CORETIME))
				.map_err(|e| e.error),
			BadOrigin
		);

		// WHEN root appoints an account that something else references. THEN it is refused: the
		// migration reaps the manager account at the end.
		frame_system::Pallet::<Test>::inc_providers(&CORETIME);
		assert_ok!(frame_system::Pallet::<Test>::inc_consumers(&CORETIME));
		assert_noop!(
			Rc2Migrator::set_manager(RuntimeOrigin::root(), Some(CORETIME)),
			Error::<Test>::AccountReferenced
		);

		// WHEN the admin origin removes the manager. THEN Alice loses the powers.
		assert_ok!(Rc2Migrator::set_manager(RuntimeOrigin::root(), None));
		assert_eq!(Manager::<Test>::get(), None);
		System::assert_last_event(Event::ManagerSet { old: Some(ALICE), new: None }.into());
		assert_noop!(Rc2Migrator::cancel_migration(RuntimeOrigin::signed(ALICE)), BadOrigin);
	});
}

#[test]
fn a_scheduled_migration_can_be_cancelled_and_scheduled_again() {
	// GIVEN a scheduled migration.
	new_test_ext().execute_with(|| {
		let start = now_ms() + 5 * BLOCK_TIME_MS;
		assert_ok!(Rc2Migrator::schedule_migration(
			RuntimeOrigin::root(),
			start,
			WARM_UP,
			COOL_OFF,
			MAX_TI_CORRECTION
		));

		// WHEN a signed account cancels. THEN it is refused.
		assert_noop!(Rc2Migrator::cancel_migration(RuntimeOrigin::signed(ALICE)), BadOrigin);
		assert_stage(Stage::Scheduled { start });

		// WHEN root cancels. THEN the machine is pending again and a new start can be set.
		assert_ok!(Rc2Migrator::cancel_migration(RuntimeOrigin::root()));
		assert_stage(Stage::Pending);
		let start = now_ms() + 2 * BLOCK_TIME_MS;
		assert_ok!(Rc2Migrator::schedule_migration(
			RuntimeOrigin::root(),
			start,
			WARM_UP,
			COOL_OFF,
			MAX_TI_CORRECTION
		));
		assert_stage(Stage::Scheduled { start });

		// WHEN the start has passed and the Coretime chain has been signalled. THEN cancelling is
		// refused: the two chains have begun a handshake that this call cannot take back.
		run_blocks(3);
		assert_stage(Stage::WaitingForCt);
		assert_noop!(
			Rc2Migrator::cancel_migration(RuntimeOrigin::root()),
			Error::<Test>::NotScheduled
		);
	});
}

#[test]
fn a_scheduled_migration_starts_once_the_clock_passes_it_and_not_before() {
	// GIVEN a migration scheduled two blocks' worth of time ahead.
	new_test_ext().execute_with(|| {
		let start = now_ms() + 2 * BLOCK_TIME_MS;
		assert_ok!(Rc2Migrator::schedule_migration(
			RuntimeOrigin::root(),
			start,
			WARM_UP,
			COOL_OFF,
			MAX_TI_CORRECTION
		));

		// WHEN the blocks before it pass. THEN nothing is sent and the stage holds: the relay
		// chain serves its users normally right up to the start.
		run_blocks(2);
		assert_stage(Stage::Scheduled { start });
		assert_eq!(sent().len(), 0);

		// WHEN a block sees a clock at or past `start`. THEN exactly one start signal goes to
		// the Coretime chain and the machine waits for the answer.
		run_blocks(1);
		assert_stage(Stage::WaitingForCt);
		assert_eq!(sent().len(), 1);
		assert_eq!(sent()[0].0, Location::new(0, [Parachain(CT_PARA_ID)]));
		assert_eq!(sent_call(0), CtRuntimeCall::CtMigrator(CtMigratorCall::StartMigration));
	});
}

#[test]
fn the_start_signal_is_the_message_the_coretime_chain_expects() {
	// GIVEN a migration whose start has just passed.
	new_test_ext().execute_with(|| {
		let start = now_ms() + BLOCK_TIME_MS;
		assert_ok!(Rc2Migrator::schedule_migration(
			RuntimeOrigin::root(),
			start,
			WARM_UP,
			COOL_OFF,
			MAX_TI_CORRECTION
		));

		// WHEN the machine sends its start signal.
		run_blocks(2);

		// THEN the message is what CT expects
		assert_eq!(
			sent(),
			vec![(
				Location::new(0, [Parachain(CT_PARA_ID)]),
				Xcm(vec![
					// unpaid execution so the Coretime chain's barrier lets it in
					UnpaidExecution { weight_limit: Unlimited, check_origin: None },
					Transact {
						// call arrives with the root origin
						origin_kind: OriginKind::Superuser,
						fallback_max_weight: None,
						call: CtRuntimeCall::CtMigrator(CtMigratorCall::StartMigration)
							.encode()
							.into(),
					},
					// so a refused call fails the message rather than vanishing
					ExpectTransactStatus(MaybeErrorCode::Success),
				]),
			)]
		);
	});
}

#[test]
fn waiting_for_coretime_never_advances_on_its_own() {
	// GIVEN a machine that has sent its start signal.
	new_test_ext().execute_with(|| {
		set_stage(Stage::WaitingForCt);

		// WHEN many blocks pass without an answer.
		run_blocks(50);

		// THEN it is still waiting. There is no timeout.
		assert_stage(Stage::WaitingForCt);
		assert_eq!(sent().len(), 0);
	});
}

#[test]
fn the_coretime_chain_or_the_operator_confirms_readiness() {
	// GIVEN a machine waiting for the Coretime chain.
	new_test_ext().execute_with(|| {
		let start = now_ms() + BLOCK_TIME_MS;
		assert_ok!(Rc2Migrator::schedule_migration(
			RuntimeOrigin::root(),
			start,
			WARM_UP,
			COOL_OFF,
			MAX_TI_CORRECTION
		));
		run_blocks(2);
		assert_stage(Stage::WaitingForCt);

		// WHEN an unrelated account confirms. THEN it is refused.
		assert_noop!(Rc2Migrator::ct_ready(RuntimeOrigin::signed(ALICE)), BadOrigin);
		assert_stage(Stage::WaitingForCt);

		// WHEN the Coretime chain confirms. THEN the machine warms up.
		let now = System::block_number();
		assert_ok!(Rc2Migrator::ct_ready(RuntimeOrigin::signed(CORETIME)));
		assert_stage(Stage::WarmUp { end_at: now + WARM_UP });

		// WHEN it confirms again, as it does after a re-run handshake. THEN nothing changes: the
		// warm-up keeps its end block and no second transition is recorded.
		let transitions_so_far = transitions().len();
		assert_ok!(Rc2Migrator::ct_ready(RuntimeOrigin::signed(CORETIME)));
		assert_stage(Stage::WarmUp { end_at: now + WARM_UP });
		assert_eq!(transitions().len(), transitions_so_far);

		// WHEN the admin origin and the manager confirm, as they may to stand in for a reply that
		// never arrived. THEN both are accepted.
		assert_ok!(Rc2Migrator::set_manager(RuntimeOrigin::root(), Some(ALICE)));
		assert_ok!(Rc2Migrator::ct_ready(RuntimeOrigin::root()));
		assert_ok!(Rc2Migrator::ct_ready(RuntimeOrigin::signed(ALICE)));
		assert_stage(Stage::WarmUp { end_at: now + WARM_UP });
		assert_eq!(transitions().len(), transitions_so_far);
	});
}

#[test]
fn readiness_outside_the_handshake_is_rejected() {
	new_test_ext().execute_with(|| {
		// WHEN the Coretime chain confirms readiness for a migration that was never started.
		// THEN it is refused, so a stray message cannot start a migration by itself.
		assert_noop!(
			Rc2Migrator::ct_ready(RuntimeOrigin::signed(CORETIME)),
			Error::<Test>::NotWaitingForCt
		);
		assert_stage(Stage::Pending);

		// GIVEN a migration that has already finished. THEN the same refusal.
		set_stage(Stage::MigrationDone);
		assert_noop!(
			Rc2Migrator::ct_ready(RuntimeOrigin::signed(CORETIME)),
			Error::<Test>::NotWaitingForCt
		);
	});
}

#[test]
fn cool_off_holds_for_its_period_and_then_finishes() {
	// GIVEN a machine in its verification window.
	new_test_ext().execute_with(|| {
		let end_at = System::block_number() + COOL_OFF;
		set_stage(Stage::CoolOff { end_at });

		// WHEN the window has not elapsed. THEN nothing happens: the window exists so the end
		// state can be inspected while the migration's filters are still engaged.
		run_blocks(COOL_OFF - 1);
		assert_stage(Stage::CoolOff { end_at });
		assert_eq!(sent().len(), 0);

		// WHEN it elapses. THEN the relay enters the manager reap stage.
		run_blocks(1);
		assert_stage(Stage::ReapManager { retries: 0 });
		assert!(sent().is_empty());

		// With no manager, only the signal remains.
		run_blocks(1);
		assert_stage(Stage::SendEndLockdown);
		assert!(sent().is_empty());
		assert!(reaped_events().is_empty());
		run_blocks(1);
		assert_stage(Stage::MigrationDone);
		assert_eq!(sent().len(), 1);
		assert_eq!(sent_call(0), CtRuntimeCall::CtMigrator(CtMigratorCall::EndLockdown));
	});
}

#[test]
fn a_failed_start_signal_leaves_the_migration_scheduled_for_a_retry() {
	// GIVEN a scheduled migration and a router that refuses everything.
	new_test_ext().execute_with(|| {
		let start = now_ms() + BLOCK_TIME_MS;
		assert_ok!(Rc2Migrator::schedule_migration(
			RuntimeOrigin::root(),
			start,
			WARM_UP,
			COOL_OFF,
			MAX_TI_CORRECTION
		));
		SendFails::set(true);

		// WHEN the start passes. THEN the machine has not advanced and nothing was sent: a lost
		// start signal must not leave the relay chain believing the handshake is open.
		run_blocks(5);
		assert_stage(Stage::Scheduled { start });
		assert_eq!(sent().len(), 0);

		// WHEN the router recovers. THEN the same step runs and the machine advances.
		SendFails::set(false);
		run_blocks(1);
		assert_stage(Stage::WaitingForCt);
		assert_eq!(sent().len(), 1);
	});
}

/// Appoint Alice as manager, record the issuance as kept, and put the machine in its cool-off.
/// Returns the block the cool-off ends at.
fn cool_off_with_manager() -> u64 {
	Manager::<Test>::put(ALICE);
	RcMigratedBalance::<Test>::put(MigratedBalances {
		kept: total_issuance(),
		..Default::default()
	});
	let end_at = System::block_number() + COOL_OFF;
	set_stage(Stage::CoolOff { end_at });
	end_at
}

/// `(who, amount)` of every `ManagerReaped` event so far.
fn reaped_events() -> Vec<(AccountId, u128)> {
	System::events()
		.into_iter()
		.filter_map(|record| match record.event {
			RuntimeEvent::Rc2Migrator(Event::ManagerReaped { who, amount }) => Some((who, amount)),
			_ => None,
		})
		.collect()
}

#[test]
fn retrying_end_lockdown_does_not_repeat_the_manager_payout() {
	new_test_ext().execute_with(|| {
		// GIVEN a manager with balance, in the cool-off.
		fund(&ALICE, 100);
		let end_at = cool_off_with_manager();

		// WHEN the cool-off has not ended. THEN the manager is left alone.
		run_blocks(COOL_OFF - 1);
		assert_stage(Stage::CoolOff { end_at });
		assert_eq!(free(&ALICE), 100);
		assert_eq!(Manager::<Test>::get(), Some(ALICE));
		assert!(sent().is_empty());

		// The manager stays funded through the cool-off.
		run_blocks(1);
		assert_stage(Stage::ReapManager { retries: 0 });
		assert!(sent().is_empty());
		assert_eq!(free(&ALICE), 100);
		assert_eq!(Manager::<Test>::get(), Some(ALICE));

		// The next block burns the manager's balance, teleports it and clears the role.
		run_blocks(1);
		assert_stage(Stage::SendEndLockdown);
		assert!(!frame_system::Account::<Test>::contains_key(&ALICE));
		assert_eq!(Manager::<Test>::get(), None);
		assert_eq!(reaped_events(), vec![(ALICE, 100)]);
		assert_eq!(total_issuance(), 0);
		assert_eq!(
			RcMigratedBalance::<Test>::get(),
			MigratedBalances { kept: 0, ah_free: 100, ..Default::default() }
		);
		assert_eq!(sent(), vec![teleport(&[(ALICE, 100)])]);

		SendFails::set(true);
		run_blocks(3);
		assert_stage(Stage::SendEndLockdown);
		assert_eq!(sent(), vec![teleport(&[(ALICE, 100)])]);
		SendFails::set(false);
		run_blocks(1);
		assert_stage(Stage::MigrationDone);
		run_blocks(1);
		assert_eq!(reaped_events(), vec![(ALICE, 100)]);
		assert_eq!(sent().len(), 2);
		assert_eq!(sent_call(1), CtRuntimeCall::CtMigrator(CtMigratorCall::EndLockdown));
	});
}

#[test]
fn a_manager_with_nothing_left_is_cleared_without_a_teleport() {
	new_test_ext().execute_with(|| {
		// GIVEN a manager with no balance, in the cool-off.
		cool_off_with_manager();

		run_blocks(COOL_OFF + 1);
		assert_stage(Stage::SendEndLockdown);
		assert_eq!(Manager::<Test>::get(), None);
		assert_eq!(reaped_events(), vec![(ALICE, 0)]);
		assert!(sent().is_empty());
		run_blocks(1);
		assert_stage(Stage::MigrationDone);
		assert_eq!(sent().len(), 1);
		assert_eq!(sent_call(0), CtRuntimeCall::CtMigrator(CtMigratorCall::EndLockdown));
	});
}

#[test]
fn a_failed_burn_can_reap_the_manager_on_retry() {
	new_test_ext().execute_with(|| {
		// GIVEN a manager with balance that another pallet references, in the cool-off.
		fund(&ALICE, 100);
		add_consumer(&ALICE);
		cool_off_with_manager();

		// The reference prevents the first burn.
		run_blocks(COOL_OFF + 1);
		assert_stage(Stage::ReapManager { retries: 1 });
		assert_eq!(free(&ALICE), 100);
		assert_eq!(Manager::<Test>::get(), Some(ALICE));
		assert_eq!(total_issuance(), 100);
		assert!(reaped_events().is_empty());
		assert!(sent().is_empty());

		// WHEN the reference is gone. THEN the next block reaps the manager.
		frame_system::Pallet::<Test>::dec_consumers(&ALICE);
		run_blocks(1);
		assert_stage(Stage::SendEndLockdown);
		assert_eq!(reaped_events(), vec![(ALICE, 100)]);
		assert_eq!(sent(), vec![teleport(&[(ALICE, 100)])]);
	});
}

#[test]
fn a_failed_send_rolls_the_reap_back_for_a_retry() {
	new_test_ext().execute_with(|| {
		fund(&ALICE, 100);
		cool_off_with_manager();
		run_blocks(COOL_OFF);
		let migrated = RcMigratedBalance::<Test>::get();
		SendFails::set(true);

		// A failed teleport rolls back the burn and schedules the last allowed retry.
		run_blocks(1);
		assert_stage(Stage::ReapManager { retries: 1 });
		System::assert_last_event(
			Event::ManagerReapRetryScheduled {
				retry: 1,
				error: Error::<Test>::XcmSendFailed.into(),
			}
			.into(),
		);
		assert_eq!(free(&ALICE), 100);
		assert_eq!(total_issuance(), 100);
		assert_eq!(Manager::<Test>::get(), Some(ALICE));
		assert_eq!(RcMigratedBalance::<Test>::get(), migrated);
		assert!(reaped_events().is_empty());
		assert!(sent().is_empty());

		// Paused blocks leave the retry available for when the router recovers.
		assert_ok!(Rc2Migrator::pause_migration(RuntimeOrigin::signed(ALICE)));
		run_blocks(3);
		assert_stage(Stage::ReapManager { retries: 1 });
		SendFails::set(false);
		assert_ok!(Rc2Migrator::resume_migration(RuntimeOrigin::signed(ALICE)));
		run_blocks(1);
		assert_stage(Stage::SendEndLockdown);
		assert_eq!(sent(), vec![teleport(&[(ALICE, 100)])]);
		assert_eq!(reaped_events(), vec![(ALICE, 100)]);
	});
}

#[test]
fn exhausting_manager_reap_retries_finishes_with_the_balance_on_the_relay() {
	for max_retries in [0, 2] {
		new_test_ext().execute_with(|| {
			MaxManagerReapRetries::set(max_retries);
			fund(&ALICE, 100);
			cool_off_with_manager();
			run_blocks(COOL_OFF);
			let migrated = RcMigratedBalance::<Test>::get();
			System::reset_events();
			SendFails::set(true);

			let error = Error::<Test>::XcmSendFailed.into();
			let mut expected_events = Vec::new();
			for retry in 1..=max_retries {
				run_blocks(1);
				assert_stage(Stage::ReapManager { retries: retry });
				assert_eq!(Manager::<Test>::get(), Some(ALICE));
				expected_events.push(Event::ManagerReapRetryScheduled { retry, error });
			}

			run_blocks(1);
			assert_stage(Stage::SendEndLockdown);
			expected_events
				.push(Event::ManagerReapRetriesExhausted { retries: max_retries, error });
			expected_events.push(Event::StageTransition {
				old: Stage::ReapManager { retries: max_retries },
				new: Stage::SendEndLockdown,
			});
			run_blocks(2);
			assert_stage(Stage::SendEndLockdown);
			assert!(sent().is_empty());
			assert_eq!(System::read_events_for_pallet::<Event<Test>>(), expected_events);
			assert_eq!(Manager::<Test>::get(), None);
			assert_eq!(free(&ALICE), 100);
			assert_eq!(total_issuance(), 100);
			assert_eq!(RcMigratedBalance::<Test>::get(), migrated);
			SendFails::set(false);
			run_blocks(1);
			assert_stage(Stage::MigrationDone);
			assert_eq!(sent().len(), 1);
			assert_eq!(sent_call(0), CtRuntimeCall::CtMigrator(CtMigratorCall::EndLockdown));
		});
	}
}

#[test]
fn force_set_stage_needs_a_pause_and_the_admins_powers() {
	// GIVEN a machine waiting on the Coretime chain, not paused.
	new_test_ext().execute_with(|| {
		set_stage(Stage::WaitingForCt);

		// WHEN root forces a stage while the machine runs. THEN it is refused: the machine is
		// moved by hand only while it is paused.
		assert_noop!(
			Rc2Migrator::force_set_stage(RuntimeOrigin::root(), Stage::MigrationDone),
			Error::<Test>::NotPaused
		);

		// GIVEN it is paused.
		assert_ok!(Rc2Migrator::pause_migration(RuntimeOrigin::root()));

		// WHEN an origin without the admin's powers forces a stage. THEN it is refused.
		assert_noop!(
			Rc2Migrator::force_set_stage(RuntimeOrigin::signed(ALICE), Stage::MigrationDone),
			BadOrigin
		);
		assert_noop!(
			Rc2Migrator::force_set_stage(RuntimeOrigin::signed(CORETIME), Stage::MigrationDone),
			BadOrigin
		);

		// WHEN root forces stages within the run. THEN it may move anywhere, including backwards,
		// and the pause holds throughout.
		for target in [
			Stage::AccountsOngoing { last_key: None },
			Stage::CoolOff { end_at: 50 },
			Stage::WarmUp { end_at: 20 },
			Stage::WaitingForCt,
		] {
			assert_ok!(Rc2Migrator::force_set_stage(RuntimeOrigin::root(), target.clone()));
			assert_stage(target);
			assert!(Paused::<Test>::get());
		}

		// WHEN it is resumed. THEN the machine continues from the forced stage and the hatch
		// closes again.
		assert_ok!(Rc2Migrator::resume_migration(RuntimeOrigin::root()));
		assert_stage(Stage::WaitingForCt);
		assert_noop!(
			Rc2Migrator::force_set_stage(RuntimeOrigin::root(), Stage::MigrationDone),
			Error::<Test>::NotPaused
		);

		// WHEN it is paused and forced out of the run, back to pending. THEN the pause goes with
		// it: nothing to resume, and a fresh schedule runs without any further step.
		assert_ok!(Rc2Migrator::pause_migration(RuntimeOrigin::root()));
		assert_ok!(Rc2Migrator::force_set_stage(RuntimeOrigin::root(), Stage::Pending));
		assert!(!Paused::<Test>::get());
		assert_noop!(
			Rc2Migrator::resume_migration(RuntimeOrigin::root()),
			Error::<Test>::NotPaused
		);
		assert_ok!(Rc2Migrator::schedule_migration(
			RuntimeOrigin::root(),
			now_ms() + BLOCK_TIME_MS,
			WARM_UP,
			COOL_OFF,
			MAX_TI_CORRECTION
		));
		run_blocks(2);
		assert_stage(Stage::WaitingForCt);
		assert_eq!(sent().len(), 1);

		// WHEN it is paused and forced to a schedule whose start has passed. THEN it starts on
		// the next block.
		assert_ok!(Rc2Migrator::pause_migration(RuntimeOrigin::root()));
		assert_ok!(Rc2Migrator::force_set_stage(
			RuntimeOrigin::root(),
			Stage::Scheduled { start: now_ms() }
		));
		assert!(!Paused::<Test>::get());
		run_blocks(1);
		assert_stage(Stage::WaitingForCt);
		assert_eq!(sent().len(), 2);

		// WHEN it is paused and forced to done. THEN the pause is gone and neither pause nor
		// resume has anything to act on.
		assert_ok!(Rc2Migrator::pause_migration(RuntimeOrigin::root()));
		assert_ok!(Rc2Migrator::force_set_stage(RuntimeOrigin::root(), Stage::MigrationDone));
		assert!(!Paused::<Test>::get());
		assert_noop!(
			Rc2Migrator::resume_migration(RuntimeOrigin::root()),
			Error::<Test>::NotPaused
		);
		assert_noop!(
			Rc2Migrator::pause_migration(RuntimeOrigin::root()),
			Error::<Test>::NotRunning
		);
	});
}

#[test]
fn a_running_migration_can_be_paused_and_resumed_where_it_stopped() {
	new_test_ext().execute_with(|| {
		let start = now_ms() + BLOCK_TIME_MS;

		// WHEN a migration that is not running is paused. THEN it is refused at every such stage:
		// nothing to halt before the start, cancel is the tool while scheduled, nothing left after.
		for not_running in [Stage::Pending, Stage::Scheduled { start }, Stage::MigrationDone] {
			set_stage(not_running);
			assert_noop!(
				Rc2Migrator::pause_migration(RuntimeOrigin::root()),
				Error::<Test>::NotRunning
			);
		}
		// WHEN a migration that is not paused is resumed. THEN it is refused.
		assert_noop!(
			Rc2Migrator::resume_migration(RuntimeOrigin::root()),
			Error::<Test>::NotPaused
		);

		// GIVEN a scheduled migration that has reached the handshake.
		set_stage(Stage::Pending);
		assert_ok!(Rc2Migrator::schedule_migration(
			RuntimeOrigin::root(),
			start,
			WARM_UP,
			COOL_OFF,
			MAX_TI_CORRECTION
		));
		run_blocks(2);
		assert_stage(Stage::WaitingForCt);
		let sent_so_far = sent().len();

		// WHEN an origin without the admin's powers pauses it. THEN it is refused.
		assert_noop!(Rc2Migrator::pause_migration(RuntimeOrigin::signed(ALICE)), BadOrigin);

		// WHEN the manager pauses it. THEN the machine halts and the stage is left where it was.
		assert_ok!(Rc2Migrator::set_manager(RuntimeOrigin::root(), Some(ALICE)));
		assert_ok!(Rc2Migrator::pause_migration(RuntimeOrigin::signed(ALICE)));
		assert!(Paused::<Test>::get());
		assert_stage(Stage::WaitingForCt);
		System::assert_last_event(Event::MigrationPaused { stage: Stage::WaitingForCt }.into());

		// WHEN the Coretime chain confirms during the pause. THEN the fact is recorded — the
		// reply is not lost — but the machine still does not move: the warm-up never counts down.
		assert_ok!(Rc2Migrator::ct_ready(RuntimeOrigin::signed(CORETIME)));
		let end_at = System::block_number() + WARM_UP;
		assert_stage(Stage::WarmUp { end_at });
		run_blocks(WARM_UP + 5);
		assert_stage(Stage::WarmUp { end_at });
		assert_eq!(sent().len(), sent_so_far);
		assert!(stage().is_ongoing());
		assert!(!stage().is_finished());

		// WHEN it is paused again. THEN that is refused.
		assert_noop!(
			Rc2Migrator::pause_migration(RuntimeOrigin::root()),
			Error::<Test>::AlreadyPaused
		);

		// WHEN the manager resumes. THEN the machine continues from where it stood: the warm-up
		// has already expired, so the very next block moves on.
		assert_ok!(Rc2Migrator::resume_migration(RuntimeOrigin::signed(ALICE)));
		assert!(!Paused::<Test>::get());
		System::assert_last_event(
			Event::MigrationResumed { stage: Stage::WarmUp { end_at } }.into(),
		);
		run_blocks(1);
		assert_stage(Stage::AccountsInit);
	});
}

#[test]
fn the_machine_runs_from_pending_to_done() {
	// GIVEN a scheduled migration and a Coretime chain that answers.
	new_test_ext().execute_with(|| {
		let start = now_ms() + BLOCK_TIME_MS;
		assert_ok!(Rc2Migrator::schedule_migration(
			RuntimeOrigin::root(),
			start,
			WARM_UP,
			COOL_OFF,
			MAX_TI_CORRECTION
		));

		// WHEN the start passes.
		run_blocks(2);
		assert_stage(Stage::WaitingForCt);

		// WHEN the Coretime chain confirms. THEN the machine warms up: both chains are locked
		// down and nothing is sent yet.
		assert_ok!(Rc2Migrator::ct_ready(RuntimeOrigin::signed(CORETIME)));
		let warm_up_end = System::block_number() + WARM_UP;
		assert_stage(Stage::WarmUp { end_at: warm_up_end });

		// WHEN the warm-up elapses. THEN the data stages run, one block each, and nothing is sent
		// because none of them carries data yet.
		run_blocks(WARM_UP);
		assert_stage(Stage::AccountsInit);
		run_blocks(data_stage_blocks());
		assert_eq!(sent().len(), 1, "no data stage may send before it is filled in");

		// THEN the verification window opens.
		let end_at = System::block_number() + COOL_OFF;
		assert_stage(Stage::CoolOff { end_at });

		// WHEN the verification window elapses.
		run_blocks(COOL_OFF);
		assert_stage(Stage::ReapManager { retries: 0 });
		run_blocks(1);
		assert_stage(Stage::SendEndLockdown);
		run_blocks(1);

		// THEN the migration is done, and the two signals it sent are the start and the
		// completion, in that order.
		assert_stage(Stage::MigrationDone);
		assert_eq!(
			(0..sent().len()).map(sent_call).collect::<Vec<_>>(),
			vec![
				CtRuntimeCall::CtMigrator(CtMigratorCall::StartMigration),
				CtRuntimeCall::CtMigrator(CtMigratorCall::EndLockdown),
			]
		);

		// THEN every stage was walked, in this order and no other.
		let mut path = vec![
			Stage::Pending,
			Stage::Scheduled { start },
			Stage::WaitingForCt,
			Stage::WarmUp { end_at: warm_up_end },
		];
		path.extend(data_stages());
		path.extend([
			Stage::CoolOff { end_at },
			Stage::ReapManager { retries: 0 },
			Stage::SendEndLockdown,
			Stage::MigrationDone,
		]);
		let expected: Vec<(Stage, Stage)> =
			path.windows(2).map(|w| (w[0].clone(), w[1].clone())).collect();
		assert_eq!(transitions(), expected);
	});
}

#[test]
fn the_scheduled_windows_are_the_ones_the_machine_holds_for() {
	// GIVEN a migration scheduled with windows shorter than the ones the other tests use.
	new_test_ext().execute_with(|| {
		let short_warm_up = WARM_UP - 2;
		let short_cool_off = COOL_OFF - 5;
		let start = now_ms() + BLOCK_TIME_MS;
		assert_ok!(Rc2Migrator::schedule_migration(
			RuntimeOrigin::root(),
			start,
			short_warm_up,
			short_cool_off,
			MAX_TI_CORRECTION
		));

		// WHEN the handshake completes. THEN the warm-up runs for the scheduled window.
		run_blocks(2);
		assert_ok!(Rc2Migrator::ct_ready(RuntimeOrigin::signed(CORETIME)));
		assert_stage(Stage::WarmUp { end_at: System::block_number() + short_warm_up });

		// WHEN it and the data stages elapse. THEN the cool-off runs for the scheduled window too.
		run_blocks(short_warm_up + data_stage_blocks());
		assert_stage(Stage::CoolOff { end_at: System::block_number() + short_cool_off });

		// WHEN it elapses. THEN the machine can reap the manager.
		run_blocks(short_cool_off);
		assert_stage(Stage::ReapManager { retries: 0 });
		run_blocks(1);
		assert_stage(Stage::SendEndLockdown);
	});
}

#[test]
fn the_warm_up_holds_for_its_period_and_can_be_halted() {
	// GIVEN a machine the Coretime chain has just confirmed.
	new_test_ext().execute_with(|| {
		let start = now_ms() + BLOCK_TIME_MS;
		assert_ok!(Rc2Migrator::schedule_migration(
			RuntimeOrigin::root(),
			start,
			WARM_UP,
			COOL_OFF,
			MAX_TI_CORRECTION
		));
		run_blocks(2);
		assert_ok!(Rc2Migrator::ct_ready(RuntimeOrigin::signed(CORETIME)));
		let end_at = System::block_number() + WARM_UP;
		let sent_so_far = sent().len();

		// WHEN the blocks before the warm-up ends pass. THEN the stage holds and nothing is sent:
		// the window exists so the queues drain before any data moves.
		run_blocks(WARM_UP - 1);
		assert_stage(Stage::WarmUp { end_at });
		assert_eq!(sent().len(), sent_so_far);

		// WHEN an operator halts inside the window. THEN the machine stops there, having sent
		// nothing.
		assert_ok!(Rc2Migrator::pause_migration(RuntimeOrigin::root()));
		run_blocks(WARM_UP);
		assert_stage(Stage::WarmUp { end_at });
		assert_eq!(sent().len(), sent_so_far);
	});
}

#[test]
fn the_stage_predicates_say_what_their_consumers_need() {
	fn expected(stage: &Stage) -> MigrationPhase {
		// Exhaustive
		match stage {
			Stage::Pending | Stage::Scheduled { .. } => MigrationPhase::NotStarted,
			Stage::WaitingForCt | Stage::WarmUp { .. } => MigrationPhase::WarmUp,
			Stage::AccountsInit |
			Stage::AccountsOngoing { .. } |
			Stage::AccountsDone |
			Stage::ProxyInit |
			Stage::ProxyOngoing |
			Stage::ProxyDone |
			Stage::RegistrarInit |
			Stage::RegistrarOngoing { .. } |
			Stage::RegistrarDone |
			Stage::HrmpInit |
			Stage::HrmpOngoing { .. } |
			Stage::HrmpDone |
			Stage::PayAssetTraps { .. } |
			Stage::Sweep |
			Stage::SweepDust { .. } |
			Stage::TiCorrection |
			Stage::CoolOff { .. } |
			Stage::ReapManager { .. } |
			Stage::SendEndLockdown => MigrationPhase::DataMigration,
			Stage::MigrationDone => MigrationPhase::Done,
		}
	}

	let cases = [
		Stage::Pending,
		Stage::Scheduled { start: 10 },
		Stage::WaitingForCt,
		Stage::WarmUp { end_at: 10 },
		Stage::AccountsInit,
		Stage::AccountsOngoing { last_key: None },
		Stage::AccountsDone,
		Stage::ProxyInit,
		Stage::ProxyOngoing,
		Stage::ProxyDone,
		Stage::RegistrarInit,
		Stage::RegistrarOngoing { last_key: None },
		Stage::RegistrarDone,
		Stage::HrmpInit,
		Stage::HrmpOngoing { last_key: None },
		Stage::HrmpDone,
		Stage::PayAssetTraps { next: 0 },
		Stage::Sweep,
		Stage::SweepDust { last_key: None },
		Stage::TiCorrection,
		Stage::CoolOff { end_at: 10 },
		Stage::ReapManager { retries: 0 },
		Stage::SendEndLockdown,
		Stage::MigrationDone,
	];

	for stage in cases {
		let phase = expected(&stage);
		assert_eq!(stage.phase(), phase, "phase for {stage:?}");
		// What each phase means to the call filter, the barrier and the teleport filter. What
		// closed stays closed after the end.
		let (ongoing, started, data, finished) = match phase {
			MigrationPhase::NotStarted => (false, false, false, false),
			MigrationPhase::WarmUp => (true, true, false, false),
			MigrationPhase::DataMigration => (true, true, true, false),
			MigrationPhase::Done => (false, true, true, true),
		};
		assert_eq!(stage.is_ongoing(), ongoing, "is_ongoing for {stage:?}");
		assert_eq!(stage.has_started(), started, "has_started for {stage:?}");
		assert_eq!(stage.data_migration_started(), data, "data_migration_started for {stage:?}");
		assert_eq!(stage.is_finished(), finished, "is_finished for {stage:?}");
	}
}

#[test]
fn each_stage_allows_only_its_own_call_set() {
	new_test_ext().execute_with(|| {
		for stage in all_stages() {
			let allowed = match stage {
				Stage::Pending | Stage::Scheduled { .. } => PRE_MIGRATION,
				Stage::WaitingForCt |
				Stage::WarmUp { .. } |
				Stage::AccountsInit |
				Stage::AccountsOngoing { .. } |
				Stage::AccountsDone |
				Stage::ProxyInit |
				Stage::ProxyOngoing |
				Stage::ProxyDone |
				Stage::RegistrarInit |
				Stage::RegistrarOngoing { .. } |
				Stage::RegistrarDone |
				Stage::HrmpInit |
				Stage::HrmpOngoing { .. } |
				Stage::HrmpDone |
				Stage::PayAssetTraps { .. } |
				Stage::Sweep |
				Stage::SweepDust { .. } |
				Stage::TiCorrection |
				Stage::CoolOff { .. } |
				Stage::ReapManager { .. } |
				Stage::SendEndLockdown => INTRA_MIGRATION,
				Stage::MigrationDone => POST_MIGRATION,
			};

			// GIVEN the machine at `stage`.
			set_stage(stage.clone());

			// THEN only the remark of that stage's call set passes.
			for tag in [PRE_MIGRATION, INTRA_MIGRATION, POST_MIGRATION] {
				let origin = RuntimeOrigin::signed(ALICE);
				if tag == allowed {
					assert_ok!(tagged_remark(tag).dispatch(origin));
				} else {
					assert_noop!(
						tagged_remark(tag).dispatch(origin).map_err(|e| e.error),
						frame_system::Error::<Test>::CallFiltered
					);
				}
			}
		}
	});
}

#[test]
fn teleport_trust_ends_when_the_data_migration_starts() {
	new_test_ext().execute_with(|| {
		let asset: Asset = (Here, 1u128).into();
		let origin = Location::new(0, [Parachain(CT_PARA_ID)]);
		for stage in all_stages() {
			// GIVEN the machine at `stage`.
			set_stage(stage.clone());

			// THEN the inner filter's answer stands until data moves, and nothing is trusted after.
			assert_eq!(
				NothingOnceDataMigrationStarts::<Test, Everything>::contains(&asset, &origin),
				!stage.data_migration_started(),
				"at {stage:?}"
			);
		}
	});
}

/// What [`DenySignedOnceMigrationStarts`] says about `call` sent from `origin`.
fn validate_tx(origin: RuntimeOrigin, call: &RuntimeCall) -> Result<(), TransactionValidityError> {
	DenySignedOnceMigrationStarts::<Test>::new()
		.validate(
			origin,
			call,
			&call.get_dispatch_info(),
			0,
			(),
			&TxBaseImplication(call),
			TransactionSource::External,
		)
		.map(|_| ())
}

#[test]
fn signed_transactions_are_refused_once_the_migration_starts() {
	new_test_ext().execute_with(|| {
		// A call the call filter lets through during the migration, and a migrator call.
		let remark = tagged_remark(INTRA_MIGRATION);
		let migrator_call = RuntimeCall::Rc2Migrator(crate::Call::pause_migration {});
		for stage in all_stages() {
			// GIVEN the machine at `stage`.
			set_stage(stage.clone());

			// THEN a signed account's transaction is valid only before the start, whatever it
			// calls.
			let expected =
				if stage.has_started() { Err(InvalidTransaction::Call.into()) } else { Ok(()) };
			for call in [&remark, &migrator_call] {
				assert_eq!(
					validate_tx(RuntimeOrigin::signed(ALICE), call),
					expected,
					"{call:?} at {stage:?}"
				);
			}

			// THEN an unsigned transaction passes.
			assert_ok!(validate_tx(RuntimeOrigin::none(), &remark));
		}
	});
}

#[test]
fn the_manager_and_the_admin_origin_still_send_migrator_calls() {
	new_test_ext().execute_with(|| {
		// GIVEN Bob is the manager. The mock's admin origin is a signed account too.
		Manager::<Test>::put(BOB);

		let remark = tagged_remark(INTRA_MIGRATION);
		let migrator_call = RuntimeCall::Rc2Migrator(crate::Call::pause_migration {});
		for stage in all_stages() {
			// GIVEN the machine at `stage`.
			set_stage(stage.clone());

			for who in [BOB, ADMIN] {
				// THEN their migrator calls are valid at every stage.
				assert_ok!(validate_tx(RuntimeOrigin::signed(who.clone()), &migrator_call));
				// THEN their other calls are refused from the start, like anyone's.
				assert_eq!(
					validate_tx(RuntimeOrigin::signed(who.clone()), &remark).is_ok(),
					!stage.has_started(),
					"{who:?} at {stage:?}"
				);
			}
		}
	});
}

/// One of each call of this pallet.
fn every_migrator_call() -> Vec<crate::Call<Test>> {
	vec![
		crate::Call::schedule_migration {
			start: now_ms() + BLOCK_TIME_MS,
			warm_up: WARM_UP,
			cool_off: COOL_OFF,
			max_ti_correction: MAX_TI_CORRECTION,
		},
		crate::Call::force_set_stage { stage: Stage::WarmUp { end_at: 10 } },
		crate::Call::ct_ready {},
		crate::Call::cancel_migration {},
		crate::Call::set_manager { new: None },
		crate::Call::pause_migration {},
		crate::Call::resume_migration {},
		crate::Call::set_limits { limits: Limits::<Test>::get() },
		crate::Call::set_max_ti_correction { max: MAX_TI_CORRECTION },
	]
}

#[test]
fn the_manager_pays_no_fee_whether_its_call_succeeds_or_fails() {
	new_test_ext().execute_with(|| {
		// GIVEN Bob is the manager and the machine waits for the Coretime chain.
		Manager::<Test>::put(BOB);
		set_stage(Stage::WaitingForCt);

		let calls = every_migrator_call();
		let names: Vec<_> = calls.iter().map(|call| call.get_call_name()).collect();
		assert_eq!(names, crate::Call::<Test>::get_call_names(), "a call is missing");

		let mut manager_succeeded = vec![];
		for call in calls {
			for who in [BOB, ADMIN, ALICE] {
				// WHEN `who` sends `call`.
				let result = hypothetically!(call
					.clone()
					.dispatch_bypass_filter(RuntimeOrigin::signed(who.clone())));
				let pays = match &result {
					Ok(info) => info.pays_fee,
					Err(e) => e.post_info.pays_fee,
				};

				// THEN the manager pays no fee, and anyone else pays.
				let expected = if who == BOB { Pays::No } else { Pays::Yes };
				assert_eq!(pays, expected, "{call:?} from {who:?}");
				if who == BOB {
					manager_succeeded.push(result.is_ok());
				}
			}
		}

		// The manager's calls above include ones that succeed and ones that fail.
		assert!(manager_succeeded.contains(&true) && manager_succeeded.contains(&false));
	});
}

/// The legacy asset trap payouts so far, oldest first: the trap, how many times it was made, who
/// is paid, and how much.
fn paid_events() -> Vec<(AssetTrap, u32, Location, u128)> {
	System::events()
		.into_iter()
		.filter_map(|record| match record.event {
			RuntimeEvent::Rc2Migrator(Event::AssetTrapPaid {
				trap,
				count,
				beneficiary,
				amount,
			}) => Some((trap, count, beneficiary, amount)),
			_ => None,
		})
		.collect()
}

/// The held asset traps moved to Asset Hub so far, oldest first: the claimer, the claimer as Asset
/// Hub names it, and how much.
fn held_moved_events() -> Vec<(Location, Location, u128)> {
	System::events()
		.into_iter()
		.filter_map(|record| match record.event {
			RuntimeEvent::Rc2Migrator(Event::HeldAssetTrapMoved {
				claimer,
				ah_claimer,
				amount,
			}) => Some((claimer.try_into().expect("claimer converts"), ah_claimer, amount)),
			_ => None,
		})
		.collect()
}

/// The held asset traps removed without moving so far, sorted: the claimer, whether the trap
/// holds the native token, and the amount.
fn held_not_moved_events() -> Vec<(Location, bool, u128)> {
	let mut events: Vec<(Location, bool, u128)> = System::events()
		.into_iter()
		.filter_map(|record| match record.event {
			RuntimeEvent::Rc2Migrator(Event::HeldAssetTrapNotMoved { claimer, native, amount }) =>
				Some((claimer.try_into().expect("claimer converts"), native, amount)),
			_ => None,
		})
		.collect();
	events.sort_by_key(|event| event.encode());
	events
}

/// The claimer and amount of a message that has Asset Hub trap what it teleports in, `None` for
/// any other message.
fn as_ah_trap(message: &[Instruction<()>]) -> Option<(Location, u128)> {
	let [UnpaidExecution { weight_limit: Unlimited, check_origin: None }, SetHints { hints }, ReceiveTeleportedAsset(assets)] =
		message
	else {
		return None;
	};
	let [AssetClaimer { location }] = hints.as_slice() else {
		panic!("not one claimer: {hints:?}");
	};
	let [Asset { id, fun: Fungible(amount) }] = assets.inner().as_slice() else {
		panic!("not one fungible asset: {assets:?}");
	};
	assert_eq!(*id, AssetId(Location::parent()));
	Some((location.clone(), *amount))
}

/// What Asset Hub was sent to trap so far, sorted: the claimer, as Asset Hub names it, and the
/// amount. Each is a message that teleports the amount in and deposits it nowhere.
fn ah_traps() -> Vec<(Location, u128)> {
	let mut traps: Vec<_> = sent()
		.iter()
		.filter_map(|(dest, Xcm(message))| {
			assert_eq!(*dest, ah_dest());
			as_ah_trap(message)
		})
		.collect();
	traps.sort_by_key(|trap| trap.encode());
	traps
}

/// The deposits of every other message sent to Asset Hub so far, sorted, after checking that
/// each teleports in exactly what it deposits.
fn ah_deposits() -> Vec<(Location, u128)> {
	let mut deposits = Vec::new();
	for (dest, Xcm(message)) in sent() {
		assert_eq!(dest, ah_dest());
		if as_ah_trap(&message).is_some() {
			continue;
		}
		let [UnpaidExecution { weight_limit: Unlimited, check_origin: None }, ReceiveTeleportedAsset(total), rest @ ..] =
			message.as_slice()
		else {
			panic!("not a teleport: {message:?}");
		};
		let mut sum = 0;
		for instruction in rest {
			let DepositAsset { assets: AssetFilter::Definite(assets), beneficiary } = instruction
			else {
				panic!("not a deposit: {instruction:?}");
			};
			let [Asset { id, fun: Fungible(amount) }] = assets.inner().as_slice() else {
				panic!("not one fungible asset: {assets:?}");
			};
			assert_eq!(*id, AssetId(Location::parent()));
			sum += amount;
			deposits.push((beneficiary.clone(), *amount));
		}
		assert_eq!(*total, (Location::parent(), sum).into());
	}
	deposits.sort_by_key(|deposit| deposit.encode());
	deposits
}

/// List each of `traps` in the runtime and make it `count` times in `pallet-xcm`, then put the
/// machine at the payout, with the ledger the accounts stage seeds. Returns the keys `pallet-xcm`
/// keeps the traps under.
///
/// A test makes its held traps before this, so that the ledger counts what the trap account holds.
fn at_payout(traps: &[(AssetTrap, u32)]) -> Vec<H256> {
	fund(&ADMIN, 1_000);
	let keys = traps
		.iter()
		.map(|(trap, count)| {
			list_trap(trap);
			make_trap(trap, *count)
		})
		.collect();
	RcMigratedBalance::<Test>::put(MigratedBalances {
		kept: total_issuance(),
		..Default::default()
	});
	set_stage(Stage::PayAssetTraps { next: 0 });
	keys
}

/// What the trap account holds.
fn trap_account_balance() -> u128 {
	Balances::free_balance(trap_account())
}

#[test]
fn a_listed_trap_is_paid_for_every_time_it_was_made_and_leaves_pallet_xcm() {
	new_test_ext().execute_with(|| {
		// GIVEN the same assets trapped three times for one claimer, and listed once.
		let trap = native_trap(Parachain(2000), 10);
		let keys = at_payout(&[(trap.clone(), 3)]);

		// WHEN the payout runs, with nobody handing anything over.
		run_blocks(1);

		// THEN `pallet-xcm` no longer holds the trap, and the claimer is paid all three.
		let claimer = Location::new(1, [Parachain(2000)]);
		assert!(!AssetTraps::contains_key(keys[0]));
		assert_eq!(paid_events(), vec![(trap, 3, claimer.clone(), 30)]);
		assert_eq!(ah_deposits(), vec![(claimer, 30)]);
		assert_stage(Stage::Sweep);
	});
}

#[test]
fn only_the_listed_traps_pallet_xcm_still_holds_are_paid() {
	new_test_ext().execute_with(|| {
		// GIVEN a listed trap, a listed trap that was claimed since the list was made, and a trap
		// the runtime does not list.
		let held = native_trap(Parachain(2000), 10);
		let claimed = native_trap(Parachain(2001), 10);
		let unlisted = native_trap(Parachain(2002), 10);
		at_payout(&[(held.clone(), 1)]);
		list_trap(&claimed);
		let unlisted_key = make_trap(&unlisted, 1);

		// WHEN the payout runs.
		run_blocks(1);

		// THEN only the first is paid. The unlisted trap stays in `pallet-xcm`, and the machine
		// moves on all the same.
		let claimer = Location::new(1, [Parachain(2000)]);
		assert_eq!(paid_events(), vec![(held, 1, claimer.clone(), 10)]);
		assert_eq!(ah_deposits(), vec![(claimer, 10)]);
		assert_eq!(AssetTraps::iter().collect::<Vec<_>>(), vec![(unlisted_key, 1)]);
		assert_stage(Stage::Sweep);
	});
}

#[test]
fn a_trap_is_found_only_with_the_assets_in_the_version_they_were_trapped_in() {
	new_test_ext().execute_with(|| {
		// GIVEN assets trapped while XCM v4 was current, listed in the current version.
		let current = native_trap(Parachain(2000), 10);
		let v4 = AssetTrap::native(Parachain(2000).into(), 4, 10).expect("v4 is written");
		at_payout(&[]);
		let key = make_trap(&v4, 1);
		list_trap(&current);

		// WHEN the payout runs. THEN no trap matches, and nothing is paid.
		run_blocks(1);
		assert_eq!(AssetTraps::get(key), 1);
		assert!(paid_events().is_empty());
		assert_stage(Stage::Sweep);

		// WHEN they are listed in v4, as `pallet-xcm` reported them. THEN the trap is paid.
		list_trap(&v4);
		set_stage(Stage::PayAssetTraps { next: 0 });
		run_blocks(1);
		assert_eq!(AssetTraps::get(key), 0);
		assert_eq!(paid_events(), vec![(v4, 1, Location::new(1, [Parachain(2000)]), 10)]);
	});
}

#[test]
fn a_native_trap_is_written_in_the_version_it_was_made_under() {
	let claimer = Location::new(0, [Parachain(2000)]);

	// The current version is the one a trap is written in by default.
	assert_eq!(
		AssetTrap::native(claimer.clone(), XCM_VERSION, 10),
		Some(native_trap(Parachain(2000), 10))
	);

	// The older versions the XCM types still write keep their own bytes.
	for version in [3, 4] {
		let trap = AssetTrap::native(claimer.clone(), version, 10).expect("the version is written");
		assert_eq!(trap.assets.identify_version(), version);
		assert!(!trap.xcm_v1);
		assert_eq!(trap.native_amount(), Some(10));
	}

	// v1 is only marked, since the XCM types no longer write it.
	let v1 = AssetTrap::native(claimer.clone(), 1, 10).expect("v1 is marked");
	assert!(v1.xcm_v1);
	assert_eq!(v1.native_amount(), Some(10));

	// v2 kept v1's assets, so no trap is listed under it, and no other version exists.
	for version in [0, 2, XCM_VERSION + 1] {
		assert_eq!(AssetTrap::native(claimer.clone(), version, 10), None);
	}
}

#[test]
fn a_claimer_asset_hub_has_no_account_for_has_no_beneficiary_there() {
	let account = AccountId32 { network: None, id: [1; 32] };
	for claimer in [
		// This chain itself, a body of this chain, and a location above it.
		Location::here(),
		Location::new(0, [Plurality { id: BodyId::Technical, part: BodyPart::Voice }]),
		Location::new(1, [Parachain(2000)]),
		// What Asset Hub derives no account for: a location deeper than one step inside a
		// parachain, a step of a kind it does not describe, and anything but an account inside
		// Asset Hub itself.
		Location::new(0, [Parachain(2000), PalletInstance(50), GeneralIndex(7)]),
		Location::new(0, [Parachain(2000), account, account]),
		Location::new(0, [Parachain(2000), GeneralIndex(7)]),
		Location::new(0, [Parachain(AH_PARA_ID), PalletInstance(50)]),
		Location::new(0, [Parachain(AH_PARA_ID), account, account]),
		// An account here cannot have anything inside it.
		Location::new(0, [account, account]),
	] {
		assert_eq!(
			native_trap(claimer.clone(), 10).ah_beneficiary(AH_PARA_ID),
			None,
			"{claimer:?}"
		);
	}
}

#[test]
fn a_trap_of_another_token_has_no_native_amount() {
	let trap = |assets: Assets| AssetTrap {
		claimer: Location::new(0, [Parachain(2000)]).into(),
		assets: assets.into(),
		xcm_v1: false,
	};
	// Another token, alone or beside this chain's.
	assert_eq!(trap((Parent, 10).into()).native_amount(), None);
	assert_eq!(
		trap(Assets::from(vec![Asset::from((Here, 10)), Asset::from((Parent, 10))]))
			.native_amount(),
		None
	);
	assert_eq!(trap((Here, 10).into()).native_amount(), Some(10));
}

#[test]
fn parachain_claimers_are_relative_to_the_payout_chain() {
	// A sibling parachain, and what Asset Hub derives an account for inside one, go through the
	// relay.
	let on_another_network = AccountId32 { network: Some(NetworkId::Kusama), id: [1; 32] };
	for inside in [
		PalletInstance(50),
		on_another_network,
		AccountKey20 { network: None, key: [2; 20] },
		Plurality { id: BodyId::Index(3), part: BodyPart::Voice },
	] {
		let trap = native_trap(Location::new(0, [Parachain(2000), inside]), 10);
		assert_eq!(
			trap.ah_beneficiary(AH_PARA_ID),
			Some(Location::new(1, [Parachain(2000), inside]))
		);
	}
	let para = native_trap(Parachain(2000), 10);
	assert_eq!(para.ah_beneficiary(AH_PARA_ID), Some(Location::new(1, [Parachain(2000)])));

	// Asset Hub itself is `Here`, and an account on it is that account, whatever network the
	// claimer names.
	let asset_hub = native_trap(Parachain(AH_PARA_ID), 10);
	assert_eq!(asset_hub.ah_beneficiary(AH_PARA_ID), Some(Location::here()));
	let local = AccountId32 { network: None, id: [1; 32] };
	for claimer in [
		Location::new(0, [Parachain(AH_PARA_ID), on_another_network]),
		Location::new(0, [on_another_network]),
	] {
		let trap = native_trap(claimer, 10);
		assert_eq!(trap.ah_beneficiary(AH_PARA_ID), Some(Location::new(0, [local])));
	}
}

#[test]
fn dust_and_asset_hubs_own_traps_go_to_the_dust_beneficiary() {
	new_test_ext().execute_with(|| {
		// GIVEN two traps worth less than Asset Hub's existential deposit, one of them made
		// twice, one that reaches the deposit only because it was made twice, and one worth
		// exactly the deposit.
		let small = native_trap(Parachain(2000), AH_ED - 1);
		let small_twice = native_trap(Parachain(2001), 2);
		let reaches = native_trap(Parachain(2002), AH_ED - 1);
		let exact = native_trap(Parachain(2003), AH_ED);
		let asset_hub = native_trap(Parachain(AH_PARA_ID), AH_ED + 1);
		at_payout(&[
			(small.clone(), 1),
			(small_twice.clone(), 2),
			(reaches.clone(), 2),
			(exact, 1),
			(asset_hub.clone(), 3),
		]);

		// WHEN the payout runs.
		run_blocks(1);

		// THEN the two payable sibling traps go to their claimers. Asset Hub's own trap and
		// both dust payouts share one deposit to the configured beneficiary.
		let dust = Location::new(0, [AccountId32 { network: None, id: DUST_BENEFICIARY.into() }]);
		let mut claimers = vec![
			(Location::new(1, [Parachain(2002)]), 2 * (AH_ED - 1)),
			(Location::new(1, [Parachain(2003)]), AH_ED),
		];
		claimers.sort_by_key(|deposit| deposit.encode());
		assert_eq!(sent().len(), 2);
		let (_, Xcm(last)) = sent().last().cloned().unwrap();
		assert_eq!(last.len(), 3, "the fallback account receives one deposit in its own message");
		let asset_hub_amount = 3 * (AH_ED + 1);
		let fallback_total = (AH_ED - 1) + 4 + asset_hub_amount;
		let mut expected = claimers;
		expected.push((dust.clone(), fallback_total));
		expected.sort_by_key(|deposit| deposit.encode());
		assert_eq!(ah_deposits(), expected);
		assert!(paid_events().contains(&(small, 1, dust.clone(), AH_ED - 1)));
		assert!(paid_events().contains(&(small_twice, 2, dust.clone(), 4)));
		assert!(paid_events().contains(&(asset_hub, 3, dust, asset_hub_amount)));

		// THEN the dust is booked like any other payout.
		assert_eq!(
			RcMigratedBalance::<Test>::get().ah_asset_traps,
			fallback_total + 2 * (AH_ED - 1) + AH_ED
		);
		assert_stage(Stage::Sweep);
	});
}

#[test]
fn the_listed_traps_are_paid_to_their_claimers_on_asset_hub() {
	new_test_ext().execute_with(|| {
		// GIVEN traps for several claimers, one of them trapped three times.
		let relay_account =
			native_trap(AccountId32 { network: Some(NetworkId::Polkadot), id: ALICE.into() }, 10);
		let charlie = AccountId32 { network: None, id: CHARLIE.into() };
		let ah_account = native_trap(Location::new(0, [Parachain(AH_PARA_ID), charlie]), 11);
		let para = native_trap(Parachain(2000), 6);
		let para_account = native_trap(
			Location::new(0, [Parachain(2001), AccountId32 { network: None, id: BOB.into() }]),
			7,
		);
		let para_key = native_trap(
			Location::new(0, [Parachain(2002), AccountKey20 { network: None, key: [9; 20] }]),
			8,
		);
		let para_body = native_trap(
			Location::new(
				0,
				[Parachain(2003), Plurality { id: BodyId::Index(3), part: BodyPart::Voice }],
			),
			9,
		);
		at_payout(&[
			(relay_account.clone(), 1),
			(ah_account, 1),
			(para.clone(), 3),
			(para_account, 1),
			(para_key, 1),
			(para_body, 1),
		]);
		let issuance = total_issuance();

		// WHEN the payout runs.
		run_blocks(1);

		// THEN one message pays each claimer what its trap held times how many times it was
		// trapped: a relay account as the same account, the rest as Asset Hub sees them.
		let alice = Location::new(0, [AccountId32 { network: None, id: ALICE.into() }]);
		let mut expected = vec![
			(alice.clone(), 10),
			(Location::new(0, [charlie]), 11),
			(Location::new(1, [Parachain(2000)]), 18),
			(Location::new(1, [Parachain(2001), AccountId32 { network: None, id: BOB.into() }]), 7),
			(Location::new(1, [Parachain(2002), AccountKey20 { network: None, key: [9; 20] }]), 8),
			(
				Location::new(
					1,
					[Parachain(2003), Plurality { id: BodyId::Index(3), part: BodyPart::Voice }],
				),
				9,
			),
		];
		expected.sort_by_key(|deposit| deposit.encode());
		assert_eq!(sent().len(), 1);
		assert_eq!(ah_deposits(), expected);
		assert!(paid_events().contains(&(relay_account, 1, alice, 10)));
		assert!(paid_events().contains(&(para, 3, Location::new(1, [Parachain(2000)]), 18)));
		assert_eq!(paid_events().len(), expected.len());

		// THEN `pallet-xcm` holds no trap, the machine moves on, and the ledger books the payout
		// without taking it from what is kept, since nothing was burned here.
		assert_eq!(AssetTraps::iter().count(), 0);
		assert_stage(Stage::Sweep);
		assert_eq!(
			RcMigratedBalance::<Test>::get(),
			MigratedBalances { kept: 1_000, ah_asset_traps: 63, ..Default::default() }
		);
		assert_eq!(total_issuance(), issuance);
	});
}

#[test]
fn the_payout_takes_as_many_messages_and_blocks_as_the_limits_need() {
	new_test_ext().execute_with(|| {
		// GIVEN five traps, two to a message and two messages to a block.
		let traps: Vec<_> = (0..5).map(|i| (native_trap(Parachain(2000 + i), 10), 1)).collect();
		at_payout(&traps);
		assert_ok!(Rc2Migrator::set_limits(
			RuntimeOrigin::root(),
			BlockLimits { items_per_xcm: 2, xcm_per_block: 2 }
		));

		// WHEN the first block runs. THEN it pays four in two messages and the stage holds, at
		// the fifth.
		run_blocks(1);
		assert_eq!(sent().len(), 2);
		assert_eq!(ah_deposits().len(), 4);
		assert_stage(Stage::PayAssetTraps { next: 4 });

		// WHEN the next block runs. THEN it pays the last one and the machine moves on.
		run_blocks(1);
		assert_eq!(sent().len(), 3);
		assert_eq!(ah_deposits().len(), 5);
		assert_stage(Stage::Sweep);
		assert_eq!(RcMigratedBalance::<Test>::get().ah_asset_traps, 50);
	});
}

#[test]
fn the_held_traps_move_to_asset_hubs_asset_traps() {
	new_test_ext().execute_with(|| {
		// GIVEN the trap account as `pallet-xcm` set it up, holding assets for several claimers,
		// for one of them from two messages.
		set_up_trap_account();
		let alice = AccountId32 { network: Some(NetworkId::Polkadot), id: ALICE.into() };
		let bob = AccountId32 { network: None, id: BOB.into() };
		let charlie = AccountId32 { network: Some(NetworkId::Polkadot), id: CHARLIE.into() };
		make_held_trap(alice, 10);
		make_held_trap(Location::new(0, [Parachain(AH_PARA_ID), charlie]), 11);
		make_held_trap(Parachain(2000), 6);
		make_held_trap(Parachain(2000), 12);
		make_held_trap(Location::new(0, [Parachain(2001), bob]), 7);
		assert_eq!(trap_account_balance(), ED + 46);
		at_payout(&[]);
		let issuance = total_issuance();

		// WHEN the stage runs, with nobody handing anything over.
		run_blocks(1);

		// THEN Asset Hub is sent one message per claimer, to trap what `pallet-xcm` had on
		// record for it. An account here or on Asset Hub claims as the same account there, and
		// a parachain as Asset Hub sees it. Nothing is deposited into any account.
		let para = Location::new(1, [Parachain(2000)]);
		let mut expected = vec![
			(Location::new(0, [alice]), 10),
			(Location::new(0, [charlie]), 11),
			(para.clone(), 18),
			(Location::new(1, [Parachain(2001), bob]), 7),
		];
		expected.sort_by_key(|trap| trap.encode());
		assert_eq!(sent().len(), 4);
		assert_eq!(ah_traps(), expected);
		assert!(ah_deposits().is_empty());
		assert!(held_moved_events().contains(&(alice.into(), alice.into(), 10)));
		assert!(held_moved_events().contains(&(Parachain(2000).into(), para, 18)));
		assert_eq!(held_moved_events().len(), expected.len());

		// THEN `pallet-xcm` has nothing on record, and the trap account is back to the deposit
		// it was set up with.
		assert_eq!(HeldAssetTraps::iter().count(), 0);
		assert_eq!(trap_account_balance(), ED);

		// THEN what moved was burned here: it left what is kept, as free balance for Asset Hub.
		assert_eq!(total_issuance(), issuance - 46);
		assert_eq!(
			RcMigratedBalance::<Test>::get(),
			MigratedBalances { kept: issuance - 46, ah_free: 46, ..Default::default() }
		);
		assert_stage(Stage::Sweep);
	});
}

#[test]
fn a_held_trap_moves_whatever_its_claimer_and_amount() {
	new_test_ext().execute_with(|| {
		// GIVEN held traps that could not be paid into an account on Asset Hub: one worth less
		// than its existential deposit, one of Asset Hub itself, one of this chain, one of a
		// body of this chain, and one of a location inside a parachain that Asset Hub derives
		// no account for.
		set_up_trap_account();
		let body = Plurality { id: BodyId::Technical, part: BodyPart::Voice };
		let deep = [Parachain(2002), PalletInstance(50), GeneralIndex(7)];
		make_held_trap(Parachain(2000), AH_ED - 1);
		make_held_trap(Parachain(AH_PARA_ID), 20);
		make_held_trap(Location::here(), 30);
		make_held_trap(body, 40);
		make_held_trap(Location::new(0, deep), 50);
		at_payout(&[]);

		// WHEN the stage runs.
		run_blocks(1);

		// THEN each moves to Asset Hub for its own claimer, as Asset Hub names it. Nothing goes
		// to the dust beneficiary, and no deposit can fail there.
		let mut expected = vec![
			(Location::new(1, [Parachain(2000)]), AH_ED - 1),
			(Location::here(), 20),
			(Location::parent(), 30),
			(Location::new(1, [body]), 40),
			(Location::new(1, deep), 50),
		];
		expected.sort_by_key(|trap| trap.encode());
		assert_eq!(ah_traps(), expected);
		assert!(ah_deposits().is_empty());
		assert!(held_not_moved_events().is_empty());
		assert_eq!(trap_account_balance(), ED);
		assert_eq!(RcMigratedBalance::<Test>::get().ah_free, AH_ED - 1 + 140);
		assert_stage(Stage::Sweep);
	});
}

#[test]
fn a_held_traps_claimer_is_named_as_asset_hub_names_it() {
	let claimer = |location: Location| crate::ah_claimer(&location.into(), AH_PARA_ID);
	let account = AccountId32 { network: Some(NetworkId::Polkadot), id: [1; 32] };

	// An account here is the same account there, written the way Asset Hub names an account
	// that signs a claim: network and all.
	assert_eq!(claimer(account.into()), Some(account.into()));
	// Asset Hub is `Here`, and what is inside it keeps its local path.
	assert_eq!(claimer(Parachain(AH_PARA_ID).into()), Some(Location::here()));
	assert_eq!(
		claimer(Location::new(0, [Parachain(AH_PARA_ID), account])),
		Some(Location::new(0, [account]))
	);
	assert_eq!(
		claimer(Location::new(0, [Parachain(AH_PARA_ID), PalletInstance(50), GeneralIndex(7)])),
		Some(Location::new(0, [PalletInstance(50), GeneralIndex(7)]))
	);
	// Another parachain is a sibling, with whatever is inside it.
	assert_eq!(claimer(Parachain(2000).into()), Some(Location::new(1, [Parachain(2000)])));
	assert_eq!(
		claimer(Location::new(0, [Parachain(2000), account, GeneralIndex(7)])),
		Some(Location::new(1, [Parachain(2000), account, GeneralIndex(7)]))
	);
	// This chain is the parent, and so is what is above or beside an account here.
	assert_eq!(claimer(Location::here()), Some(Location::parent()));
	assert_eq!(
		claimer(Location::new(0, [account, GeneralIndex(7)])),
		Some(Location::new(1, [account, GeneralIndex(7)]))
	);
	assert_eq!(
		claimer(Location::new(1, [Parachain(2000)])),
		Some(Location::new(2, [Parachain(2000)]))
	);
	// A location that has no parent to add is not written.
	assert_eq!(claimer(Location::new(255, Here)), None);
}

#[test]
fn a_held_trap_the_trap_account_does_not_hold_is_removed_without_moving() {
	new_test_ext().execute_with(|| {
		// GIVEN a held trap, a record of assets the trap account never received, and a record of
		// a token other than this chain's.
		set_up_trap_account();
		make_held_trap(Parachain(2000), 30);
		let (not_received, native) = held_trap_key(Parachain(2001));
		HeldAssetTraps::insert(&not_received, &native, 40);
		let (other_token, _) = held_trap_key(Parachain(2002));
		let parent = VersionedAssetId::from(AssetId(Location::parent()));
		HeldAssetTraps::insert(&other_token, &parent, 5);
		at_payout(&[]);
		let issuance = total_issuance();

		// WHEN the stage runs.
		run_blocks(1);

		// THEN only the first moves, and only it is burned.
		assert_eq!(ah_traps(), vec![(Location::new(1, [Parachain(2000)]), 30)]);
		assert_eq!(total_issuance(), issuance - 30);
		assert_eq!(RcMigratedBalance::<Test>::get().ah_free, 30);
		assert_eq!(trap_account_balance(), ED, "the existential deposit does not move");

		// THEN the other two are reported, and no record is left to hold the stage.
		let mut not_moved =
			vec![(Parachain(2001).into(), true, 40), (Parachain(2002).into(), false, 5)];
		not_moved.sort_by_key(|event: &(Location, bool, u128)| event.encode());
		assert_eq!(held_not_moved_events(), not_moved);
		assert_eq!(HeldAssetTraps::iter().count(), 0);
		assert_stage(Stage::Sweep);
	});
}

#[test]
fn legacy_and_held_traps_share_the_limits_of_a_block() {
	new_test_ext().execute_with(|| {
		// GIVEN three legacy traps and three held traps, with two payouts to a message and two
		// messages to a block.
		set_up_trap_account();
		for i in 0..3 {
			make_held_trap(Parachain(3000 + i), 10);
		}
		let legacy: Vec<_> = (0..3).map(|i| (native_trap(Parachain(2000 + i), 10), 1)).collect();
		at_payout(&legacy);
		assert_ok!(Rc2Migrator::set_limits(
			RuntimeOrigin::root(),
			BlockLimits { items_per_xcm: 2, xcm_per_block: 2 }
		));

		// WHEN the first block runs. THEN it pays the legacy traps, in the two messages it may
		// send, and the stage holds past the end of the list.
		run_blocks(1);
		assert_eq!(sent().len(), 2);
		assert_eq!(paid_events().len(), 3);
		assert_eq!(HeldAssetTraps::iter().count(), 3);
		assert_stage(Stage::PayAssetTraps { next: 3 });

		// WHEN the next block runs. THEN it moves two held traps, a message each.
		run_blocks(1);
		assert_eq!(sent().len(), 4);
		assert_eq!(held_moved_events().len(), 2);
		assert_eq!(HeldAssetTraps::iter().count(), 1);
		assert_stage(Stage::PayAssetTraps { next: 3 });

		// WHEN the next block runs. THEN it moves the last one and the machine moves on.
		run_blocks(1);
		assert_eq!(sent().len(), 5);
		assert_eq!((ah_deposits().len(), ah_traps().len()), (3, 3));
		assert_eq!(HeldAssetTraps::iter().count(), 0);
		assert_stage(Stage::Sweep);
		let ledger = RcMigratedBalance::<Test>::get();
		assert_eq!((ledger.ah_asset_traps, ledger.ah_free), (30, 30));
	});
}

#[test]
fn a_failed_send_leaves_the_asset_traps_for_a_retry() {
	new_test_ext().execute_with(|| {
		// GIVEN a legacy trap, a held trap, and a router that refuses everything.
		set_up_trap_account();
		make_held_trap(Parachain(2001), 20);
		let keys = at_payout(&[(native_trap(Parachain(2000), 10), 1)]);
		let ledger = RcMigratedBalance::<Test>::get();
		SendFails::set(true);

		// WHEN the stage runs. THEN nothing changed: `pallet-xcm` still holds both, the trap
		// account was not burned, nothing is booked, and the stage holds.
		run_blocks(3);
		assert_eq!(AssetTraps::get(keys[0]), 1);
		assert_eq!(held_trap(Parachain(2001)), 20);
		assert_eq!(trap_account_balance(), ED + 20);
		assert_eq!(RcMigratedBalance::<Test>::get(), ledger);
		assert!(paid_events().is_empty() && held_moved_events().is_empty());
		assert_stage(Stage::PayAssetTraps { next: 0 });

		// WHEN the router recovers. THEN the legacy trap is paid and the held trap moves.
		SendFails::set(false);
		run_blocks(1);
		assert_eq!(ah_deposits(), vec![(Location::new(1, [Parachain(2000)]), 10)]);
		assert_eq!(ah_traps(), vec![(Location::new(1, [Parachain(2001)]), 20)]);
		assert_stage(Stage::Sweep);
	});
}

#[test]
fn a_rewind_does_not_send_a_trap_twice() {
	new_test_ext().execute_with(|| {
		// GIVEN a legacy trap already paid and a held trap already moved.
		set_up_trap_account();
		make_held_trap(Parachain(2001), 20);
		at_payout(&[(native_trap(Parachain(2000), 10), 1)]);
		run_blocks(1);
		assert_eq!(sent().len(), 2);
		let ledger = RcMigratedBalance::<Test>::get();
		assert_eq!((ledger.ah_asset_traps, ledger.ah_free), (10, 20));

		// WHEN the machine is rewound to the stage and runs it again.
		assert_ok!(Rc2Migrator::pause_migration(RuntimeOrigin::root()));
		assert_ok!(Rc2Migrator::force_set_stage(
			RuntimeOrigin::root(),
			Stage::PayAssetTraps { next: 0 }
		));
		assert_ok!(Rc2Migrator::resume_migration(RuntimeOrigin::root()));
		run_blocks(1);

		// THEN nothing more is sent or booked, and the machine moves on.
		assert_eq!(sent().len(), 2);
		assert_eq!(RcMigratedBalance::<Test>::get(), ledger);
		assert_stage(Stage::Sweep);
	});
}

#[test]
fn the_trap_account_is_left_for_the_asset_traps_and_then_swept() {
	new_test_ext().execute_with(|| {
		// GIVEN a plain account, and the trap account with its existential deposit and a held
		// trap.
		fund(&ALICE, 100);
		set_up_trap_account();
		make_held_trap(Parachain(2000), 50);

		// WHEN the data stages run up to the asset traps.
		set_stage(Stage::AccountsInit);
		for _ in 0..data_stage_blocks() {
			if stage() == (Stage::PayAssetTraps { next: 0 }) {
				break;
			}
			run_blocks(1);
		}
		assert_stage(Stage::PayAssetTraps { next: 0 });

		// THEN the accounts stage moved the plain account, and left the trap account whole: its
		// balance is not deposited into the same account on Asset Hub, with no record of who
		// may claim it.
		let alice = Location::new(0, [AccountId32 { network: None, id: ALICE.into() }]);
		assert_eq!(ah_deposits(), vec![(alice.clone(), 100)]);
		assert_eq!(trap_account_balance(), ED + 50);

		// WHEN the asset trap stage and Sweep run.
		run_blocks(2);

		// THEN the trap moved to Asset Hub for its claimer, the deposit the account was set up
		// with went to the sweep beneficiary with the pots, and nothing is left here.
		let sweep = Location::new(0, [AccountId32 { network: None, id: SWEEP_BENEFICIARY.into() }]);
		let mut expected = vec![(alice, 100), (sweep, ED)];
		expected.sort_by_key(|deposit| deposit.encode());
		assert_eq!(ah_deposits(), expected);
		assert_eq!(ah_traps(), vec![(Location::new(1, [Parachain(2000)]), 50)]);
		assert_eq!(trap_account_balance(), 0);
		assert_eq!(total_issuance(), 0);
		assert_eq!(
			RcMigratedBalance::<Test>::get(),
			MigratedBalances { kept: 0, ah_free: 150 + ED, ..Default::default() }
		);
	});
}

fn from_hex<const N: usize>(hex: &str) -> [u8; N] {
	let bytes: Vec<u8> = (2..hex.len())
		.step_by(2)
		.map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex"))
		.collect();
	bytes.try_into().expect("length")
}

/// Traps made under XCM v1 on the live chains, with the key `pallet-xcm` keeps each under there:
/// the claimer, the amount of the native token, and how many times it was trapped.
fn live_xcm_v1_traps() -> Vec<(Location, u128, u32, H256)> {
	let kusama_account = Junction::AccountId32 {
		network: Some(NetworkId::Kusama),
		id: from_hex("0xb8e39e87c0fec96f7d012d31a4c27b44bfb504ab359662112e4270e380c84341"),
	};
	vec![
		// Polkadot
		(
			Location::new(0, [Parachain(2030)]),
			999_612_730_602,
			1,
			from_hex("0xc48a34abfb48775d99e53666b3911dad9e72e8c2ed71e51dae40a3aed10b3efe").into(),
		),
		// Kusama
		(
			Location::new(0, [Parachain(2087)]),
			5_999_955_165_279,
			1,
			from_hex("0x0aa22ae9fdc1941d33ae298000bd992393c5ad3e60badd9558679de7a9f433e8").into(),
		),
		(
			Location::new(0, [kusama_account]),
			123_456_789,
			35,
			from_hex("0x87d57c9ee3825b2f125f9ea566d336a505c51bf04cb962540bfa3aeef85da24c").into(),
		),
	]
}

#[test]
fn an_xcm_v1_trap_is_paid_from_under_the_key_the_live_chain_keeps_it_under() {
	// GIVEN traps made under XCM v1 on Polkadot and Kusama, under the keys those chains keep them
	// under, and listed as v1 traps.
	new_test_ext().execute_with(|| {
		at_payout(&[]);
		let mut expected = vec![];
		for (claimer, amount, count, key) in live_xcm_v1_traps() {
			AssetTraps::insert(key, count);
			let trap = AssetTrap::native(claimer, 1, amount).expect("v1 is marked");
			// Only the marked trap has the live key.
			assert_eq!(trap.hash(), Some(key));
			assert_ne!(AssetTrap { xcm_v1: false, ..trap.clone() }.hash(), Some(key));
			list_trap(&trap);
			expected.push((trap.ah_beneficiary(AH_PARA_ID).unwrap(), amount * u128::from(count)));
		}

		// WHEN the payout runs. THEN they are paid like any other trap.
		run_blocks(1);
		expected.sort_by_key(|deposit| deposit.encode());
		assert_eq!(ah_deposits(), expected);
		assert_eq!(AssetTraps::iter().count(), 0);
		assert_stage(Stage::Sweep);
	});
}

#[test]
fn an_xcm_v1_trap_of_a_kind_v1_traps_do_not_have_has_no_key() {
	// Claimers no v1 trap has: an account on a parachain, and an account on a network v1 did not
	// name.
	for claimer in [
		Location::new(0, [Parachain(2000), AccountId32 { network: None, id: [1; 32] }]),
		Location::new(
			0,
			[AccountId32 { network: Some(NetworkId::Ethereum { chain_id: 1 }), id: [1; 32] }],
		),
	] {
		let trap = AssetTrap::native(claimer, 1, 10).expect("v1 is marked");
		assert_eq!(trap.hash(), None);
	}
}

/// The largest batch `set_limits` admits fits a downward message and the soft limit, whichever
/// stage sends it and with every item at its largest.
#[test]
fn the_largest_batches_fit_a_downward_message() {
	new_test_ext().execute_with(|| {
		// GIVEN an account and a proxy set at their encoded bound.
		let who = AccountId::from([0xff; 32]);
		let hold = PortableHold { reason: PortableHoldReason::RegistrarDeposit, amount: u128::MAX };
		let account = PortableAccount {
			who: who.clone(),
			free: u128::MAX,
			holds: vec![hold; 4].try_into().unwrap(),
		};
		let delegate = PortableProxyDelegate {
			delegate: who.clone(),
			proxy_type: PortableProxyType::ParaRegistration,
			delay: u32::MAX,
		};
		let proxy = PortableProxy {
			delegator: who.clone(),
			delegates: vec![delegate; 32].try_into().unwrap(),
		};
		assert_eq!(account.encoded_size(), PortableAccount::<AccountId, u128>::max_encoded_len());
		assert_eq!(proxy.encoded_size(), PortableProxy::<AccountId>::max_encoded_len());

		// Polkadot's downward message size, one below the soft limit, and one far above it.
		for dmp_size in [DMP_MESSAGE_SIZE, 40_000, 1024 * 1024] {
			configuration::ActiveConfig::<Test>::mutate(|c| c.max_downward_message_size = dmp_size);
			SentXcm::set(vec![]);

			// WHEN each kind of batch leaves at the largest admitted size.
			let max = Rc2Migrator::max_items_per_xcm() as usize;
			assert_ok!(Rc2Migrator::send_accounts(vec![account.clone(); max]));
			assert_ok!(Rc2Migrator::send_proxies(vec![proxy.clone(); max]));
			assert_ok!(Rc2Migrator::send_teleport(vec![(who.clone(), u128::MAX); max]));

			// THEN what each message carries beyond its items is within the envelope the bound
			// assumes, and every message fits as the router encodes it.
			let sizes: Vec<_> = sent()
				.into_iter()
				.map(|(_, xcm)| VersionedXcm::from(xcm).encoded_size())
				.collect();
			let envelope = Rc2Migrator::xcm_envelope() as usize;
			assert!(sizes[0] - max * account.encoded_size() <= envelope);
			assert!(sizes[1] - max * proxy.encoded_size() <= envelope);
			let limit = dmp_size.min(BlockLimits::MAX_XCM_SIZE) as usize;
			for (n, size) in sizes.iter().enumerate() {
				assert!(*size <= limit, "message {n} is {size} bytes, above {limit}");
			}
		}
	});
}

/// `amount` of every `OnDemandRevenueCleared` event so far.
fn cleared_revenue_events() -> Vec<u128> {
	System::events()
		.into_iter()
		.filter_map(|record| match record.event {
			RuntimeEvent::Rc2Migrator(Event::OnDemandRevenueCleared { amount }) => Some(amount),
			_ => None,
		})
		.collect()
}

#[test]
fn the_accounts_stage_clears_unclaimed_on_demand_revenue() {
	new_test_ext().execute_with(|| {
		// GIVEN on-demand revenue the Coretime chain has not claimed, more than the pot holds.
		fund(&ALICE, 500);
		let pot = OnDemand::account_id();
		fund(&pot, 10);
		record_on_demand_revenue(vec![0, 30]);

		// WHEN the accounts stage starts.
		set_stage(Stage::AccountsInit);
		run_blocks(1);

		// THEN the record is cleared before `RcMigratedBalance` is set up, the pot is left for
		// Sweep, and the issuance did not move.
		assert_eq!(cleared_revenue_events(), vec![30]);
		assert_eq!(OnDemand::claim_revenue_until(System::block_number() + 1), 0);
		assert_eq!(free(&pot), 10);
		assert_eq!(crate::RcMigratedBalance::<Test>::get().kept, 510);
	});
}

/// Run the treasury's hook at block `n`, as the runtime does before this pallet's.
fn treasury_hook_at(n: u64) {
	System::set_block_number(n);
	<Treasury as frame_support::traits::OnInitialize<u64>>::on_initialize(n);
}

#[test]
fn the_treasury_stops_spending_once_the_accounts_stage_starts() {
	new_test_ext().execute_with(|| {
		// GIVEN a funded treasury whose spend periods burn a share of its pot.
		let pot = TreasuryAccount::get();
		fund(&pot, 1_000);
		fund(&ALICE, 500);
		treasury_hook_at(1);
		// Left alone, the next spend period burns from the pot, and the issuance falls with it.
		frame_support::hypothetically!({
			treasury_hook_at(2_000);
			assert!(free(&pot) < 1_000);
			assert!(total_issuance() < 1_500);
		});

		// WHEN the accounts stage starts.
		set_stage(Stage::AccountsInit);
		run_blocks(1);

		// THEN no spend period ever passes again: the pot and the issuance stay as they were.
		for n in [2_000, 10_000, u32::MAX as u64] {
			treasury_hook_at(n);
		}
		assert_eq!(free(&pot), 1_000);
		assert_eq!(total_issuance(), 1_500);
	});
}

#[test]
#[should_panic(expected = "total issuance changed without this pallet recording it")]
fn an_issuance_change_this_pallet_did_not_record_is_reported() {
	new_test_ext().execute_with(|| {
		// GIVEN `RcMigratedBalance` is set up.
		fund(&ALICE, 500);
		set_stage(Stage::AccountsInit);
		run_blocks(1);

		// WHEN something other than the migration burns balance.
		<Balances as frame_support::traits::fungible::Mutate<AccountId>>::burn_from(
			&ALICE,
			1,
			frame_support::traits::tokens::Preservation::Expendable,
			frame_support::traits::tokens::Precision::Exact,
			frame_support::traits::tokens::Fortitude::Polite,
		)
		.unwrap();

		// THEN the next block reports it and triggers a debug assertion.
		run_blocks(1);
	});
}
