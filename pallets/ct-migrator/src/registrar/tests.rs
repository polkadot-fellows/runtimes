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

use super::*;
use crate::mock::*;
use frame_support::{assert_noop, assert_ok};
use migrator_types::PortableHoldReason;
use sp_runtime::DispatchError::BadOrigin;

/// Land `who` the way the accounts stage does: `free` liquid and `deposit` held for the registrar.
fn migrated_manager(who: AccountId, free: u128, deposit: u128) {
	CtMigrator::do_receive_accounts(vec![portable_account(
		&who,
		free,
		vec![(PortableHoldReason::RegistrarDeposit, deposit)],
	)]);
	migrator_events();
}

#[test]
fn receive_releases_the_deposit_before_the_registrar_takes_its_own() {
	new_test_ext().execute_with(|| {
		let bob: AccountId = 3; // manages a registered and a reserved para

		// GIVEN bob arrived with both paras' deposits held.
		migrated_manager(bob, 5, 100 + 20);
		let mut registered = portable_para(2000, &bob, Some(32), 100);
		registered.locked = Some(true);
		let reserved = portable_para(2001, &bob, None, 20);

		// WHEN the paras arrive.
		CtMigrator::do_receive_paras(vec![registered, reserved]);

		// THEN the registrar got each para with its state, and each deposit was already free
		// when the registrar was called.
		assert_eq!(
			ReceivedParas::get(),
			vec![
				(
					MigratedPara {
						para_id: 2000,
						manager: bob,
						state: MigratedParaState::Registered { head_len: 32 },
						locked: Some(true),
					},
					5 + 100,
				),
				(
					MigratedPara {
						para_id: 2001,
						manager: bob,
						state: MigratedParaState::Reserved,
						locked: None,
					},
					5 + 100 + 20,
				),
			]
		);
		assert_eq!(held(HoldReason::RegistrarDeposit, &bob), 0);
		assert_eq!(migrator_events(), vec![Event::ParasReceived { count_good: 2, count_bad: 0 }]);
	});
}

#[test]
fn receive_releases_at_most_what_is_held() {
	new_test_ext().execute_with(|| {
		let bob: AccountId = 3; // the relay chain reserved less than the record says
		let dave: AccountId = 4; // never arrived here, so nothing is held

		// GIVEN bob holds less than his para's deposit.
		migrated_manager(bob, 5, 60);

		// WHEN both paras arrive.
		CtMigrator::do_receive_paras(vec![
			portable_para(2000, &bob, Some(32), 100),
			portable_para(2001, &dave, None, 20),
		]);

		// THEN bob's hold is released whole, dave's para goes through with nothing released.
		assert_eq!(held(HoldReason::RegistrarDeposit, &bob), 0);
		assert_eq!(free(&bob), 5 + 60);
		assert_eq!(ReceivedParas::get().len(), 2);
		assert_eq!(migrator_events(), vec![Event::ParasReceived { count_good: 2, count_bad: 0 }]);
	});
}

#[test]
fn receive_parks_a_refused_para_and_keeps_its_deposit_held() {
	new_test_ext().execute_with(|| {
		let bob: AccountId = 3; // manages a para the registrar takes and one it refuses

		// GIVEN bob holds both deposits, and the registrar refuses the second para.
		migrated_manager(bob, 5, 100 + 20);
		RefusedParas::set(vec![2001]);
		let refused = portable_para(2001, &bob, None, 20);

		// WHEN both arrive.
		CtMigrator::do_receive_paras(vec![
			portable_para(2000, &bob, Some(32), 100),
			refused.clone(),
		]);

		// THEN the first is taken, the refused one is parked as received with its deposit
		// still held.
		assert_eq!(ReceivedParas::get().len(), 1);
		assert_eq!(FailedParas::<Test>::get(2001), Some(refused));
		assert_eq!(FailedParas::<Test>::get(2000), None);
		assert_eq!(held(HoldReason::RegistrarDeposit, &bob), 20);
		assert_eq!(free(&bob), 5 + 100);
		assert_eq!(migrator_events(), vec![Event::ParasReceived { count_good: 1, count_bad: 1 }]);
	});
}

#[test]
fn receive_next_free_para_id_reaches_the_registrar() {
	new_test_ext().execute_with(|| {
		assert_ok!(CtMigrator::receive_next_free_para_id(RuntimeOrigin::root(), 3005));
		assert_eq!(ReceivedNextFreeParaId::get(), Some(3005));
	});
}

#[test]
fn only_root_hands_over_paras() {
	new_test_ext().execute_with(|| {
		let paras = vec![portable_para(2000, &ALICE, None, 0)];

		// WHEN the admin or a plain account sends the registrar calls. THEN they are refused.
		for who in [ALICE, ADMIN] {
			let origin = RuntimeOrigin::signed(who);
			assert_noop!(CtMigrator::receive_paras(origin.clone(), paras.clone()), BadOrigin);
			assert_noop!(CtMigrator::receive_next_free_para_id(origin, 3005), BadOrigin);
		}

		// AND root goes through.
		assert_ok!(CtMigrator::receive_paras(RuntimeOrigin::root(), paras));
		assert_eq!(ReceivedParas::get().len(), 1);
	});
}
