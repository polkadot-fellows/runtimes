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
	mock::*, Call, Error, Event, ManagerMultisig, ManagerMultisigRound, ManagerMultisigVote,
	ManagerMultisigs, ManagerVotesInCurrentRound, MaxTiCorrection,
};
use frame_support::{
	assert_noop, assert_ok,
	pallet_prelude::{InvalidTransaction, TransactionSource, TransactionValidity},
	traits::OnRuntimeUpgrade,
};
use sp_core::{sr25519, Pair};
use sp_runtime::{
	traits::IdentifyAccount, DispatchError::BadOrigin, DispatchResult, MultiSignature, MultiSigner,
};

type Vote = Box<ManagerMultisigVote<Test>>;

/// A keypair and its account.
fn member(seed: u8) -> (sr25519::Pair, AccountId) {
	let pair = sr25519::Pair::from_seed(&[seed; 32]);
	let who = MultiSigner::Sr25519(pair.public()).into_account();
	(pair, who)
}

/// Make `member(1)` to `member(3)` the multisig and seed the round as a runtime upgrade does.
fn setup() {
	MultisigMembers::set((1..=3).map(|n| member(n).1).collect());
	<Rc2Migrator as OnRuntimeUpgrade>::on_runtime_upgrade();
}

/// `pair`'s signed vote for `call` in `round`.
fn vote_in_round(pair: &sr25519::Pair, call: RuntimeCall, round: u32) -> (Vote, MultiSignature) {
	let payload =
		ManagerMultisigVote::<Test>::new(MultiSigner::Sr25519(pair.public()), call, round);
	let sig = MultiSignature::Sr25519(pair.sign(&payload.encode_with_bytes_wrapper()));
	(Box::new(payload), sig)
}

/// `pair`'s signed vote for `call` in the current round.
fn vote(pair: &sr25519::Pair, call: RuntimeCall) -> (Vote, MultiSignature) {
	vote_in_round(pair, call, ManagerMultisigRound::<Test>::get())
}

fn submit((payload, sig): (Vote, MultiSignature)) -> DispatchResult {
	Rc2Migrator::vote_manager_multisig(RuntimeOrigin::none(), payload, sig)
}

/// What the transaction pool says about a vote.
fn pool((payload, sig): &(Vote, MultiSignature)) -> TransactionValidity {
	ManagerMultisig::<Test>::validate_unsigned(payload, sig)
}

/// A manager call, distinguishable by `max`.
fn set_max(max: u128) -> RuntimeCall {
	RuntimeCall::Rc2Migrator(Call::<Test>::set_max_ti_correction { max })
}

#[test]
fn the_manager_multisig_drives_the_machine_once_its_threshold_is_met() {
	new_test_ext().execute_with(|| {
		setup();
		let (alice, alice_id) = member(1);
		let (bob, _) = member(2);

		// GIVEN a seeded round and a scheduled migration.
		assert_eq!(ManagerMultisigRound::<Test>::get(), MultisigStartRound::get());
		let start = now_ms() + 5 * BLOCK_TIME_MS;
		assert_ok!(Rc2Migrator::schedule_migration(
			RuntimeOrigin::root(),
			start,
			WARM_UP,
			COOL_OFF,
			MAX_TI_CORRECTION
		));
		let cancel = RuntimeCall::Rc2Migrator(Call::<Test>::cancel_migration {});

		// WHEN one member votes to cancel. THEN the vote is recorded and nothing is dispatched.
		assert_ok!(submit(vote(&alice, cancel.clone())));
		assert_stage(Stage::Scheduled { start });
		assert_eq!(ManagerMultisigs::<Test>::get(&cancel), vec![alice_id]);
		System::assert_has_event(Event::ManagerMultisigVoted { votes: 1 }.into());

		// WHEN the same member votes again for the same call. THEN it is refused.
		assert_noop!(submit(vote(&alice, cancel.clone())), Error::<Test>::DuplicateVote);

		// WHEN a second member votes. THEN the call is dispatched as the multisig, which the
		// pallet accepts as the manager, and the round ends.
		assert_ok!(submit(vote(&bob, cancel.clone())));
		assert_stage(Stage::Pending);
		System::assert_has_event(Event::ManagerMultisigDispatched { res: Ok(()) }.into());
		assert_eq!(ManagerMultisigRound::<Test>::get(), MultisigStartRound::get() + 1);
		assert_eq!(ManagerMultisigs::<Test>::iter().count(), 0);
		assert_eq!(ManagerVotesInCurrentRound::<Test>::iter().count(), 0);

		// WHEN a vote from the previous round arrives. THEN it is refused as stale.
		let stale = vote_in_round(&alice, cancel, MultisigStartRound::get());
		assert_eq!(pool(&stale), Err(InvalidTransaction::Stale.into()));
		assert_noop!(submit(stale), Error::<Test>::UnsignedValidationFailed);
	});
}

#[test]
#[allow(deprecated)]
fn only_members_with_a_valid_signature_may_vote() {
	use frame_support::pallet_prelude::ValidateUnsigned;

	new_test_ext().execute_with(|| {
		setup();
		let (alice, _) = member(1);
		let (mallory, _) = member(9); // not a member

		// WHEN a non-member votes. THEN it is refused.
		let outsider = vote(&mallory, set_max(1));
		assert_eq!(pool(&outsider), Err(InvalidTransaction::BadSigner.into()));
		assert_noop!(submit(outsider), Error::<Test>::UnsignedValidationFailed);

		// WHEN a member's vote carries somebody else's signature. THEN it is refused.
		let (payload, sig) = vote(&alice, set_max(1));
		let forged = MultiSignature::Sr25519(mallory.sign(&payload.encode_with_bytes_wrapper()));
		let forged = (payload.clone(), forged);
		assert_eq!(pool(&forged), Err(InvalidTransaction::BadProof.into()));
		assert_noop!(submit(forged), Error::<Test>::UnsignedValidationFailed);

		// WHEN a member's vote is submitted signed. THEN it is refused: the call is unsigned only.
		assert_noop!(
			Rc2Migrator::vote_manager_multisig(
				RuntimeOrigin::signed(ALICE),
				payload.clone(),
				sig.clone()
			),
			BadOrigin
		);

		// WHEN the pool validates the pallet's calls. THEN only a valid vote is let in.
		let source = TransactionSource::External;
		assert_ok!(Rc2Migrator::validate_unsigned(
			source,
			&Call::vote_manager_multisig { payload, sig }
		));
		assert_eq!(
			Rc2Migrator::validate_unsigned(source, &Call::cancel_migration {}),
			Err(InvalidTransaction::Call.into())
		);
	});
}

#[test]
fn votes_per_round_are_capped_and_reset_on_dispatch() {
	new_test_ext().execute_with(|| {
		setup();
		let (alice, alice_id) = member(1);
		let (bob, _) = member(2);

		// GIVEN a member that cast every vote it has this round, each for a different call.
		let cap = MultisigMaxVotesPerRound::get();
		for max in 1..=cap {
			assert_ok!(submit(vote(&alice, set_max(max.into()))));
		}
		assert_eq!(ManagerVotesInCurrentRound::<Test>::get(&alice_id), cap);

		// WHEN it votes once more. THEN it is refused.
		let extra = vote(&alice, set_max(99));
		assert_eq!(pool(&extra), Err(InvalidTransaction::Stale.into()));
		assert_noop!(submit(extra), Error::<Test>::UnsignedValidationFailed);

		// WHEN another member completes one of its calls. THEN that call is dispatched, the round
		// ends, and the member can vote again.
		assert_ok!(submit(vote(&bob, set_max(2))));
		assert_eq!(MaxTiCorrection::<Test>::get(), 2);
		assert_eq!(ManagerVotesInCurrentRound::<Test>::get(&alice_id), 0);
		assert_ok!(submit(vote(&alice, set_max(99))));
	});
}

#[test]
fn a_failed_dispatch_still_ends_the_round() {
	new_test_ext().execute_with(|| {
		setup();
		let (alice, _) = member(1);
		let (bob, _) = member(2);

		// GIVEN a call the manager may not make: appointing a manager.
		let call = RuntimeCall::Rc2Migrator(Call::<Test>::set_manager { new: Some(ALICE) });

		// WHEN the threshold is met. THEN the failure is reported and the round still ends, so
		// the same votes cannot be submitted again.
		assert_ok!(submit(vote(&alice, call.clone())));
		assert_ok!(submit(vote(&bob, call)));
		System::assert_has_event(Event::ManagerMultisigDispatched { res: Err(BadOrigin) }.into());
		assert_eq!(ManagerMultisigRound::<Test>::get(), MultisigStartRound::get() + 1);
		assert_eq!(ManagerMultisigs::<Test>::iter().count(), 0);
	});
}

#[test]
fn the_runtime_upgrade_seeds_the_round_only_once() {
	new_test_ext().execute_with(|| {
		// GIVEN a chain that never ran the upgrade.
		assert_eq!(ManagerMultisigRound::<Test>::get(), 0);

		// WHEN the upgrade runs. THEN the round starts at this network's number.
		<Rc2Migrator as OnRuntimeUpgrade>::on_runtime_upgrade();
		assert_eq!(ManagerMultisigRound::<Test>::get(), MultisigStartRound::get());

		// WHEN rounds have passed and another upgrade runs. THEN the round is left alone.
		ManagerMultisigRound::<Test>::put(MultisigStartRound::get() + 3);
		<Rc2Migrator as OnRuntimeUpgrade>::on_runtime_upgrade();
		assert_eq!(ManagerMultisigRound::<Test>::get(), MultisigStartRound::get() + 3);
	});
}
