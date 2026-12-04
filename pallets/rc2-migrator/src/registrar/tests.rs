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
use crate::{mock::*, BlockLimits, CtMigratorCall, CtRuntimeCall, Event, RcMigrationStage};
use migrator_types::sibling_account;
use runtime_parachains::paras::ParaLifecycle;

/// Reserve `id` for a funded `manager`, as `paras_registrar::reserve` does.
fn reserved_para(id: u32, manager: &AccountId32) {
	fund(manager, free(manager) + PARA_DEPOSIT + 100);
	register_para(id, manager);
}

fn set_locked(id: u32, locked: Option<bool>) {
	paras_registrar::Paras::<Test>::mutate(ParaId::from(id), |info| {
		info.as_mut().expect("para is reserved").locked = locked
	});
}

/// The paras of each `ReceiveParas` message sent so far.
fn sent_paras() -> Vec<Vec<PortableParaOf>> {
	(0..sent().len())
		.filter_map(|n| match sent_call(n) {
			CtRuntimeCall::CtMigrator(CtMigratorCall::ReceiveParas { paras }) => Some(paras),
			_ => None,
		})
		.collect()
}

fn dropped_swaps() -> Vec<(u32, u32)> {
	System::events()
		.into_iter()
		.filter_map(|record| match record.event {
			RuntimeEvent::Rc2Migrator(Event::PendingSwapDropped { para_id, other }) =>
				Some((para_id.into(), other.into())),
			_ => None,
		})
		.collect()
}

#[test]
fn init_sends_the_next_free_para_id_and_drops_pending_swaps() {
	new_test_ext().execute_with(|| {
		// GIVEN a next free id and a swap pending between two paras.
		paras_registrar::NextFreeParaId::<Test>::put(ParaId::from(2005));
		PendingSwap::<Test>::insert(ParaId::from(2000), ParaId::from(2001));
		RcMigrationStage::<Test>::put(Stage::RegistrarInit);

		// WHEN the init block runs and its send fails. THEN the stage stays and the swap is kept.
		SendFails::set(true);
		run_blocks(1);
		assert_stage(Stage::RegistrarInit);
		assert_eq!(PendingSwap::<Test>::iter().count(), 1);

		// WHEN it runs again with a working router. THEN the Coretime chain gets the next free id
		// and the swap is dropped.
		SendFails::set(false);
		run_blocks(1);
		assert_stage(Stage::RegistrarOngoing { last_key: None });
		assert_eq!(
			sent_call(0),
			CtRuntimeCall::CtMigrator(CtMigratorCall::ReceiveNextFreeParaId { para_id: 2005 })
		);
		assert_eq!(PendingSwap::<Test>::iter().count(), 0);
		assert_eq!(dropped_swaps(), vec![(2000, 2001)]);
	});
}

#[test]
fn migrate_one_para_per_case() {
	new_test_ext().execute_with(|| {
		let sov_manager = child_sov(3000); // a para managing another para

		// GIVEN one para per case.
		reserved_para(2000, &ALICE); // reserved, nothing registered
		reserved_para(2001, &BOB); // onboarding, so its head is the genesis head
		set_para(2001, ParaLifecycle::Onboarding, 10);
		reserved_para(2002, &CHARLIE); // a parachain that produced heads
		set_para(2002, ParaLifecycle::Parachain, 20);
		set_locked(2002, Some(true));
		reserved_para(2003, &DAVE); // an on-demand para with no head since registering
		set_para(2003, ParaLifecycle::Parathread, 30);
		reserved_para(2004, &EVE); // offboarding, so it keeps only the id
		set_para(2004, ParaLifecycle::OffboardingParathread, 40);
		reserved_para(2005, &sov_manager);

		// WHEN the stage runs.
		RcMigrationStage::<Test>::put(Stage::RegistrarOngoing { last_key: None });
		run_blocks(1);

		// THEN every para left in one message, as the Coretime chain needs it.
		assert_stage(Stage::RegistrarDone);
		let mut paras = sent_paras().concat();
		paras.sort_by_key(|para| para.para_id);
		let para = |para_id, manager: &AccountId32, head_len, locked| PortablePara {
			para_id,
			manager: manager.clone(),
			head_len,
			locked,
			deposit: PARA_DEPOSIT,
		};
		assert_eq!(
			paras,
			vec![
				para(2000, &ALICE, None, None),
				para(2001, &BOB, Some(10), None),
				para(2002, &CHARLIE, Some(20), Some(true)),
				para(2003, &DAVE, Some(30), None),
				para(2004, &EVE, None, None),
				para(2005, &sibling_account(3000), None, None),
			]
		);

		// AND only the registered paras with no head yet are awaiting their first head.
		let mut noted = NotedAwaitingFirstHead::get();
		noted.sort();
		assert_eq!(noted, vec![2001, 2003]);

		// AND `paras_registrar` no longer knows any of them.
		assert_eq!(paras_registrar::Paras::<Test>::iter().count(), 0);
	});
}

#[test]
fn registrar_stage_sends_in_chunks_and_resumes() {
	new_test_ext().execute_with(|| {
		// GIVEN 7 reserved paras and limits of 2 paras a message and 2 messages a block.
		Limits::<Test>::put(BlockLimits { items_per_xcm: 2, xcm_per_block: 2 });
		for i in 0..7 {
			reserved_para(2000 + i, &ALICE);
		}
		RcMigrationStage::<Test>::put(Stage::RegistrarOngoing { last_key: None });

		// WHEN the first block runs. THEN 2 messages carry 4 paras and the stage carries a cursor.
		run_blocks(1);
		assert!(matches!(
			RcMigrationStage::<Test>::get(),
			Stage::RegistrarOngoing { last_key: Some(_) }
		));
		assert_eq!(sent_paras().iter().map(Vec::len).collect::<Vec<_>>(), vec![2, 2]);
		assert_eq!(paras_registrar::Paras::<Test>::iter().count(), 3);

		// WHEN the next block runs. THEN the last 3 leave and the stage is done.
		run_blocks(1);
		assert_stage(Stage::RegistrarDone);
		assert_eq!(sent_paras().iter().map(Vec::len).collect::<Vec<_>>(), vec![2, 2, 2, 1]);
		let mut ids: Vec<_> = sent_paras().concat().iter().map(|para| para.para_id).collect();
		ids.sort();
		assert_eq!(ids, (2000..2007).collect::<Vec<_>>());
		assert_eq!(paras_registrar::Paras::<Test>::iter().count(), 0);
	});
}

#[test]
fn registrar_stage_retries_a_block_whose_send_failed() {
	new_test_ext().execute_with(|| {
		// GIVEN an onboarding para, which is noted as awaiting its first head when it leaves.
		reserved_para(2000, &ALICE);
		set_para(2000, ParaLifecycle::Onboarding, 10);
		RcMigrationStage::<Test>::put(Stage::RegistrarOngoing { last_key: None });

		// WHEN a block runs and its send fails. THEN the para is still here and not noted.
		SendFails::set(true);
		run_blocks(1);
		assert_stage(Stage::RegistrarOngoing { last_key: None });
		assert!(paras_registrar::Paras::<Test>::contains_key(ParaId::from(2000)));
		assert!(NotedAwaitingFirstHead::get().is_empty());
		assert!(sent().is_empty());

		// WHEN the next block runs with a working router. THEN the para leaves.
		SendFails::set(false);
		run_blocks(1);
		assert_stage(Stage::RegistrarDone);
		assert_eq!(sent_paras().concat().len(), 1);
		assert_eq!(NotedAwaitingFirstHead::get(), vec![2000]);
	});
}

#[test]
fn registrar_stage_rewound_to_init_moves_nothing_twice() {
	new_test_ext().execute_with(|| {
		// GIVEN 6 reserved paras, 4 of which leave per block.
		Limits::<Test>::put(BlockLimits { items_per_xcm: 2, xcm_per_block: 2 });
		for i in 0..6 {
			reserved_para(2000 + i, &ALICE);
		}

		// WHEN the stage initialises and runs one block. THEN 4 paras are gone.
		RcMigrationStage::<Test>::put(Stage::RegistrarInit);
		run_blocks(2);
		assert_eq!(paras_registrar::Paras::<Test>::iter().count(), 2);

		// WHEN the stage is set back to its init and runs to the end.
		RcMigrationStage::<Test>::put(Stage::RegistrarInit);
		run_blocks(2);
		assert_stage(Stage::RegistrarDone);

		// THEN each para was sent once.
		let mut ids: Vec<_> = sent_paras().concat().iter().map(|para| para.para_id).collect();
		ids.sort();
		assert_eq!(ids, (2000..2006).collect::<Vec<_>>());
	});
}
