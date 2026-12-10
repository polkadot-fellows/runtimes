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
	mock::*, xcm_config::NothingOnceDataMigrationStarts, BlockLimits, CtMigratorCall,
	CtRuntimeCall, Error, Event, Manager, MaxTiCorrection, MigratedBalances, MigrationPhase,
	Paused, RcMigratedBalance, RcMigrationStage,
};
use codec::{Encode, MaxEncodedLen};
use frame_support::{
	assert_noop, assert_ok,
	traits::{ContainsPair, Everything},
};
use migrator_types::{
	PortableAccount, PortableHold, PortableHoldReason, PortableProxy, PortableProxyDelegate,
	PortableProxyType,
};
use runtime_parachains::configuration;
use sp_runtime::{traits::Dispatchable, DispatchError::BadOrigin};
use xcm::prelude::*;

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
			),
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
			Rc2Migrator::set_manager(RuntimeOrigin::signed(ALICE), Some(CORETIME)),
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
