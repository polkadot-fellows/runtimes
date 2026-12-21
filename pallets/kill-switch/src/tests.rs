// Copyright (C) Parity Technologies and the various Polkadot contributors, see Contributions.md
// for a list of specific contributors.
// SPDX-License-Identifier: Apache-2.0

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use crate::{mock::*, *};
use frame_support::{assert_noop, assert_ok, traits::Hooks};
use sp_runtime::{traits::Dispatchable, DispatchError};

fn group(group: Group) -> TargetOf<Test> {
	Target::Group(group)
}

fn transfer() -> TargetOf<Test> {
	group(Group::Transfer)
}

fn burn() -> TargetOf<Test> {
	group(Group::Burn)
}

/// A single call of `Balances`.
fn call(name: &str) -> TargetOf<Test> {
	Target::Call(full_name("Balances", name))
}

fn bot() -> RuntimeOrigin {
	RuntimeOrigin::signed(BOT)
}

fn fast() -> RuntimeOrigin {
	RuntimeOrigin::signed(FAST)
}

fn wide() -> RuntimeOrigin {
	RuntimeOrigin::signed(WIDE)
}

fn fellows() -> RuntimeOrigin {
	RuntimeOrigin::signed(FELLOWS)
}

fn root() -> RuntimeOrigin {
	RuntimeOrigin::root()
}

/// The expiry list as `(end, id)`.
fn queue() -> Vec<(u64, PauseId)> {
	Expiries::<Test>::get().iter().map(|expiry| (expiry.at, expiry.id)).collect()
}

/// Whether tx-pause has `call` of `Balances` paused.
fn is_paused(call: &str) -> bool {
	pallet_tx_pause::PausedCalls::<Test>::contains_key(full_name("Balances", call))
}

/// The level and end of the pause of `target`.
fn pause_of(target: TargetOf<Test>) -> Option<(Level, Option<u64>)> {
	Pauses::<Test>::get(target).map(|pause| (pause.level, pause.until))
}

/// Moves the relay chain to `n` and runs the hook once, like a new block would.
fn run_to_relay(n: u64) {
	RelayBlock::set(n);
	System::set_block_number(System::block_number() + 1);
	KillSwitch::on_poll(System::block_number(), &mut WeightMeter::new());
}

/// Whether a signed `transfer_allow_death` gets through the call filter.
fn transfer_works() -> bool {
	let call =
		RuntimeCall::Balances(pallet_balances::Call::transfer_allow_death { dest: 5, value: 1 });
	match call.dispatch(RuntimeOrigin::signed(4)) {
		Ok(_) => true,
		Err(e) => {
			assert_eq!(e.error, frame_system::Error::<Test>::CallFiltered.into());
			false
		},
	}
}

#[test]
fn bot_can_pause_a_group() {
	new_test_ext().execute_with(|| {
		assert!(transfer_works());

		assert_ok!(KillSwitch::pause(bot(), transfer()));

		assert!(!transfer_works());
		assert_eq!(pause_of(transfer()), Some((BOT_LEVEL, Some(1 + BOT_DURATION))));
		assert_eq!(queue(), vec![(1 + BOT_DURATION, 0)]);
		System::assert_last_event(
			Event::Paused { target: transfer(), level: BOT_LEVEL, until: Some(1 + BOT_DURATION) }
				.into(),
		);
		// Other calls still work.
		assert_ok!(RuntimeCall::Balances(pallet_balances::Call::transfer_keep_alive {
			dest: 5,
			value: 1
		})
		.dispatch(RuntimeOrigin::signed(4)));
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn pause_runs_out_and_starts_a_cooldown() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(bot(), transfer()));

		run_to_relay(BOT_DURATION);
		assert!(!transfer_works());

		run_to_relay(1 + BOT_DURATION);
		assert!(transfer_works());
		assert!(Pauses::<Test>::get(transfer()).is_none());
		assert!(Expiries::<Test>::get().is_empty());
		let cooldown_until = 1 + BOT_DURATION + COOLDOWN;
		System::assert_has_event(
			Event::Expired { target: transfer(), level: BOT_LEVEL, cooldown_until }.into(),
		);
		assert_eq!(
			Cooldowns::<Test>::get(transfer()),
			Some(CooldownInfo { level: BOT_LEVEL, until: cooldown_until })
		);
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn every_level_raises_a_pause_once() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(bot(), transfer()));
		// The same level can't run it again.
		assert_noop!(KillSwitch::pause(bot(), transfer()), Error::<Test>::AlreadyPaused);

		RelayBlock::set(2);
		assert_ok!(KillSwitch::pause(fast(), transfer()));
		assert_eq!(pause_of(transfer()), Some((FAST_LEVEL, Some(2 + FAST_DURATION))));
		System::assert_last_event(
			Event::Raised { target: transfer(), level: FAST_LEVEL, until: Some(2 + FAST_DURATION) }
				.into(),
		);
		// Neither can a lower one, nor the same one again.
		assert_noop!(KillSwitch::pause(bot(), transfer()), Error::<Test>::AlreadyPaused);
		assert_noop!(KillSwitch::pause(fast(), transfer()), Error::<Test>::AlreadyPaused);

		RelayBlock::set(4);
		assert_ok!(KillSwitch::pause(wide(), transfer()));
		assert_eq!(pause_of(transfer()), Some((WIDE_LEVEL, Some(4 + WIDE_DURATION))));
		assert_noop!(KillSwitch::pause(wide(), transfer()), Error::<Test>::AlreadyPaused);

		RelayBlock::set(10);
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
		assert_eq!(pause_of(transfer()), Some((FELLOWS_LEVEL, Some(10 + FELLOWS_DURATION))));
		assert_eq!(queue(), vec![(10 + FELLOWS_DURATION, 0)]);

		// Root makes it open ended.
		assert_ok!(KillSwitch::pause(root(), transfer()));
		assert_eq!(pause_of(transfer()), Some((ROOT_LEVEL, None)));
		assert!(Expiries::<Test>::get().is_empty());
		assert_noop!(KillSwitch::pause(root(), transfer()), Error::<Test>::AlreadyPaused);

		// Same pause all along, the calls were only paused once.
		assert_eq!(Pauses::<Test>::get(transfer()).unwrap().id, 0);
		assert_eq!(PausedCalls::<Test>::get(full_name("Balances", "transfer_allow_death")), 1);
		run_to_relay(1_000);
		assert!(!transfer_works());
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn levels_can_be_skipped() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(wide(), transfer()));
		assert_eq!(pause_of(transfer()), Some((WIDE_LEVEL, Some(1 + WIDE_DURATION))));
		assert_noop!(KillSwitch::pause(fast(), transfer()), Error::<Test>::AlreadyPaused);

		assert_ok!(KillSwitch::pause(root(), burn()));
		assert_eq!(pause_of(burn()), Some((ROOT_LEVEL, None)));
	});
}

#[test]
fn raising_never_ends_a_pause_earlier() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(wide(), transfer()));
		// Governance shortened the Fellowship's pauses since.
		FellowsLength::set(3);

		RelayBlock::set(2);
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
		assert_eq!(pause_of(transfer()), Some((FELLOWS_LEVEL, Some(1 + WIDE_DURATION))));
		assert_eq!(queue(), vec![(1 + WIDE_DURATION, 0)]);
		System::assert_last_event(
			Event::Raised {
				target: transfer(),
				level: FELLOWS_LEVEL,
				until: Some(1 + WIDE_DURATION),
			}
			.into(),
		);
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn can_raise_a_pause_the_hook_has_not_ended_yet() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(bot(), transfer()));
		// The relay chain moves past the end, but the hook hasn't run yet.
		RelayBlock::set(1 + BOT_DURATION);

		assert_ok!(KillSwitch::pause(fast(), transfer()));
		assert_eq!(queue(), vec![(1 + BOT_DURATION + FAST_DURATION, 0)]);

		// The old end passes without anything happening.
		run_to_relay(2 + BOT_DURATION);
		assert!(!transfer_works());
		run_to_relay(1 + BOT_DURATION + FAST_DURATION);
		assert!(transfer_works());
		assert_eq!(Cooldowns::<Test>::get(transfer()).unwrap().level, FAST_LEVEL);
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn cooldown_stops_the_same_and_lower_levels() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(fast(), transfer()));
		run_to_relay(1 + FAST_DURATION);
		assert!(transfer_works());
		let cooldown_until = 1 + FAST_DURATION + COOLDOWN;

		// The fast track can't just start over, and the bots never even voted on it.
		assert_noop!(KillSwitch::pause(fast(), transfer()), Error::<Test>::CoolingDown);
		assert_noop!(KillSwitch::pause(bot(), transfer()), Error::<Test>::CoolingDown);
		// It only covers what ran out.
		assert_ok!(KillSwitch::pause(bot(), burn()));

		RelayBlock::set(cooldown_until - 1);
		assert_noop!(KillSwitch::pause(bot(), transfer()), Error::<Test>::CoolingDown);

		// Once it's over, the bots can pause it again, and the cooldown is cleaned up.
		RelayBlock::set(cooldown_until);
		assert_ok!(KillSwitch::pause(bot(), transfer()));
		assert!(Cooldowns::<Test>::get(transfer()).is_none());
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn higher_level_can_pause_during_cooldown() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(bot(), transfer()));
		assert_ok!(KillSwitch::pause(fast(), transfer()));
		assert_ok!(KillSwitch::pause(wide(), transfer()));
		run_to_relay(1 + WIDE_DURATION);
		assert!(transfer_works());

		// The highest level it reached counts.
		assert_eq!(Cooldowns::<Test>::get(transfer()).unwrap().level, WIDE_LEVEL);
		assert_noop!(KillSwitch::pause(wide(), transfer()), Error::<Test>::CoolingDown);

		// The full Fellowship can.
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
		let until = 1 + WIDE_DURATION + FELLOWS_DURATION;
		assert_eq!(pause_of(transfer()), Some((FELLOWS_LEVEL, Some(until))));
		// The cooldown stays for when this one is lifted.
		assert_eq!(Cooldowns::<Test>::get(transfer()).unwrap().level, WIDE_LEVEL);
		assert_ok!(KillSwitch::unpause(fellows(), transfer()));
		assert_noop!(KillSwitch::pause(wide(), transfer()), Error::<Test>::CoolingDown);
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn root_ignores_cooldowns() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
		run_to_relay(1 + FELLOWS_DURATION);
		assert!(transfer_works());

		// The Fellowship ran out too, so it has to wait.
		assert_noop!(KillSwitch::pause(fellows(), transfer()), Error::<Test>::CoolingDown);
		assert_ok!(KillSwitch::pause(root(), transfer()));
		assert!(!transfer_works());
	});
}

#[test]
fn a_new_cooldown_replaces_the_old_one() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(bot(), transfer()));
		run_to_relay(1 + BOT_DURATION);

		// The fast track takes it from there, and runs out too.
		let start = 1 + BOT_DURATION;
		assert_ok!(KillSwitch::pause(fast(), transfer()));
		run_to_relay(start + FAST_DURATION);
		assert_eq!(
			Cooldowns::<Test>::get(transfer()),
			Some(CooldownInfo { level: FAST_LEVEL, until: start + FAST_DURATION + COOLDOWN })
		);
		assert_noop!(KillSwitch::pause(fast(), transfer()), Error::<Test>::CoolingDown);
	});
}

#[test]
fn zero_cooldown_means_none() {
	new_test_ext().execute_with(|| {
		CooldownLength::set(0);
		assert_ok!(KillSwitch::pause(bot(), transfer()));
		run_to_relay(1 + BOT_DURATION);
		System::assert_has_event(
			Event::Expired {
				target: transfer(),
				level: BOT_LEVEL,
				cooldown_until: 1 + BOT_DURATION,
			}
			.into(),
		);
		assert!(Cooldowns::<Test>::get(transfer()).is_none());
		assert_ok!(KillSwitch::pause(bot(), transfer()));
	});
}

#[test]
fn a_group_on_cooldown_cant_be_paused_call_by_call() {
	new_test_ext().execute_with(|| {
		// Root lifts the Fellowship's pause of `Money`, so the Fellowship is on cooldown for it.
		assert_ok!(KillSwitch::pause(fellows(), group(Group::Money)));
		assert_ok!(KillSwitch::unpause(root(), group(Group::Money)));

		// Its calls can't be paused one by one instead.
		for name in ["transfer_allow_death", "burn"] {
			assert_noop!(KillSwitch::pause(fellows(), call(name)), Error::<Test>::CoolingDown);
		}
		// A call that isn't in it still can, and Root can do anything.
		assert_ok!(KillSwitch::pause(fellows(), call("force_transfer")));
		assert_ok!(KillSwitch::pause(root(), call("burn")));
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn a_call_counts_every_group_it_is_in() {
	new_test_ext().execute_with(|| {
		// `transfer_allow_death` is in `Transfer` and `Money`. The Fellowship's pause of
		// `Transfer` runs out.
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
		run_to_relay(1 + FELLOWS_DURATION);
		assert!(transfer_works());

		assert_noop!(
			KillSwitch::pause(fellows(), call("transfer_allow_death")),
			Error::<Test>::CoolingDown
		);
		// `burn` isn't in `Transfer`.
		assert_ok!(KillSwitch::pause(fellows(), call("burn")));

		// Once the cooldown is over, it can, and the group's cooldown is cleaned up.
		RelayBlock::set(1 + FELLOWS_DURATION + COOLDOWN);
		assert_ok!(KillSwitch::pause(fellows(), call("transfer_allow_death")));
		assert!(Cooldowns::<Test>::get(transfer()).is_none());
	});
}

#[test]
fn turning_the_cooldown_off_drops_old_ones() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(bot(), transfer()));
		run_to_relay(1 + BOT_DURATION);
		assert_eq!(Cooldowns::<Test>::get(transfer()).unwrap().level, BOT_LEVEL);

		CooldownLength::set(0);
		assert_ok!(KillSwitch::pause(fast(), transfer()));
		assert_ok!(KillSwitch::unpause(fellows(), transfer()));

		// The event says there's no cooldown, and there isn't.
		assert!(Cooldowns::<Test>::get(transfer()).is_none());
		assert_ok!(KillSwitch::pause(bot(), transfer()));
	});
}

#[test]
fn unpause_cools_down_the_levels_below() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(fast(), transfer()));
		assert_ok!(KillSwitch::unpause(fellows(), transfer()));
		assert!(transfer_works());
		assert!(Expiries::<Test>::get().is_empty());
		let cooldown_until = 1 + COOLDOWN;
		System::assert_has_event(
			Event::Unpaused { target: transfer(), level: FELLOWS_LEVEL, cooldown_until }.into(),
		);

		// Nobody below the Fellowship can pause it again against that decision.
		for origin in [bot(), fast(), wide()] {
			assert_noop!(KillSwitch::pause(origin, transfer()), Error::<Test>::CoolingDown);
		}
		// The Fellowship itself can.
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
		assert_ok!(KillSwitch::unpause(fellows(), transfer()));

		RelayBlock::set(cooldown_until);
		assert_ok!(KillSwitch::pause(bot(), transfer()));
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn fellowship_can_clear_a_cooldown_after_a_false_positive() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(fast(), transfer()));
		assert_ok!(KillSwitch::unpause(fellows(), transfer()));
		assert_noop!(KillSwitch::pause(bot(), transfer()), Error::<Test>::CoolingDown);

		assert_ok!(KillSwitch::clear_cooldown(fellows(), transfer()));
		System::assert_last_event(
			Event::CooldownCleared { target: transfer(), level: FELLOWS_LEVEL }.into(),
		);
		assert!(Cooldowns::<Test>::get(transfer()).is_none());
		assert_ok!(KillSwitch::pause(bot(), transfer()));
	});
}

#[test]
fn clearing_a_cooldown_needs_a_higher_level() {
	new_test_ext().execute_with(|| {
		assert_noop!(KillSwitch::clear_cooldown(fellows(), transfer()), Error::<Test>::NoCooldown);

		// The Fellowship's own pause ran out, so it's on the cooldown itself.
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
		run_to_relay(1 + FELLOWS_DURATION);
		assert_noop!(KillSwitch::clear_cooldown(fellows(), transfer()), Error::<Test>::LevelTooLow);
		for origin in [bot(), fast(), wide(), RuntimeOrigin::signed(1)] {
			assert_noop!(KillSwitch::clear_cooldown(origin, transfer()), DispatchError::BadOrigin);
		}

		assert_ok!(KillSwitch::clear_cooldown(root(), transfer()));
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
	});
}

#[test]
fn root_unpause_cools_down_the_fellowship() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
		assert_ok!(KillSwitch::unpause(root(), transfer()));
		assert_eq!(
			Cooldowns::<Test>::get(transfer()),
			Some(CooldownInfo { level: ROOT_LEVEL - 1, until: 1 + COOLDOWN })
		);
		assert_noop!(KillSwitch::pause(fellows(), transfer()), Error::<Test>::CoolingDown);
		assert_ok!(KillSwitch::pause(root(), transfer()));
	});
}

#[test]
fn fellowship_can_renew_its_own_pause() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
		assert_eq!(queue(), vec![(1 + FELLOWS_DURATION, 0)]);

		RelayBlock::set(15);
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
		assert_eq!(pause_of(transfer()), Some((FELLOWS_LEVEL, Some(15 + FELLOWS_DURATION))));
		assert_eq!(queue(), vec![(15 + FELLOWS_DURATION, 0)]);
		System::assert_last_event(
			Event::Raised {
				target: transfer(),
				level: FELLOWS_LEVEL,
				until: Some(15 + FELLOWS_DURATION),
			}
			.into(),
		);

		// The old end passes without anything happening.
		run_to_relay(1 + FELLOWS_DURATION);
		assert!(!transfer_works());
		run_to_relay(15 + FELLOWS_DURATION);
		assert!(transfer_works());
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn fellowship_cant_renew_a_pause_that_ran_out() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
		// The pause is due, but the hook hasn't ended it yet.
		RelayBlock::set(1 + FELLOWS_DURATION);
		assert!(Pauses::<Test>::get(transfer()).is_some());

		// Too late to renew, it counts as ran out.
		assert_noop!(KillSwitch::pause(fellows(), transfer()), Error::<Test>::CoolingDown);
		// A higher level can still take it over.
		assert_ok!(KillSwitch::pause(root(), transfer()));
		assert_eq!(pause_of(transfer()), Some((ROOT_LEVEL, None)));
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn fellowship_renews_up_to_the_last_block() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
		RelayBlock::set(FELLOWS_DURATION);
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
		assert_eq!(pause_of(transfer()), Some((FELLOWS_LEVEL, Some(2 * FELLOWS_DURATION))));
	});
}

#[test]
fn only_renewable_levels_renew() {
	new_test_ext().execute_with(|| {
		for (origin, target) in
			[(bot(), transfer()), (fast(), burn()), (wide(), group(Group::Money))]
		{
			assert_ok!(KillSwitch::pause(origin.clone(), target.clone()));
			assert_noop!(KillSwitch::pause(origin, target), Error::<Test>::AlreadyPaused);
		}
		assert_ok!(KillSwitch::pause(root(), group(Group::SetBalance)));
		assert_noop!(
			KillSwitch::pause(root(), group(Group::SetBalance)),
			Error::<Test>::AlreadyPaused
		);
	});
}

#[test]
fn unpause_needs_a_high_enough_level() {
	new_test_ext().execute_with(|| {
		assert_noop!(KillSwitch::unpause(fellows(), transfer()), Error::<Test>::NotPaused);

		assert_ok!(KillSwitch::pause(wide(), transfer()));
		// The fast tracks can only pause.
		for origin in [bot(), fast(), wide(), RuntimeOrigin::signed(1), RuntimeOrigin::none()] {
			assert_noop!(KillSwitch::unpause(origin, transfer()), DispatchError::BadOrigin);
		}
		assert_ok!(KillSwitch::unpause(fellows(), transfer()));

		// The Fellowship can lift its own pauses, but not Root's.
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
		assert_ok!(KillSwitch::unpause(fellows(), transfer()));
		assert_ok!(KillSwitch::pause(root(), transfer()));
		assert_noop!(KillSwitch::unpause(fellows(), transfer()), Error::<Test>::LevelTooLow);
		assert_ok!(KillSwitch::unpause(root(), transfer()));
		assert!(transfer_works());
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn zero_duration_turns_a_level_off() {
	new_test_ext().execute_with(|| {
		// That's the runtime's call, the mock refuses the origin then.
		FastLength::set(0);
		assert_noop!(KillSwitch::pause(fast(), transfer()), DispatchError::BadOrigin);

		// Not for raising either.
		assert_ok!(KillSwitch::pause(bot(), transfer()));
		assert_noop!(KillSwitch::pause(fast(), transfer()), DispatchError::BadOrigin);
		// The others still work.
		assert_ok!(KillSwitch::pause(wide(), transfer()));
	});
}

#[test]
fn low_levels_only_pause_groups() {
	new_test_ext().execute_with(|| {
		for origin in [bot(), fast(), wide()] {
			assert_noop!(
				KillSwitch::pause(origin, call("transfer_allow_death")),
				DispatchError::BadOrigin
			);
		}
		assert_ok!(KillSwitch::pause(fellows(), call("transfer_allow_death")));
		assert!(!transfer_works());
		assert_eq!(
			pause_of(call("transfer_allow_death")),
			Some((FELLOWS_LEVEL, Some(1 + FELLOWS_DURATION)))
		);
		assert_ok!(KillSwitch::pause(root(), call("burn")));
		assert!(is_paused("burn"));
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn fails_to_pause() {
	new_test_ext().execute_with(|| {
		// Not a target.
		assert_noop!(KillSwitch::pause(bot(), group(Group::Unknown)), Error::<Test>::NotPausable);
		// A target, but tx-pause refuses its call.
		assert_noop!(
			KillSwitch::pause(bot(), group(Group::Whitelisted)),
			Error::<Test>::NotPausable
		);
		// The kill switch can never be paused.
		assert_noop!(
			KillSwitch::pause(bot(), group(Group::KillSwitchCall)),
			Error::<Test>::NotPausable
		);
		assert_noop!(
			KillSwitch::pause(root(), group(Group::KillSwitchCall)),
			Error::<Test>::NotPausable
		);
		// Nobody else can pause.
		assert_noop!(
			KillSwitch::pause(RuntimeOrigin::signed(1), transfer()),
			DispatchError::BadOrigin
		);
		assert_noop!(
			KillSwitch::pause(RuntimeOrigin::none(), transfer()),
			DispatchError::BadOrigin
		);
	});
}

#[test]
fn fails_to_pause_single_call() {
	new_test_ext().execute_with(|| {
		// Doesn't exist.
		assert_noop!(
			KillSwitch::pause(fellows(), call("no_such_call")),
			Error::<Test>::InvalidCall
		);
		assert_noop!(
			KillSwitch::pause(fellows(), Target::Call(full_name("NoSuchPallet", "transfer"))),
			Error::<Test>::InvalidCall
		);
		// Exists, but tx-pause never pauses it.
		assert_noop!(
			KillSwitch::pause(fellows(), call("transfer_keep_alive")),
			Error::<Test>::NotPausable
		);
		assert_noop!(
			KillSwitch::pause(root(), Target::Call(full_name("KillSwitch", "unpause"))),
			Error::<Test>::NotPausable
		);
	});
}

#[test]
fn tx_pause_origins_are_disabled() {
	new_test_ext().execute_with(|| {
		let call = full_name("Balances", "transfer_allow_death");
		assert_noop!(TxPause::pause(root(), call.clone()), DispatchError::BadOrigin);
		assert_ok!(KillSwitch::pause(bot(), transfer()));
		assert_noop!(TxPause::unpause(root(), call), DispatchError::BadOrigin);
	});
}

#[test]
fn expires_when_relay_block_skips() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(fast(), transfer()));
		// Due at 6. Jump straight from 1 to 9.
		run_to_relay(9);
		assert!(transfer_works());
		assert!(Pauses::<Test>::get(transfer()).is_none());
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn one_limit_for_groups_and_calls() {
	new_test_ext().execute_with(|| {
		for g in <Test as Config>::Groups::all() {
			assert_ok!(KillSwitch::pause(bot(), group(g)));
		}
		assert_ok!(KillSwitch::pause(fellows(), call("upgrade_accounts")));
		assert_ok!(KillSwitch::pause(fellows(), call("burn")));
		assert_eq!(Expiries::<Test>::get().len() as u32, MAX_ACTIVE_PAUSES);

		// The list is full.
		assert_noop!(
			KillSwitch::pause(fellows(), call("force_transfer")),
			Error::<Test>::TooManyPauses
		);
		// Root's pauses never end, so they don't need a slot.
		assert_ok!(KillSwitch::pause(root(), call("force_transfer")));
		// A full list doesn't stop a pause from being raised.
		assert_ok!(KillSwitch::pause(fast(), transfer()));
		assert_ok!(KillSwitch::pause(fellows(), call("burn")));

		// Root taking one over frees its slot.
		assert_ok!(KillSwitch::pause(root(), call("burn")));
		assert_eq!(Expiries::<Test>::get().len() as u32, MAX_ACTIVE_PAUSES - 1);
		assert_ok!(KillSwitch::pause(fellows(), call("transfer_all")));
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn finds_its_expiry_among_pauses_ending_together() {
	new_test_ext().execute_with(|| {
		for target in [transfer(), burn(), group(Group::ForceTransfer)] {
			assert_ok!(KillSwitch::pause(bot(), target));
		}
		let end = 1 + BOT_DURATION;
		assert_eq!(queue(), vec![(end, 0), (end, 1), (end, 2)]);

		assert_ok!(KillSwitch::unpause(fellows(), burn()));
		assert_eq!(queue(), vec![(end, 0), (end, 2)]);
		// Raising one moves it out of the run and leaves the others in order.
		assert_ok!(KillSwitch::pause(fast(), transfer()));
		assert_eq!(queue(), vec![(end, 2), (1 + FAST_DURATION, 0)]);
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn groups_of_finds_every_group_with_the_call() {
	new_test_ext().execute_with(|| {
		let groups_of = |call| <Test as Config>::Groups::groups_of(&full_name("Balances", call));
		assert_eq!(groups_of("transfer_allow_death"), vec![Group::Transfer, Group::Money]);
		assert!(groups_of("upgrade_accounts").is_empty());
	});
}

#[test]
fn shared_calls_stay_paused() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(bot(), transfer()));
		// `Money` also pauses `transfer_allow_death`, which is already paused.
		assert_ok!(KillSwitch::pause(bot(), group(Group::Money)));
		assert!(is_paused("burn"));
		assert_eq!(PausedCalls::<Test>::get(full_name("Balances", "transfer_allow_death")), 2);

		// `Money` still holds it.
		assert_ok!(KillSwitch::unpause(fellows(), transfer()));
		assert!(!transfer_works());
		assert_ok!(KillSwitch::do_try_state());

		assert_ok!(KillSwitch::unpause(fellows(), group(Group::Money)));
		assert!(transfer_works());
		assert!(!is_paused("burn"));
		assert_eq!(PausedCalls::<Test>::iter().count(), 0);
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn pause_lifts_what_it_paused_after_an_upgrade() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(bot(), group(Group::Money)));
		// The runtime now says `Money` is `transfer_allow_death` and `force_transfer`.
		MoneyUpgraded::set(true);

		assert_ok!(KillSwitch::unpause(fellows(), group(Group::Money)));
		assert!(transfer_works());
		assert!(!is_paused("burn"));
		assert!(!is_paused("force_transfer"));
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn lists_pause_groups() {
	new_test_ext().execute_with(|| {
		let groups = KillSwitch::pause_groups();
		assert_eq!(groups.len(), <Test as Config>::Groups::all().len());
		let money = groups.iter().find(|info| info.group == Group::Money).unwrap();
		assert_eq!(
			money.calls,
			vec![full_name("Balances", "transfer_allow_death"), full_name("Balances", "burn")]
		);
	});
}

#[test]
fn pause_groups_is_a_view_function() {
	use codec::Encode;
	use frame_support::view_functions::ViewFunction;

	new_test_ext().execute_with(|| {
		let output =
			Test::execute_view_function(PauseGroupsViewFunction::<Test>::id(), vec![]).unwrap();
		assert_eq!(output, KillSwitch::pause_groups().encode());
	});
}

#[test]
fn on_poll_spreads_work_over_blocks() {
	new_test_ext().execute_with(|| {
		for target in [group(Group::Transfer), group(Group::ForceTransfer), group(Group::Burn)] {
			assert_ok!(KillSwitch::pause(bot(), target));
		}
		RelayBlock::set(20);

		// Room for two of the three.
		let weight = <() as WeightInfo>::on_poll_base()
			.saturating_add(<() as WeightInfo>::on_poll_expire().saturating_mul(2));
		KillSwitch::on_poll(2, &mut WeightMeter::with_limit(weight));
		assert_eq!(Pauses::<Test>::iter().count(), 1);
		assert_eq!(Expiries::<Test>::get().len(), 1);
		assert_ok!(KillSwitch::do_try_state());

		KillSwitch::on_poll(3, &mut WeightMeter::new());
		assert_eq!(Pauses::<Test>::iter().count(), 0);
		assert!(Expiries::<Test>::get().is_empty());
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn on_poll_respects_weight_limit() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(bot(), transfer()));
		RelayBlock::set(20);

		KillSwitch::on_poll(2, &mut WeightMeter::with_limit(Weight::zero()));
		assert!(Pauses::<Test>::get(transfer()).is_some());

		KillSwitch::on_poll(3, &mut WeightMeter::new());
		assert!(Pauses::<Test>::get(transfer()).is_none());
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn expiry_queue_is_cleaned_up() {
	new_test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(bot(), transfer()));
		assert_ok!(KillSwitch::pause(fast(), burn()));
		assert_eq!(queue(), vec![(1 + BOT_DURATION, 0), (1 + FAST_DURATION, 1)]);

		// Raising moves it to its new place in the list.
		assert_ok!(KillSwitch::pause(wide(), transfer()));
		assert_eq!(queue(), vec![(1 + FAST_DURATION, 1), (1 + WIDE_DURATION, 0)]);

		assert_ok!(KillSwitch::unpause(fellows(), transfer()));
		assert_eq!(queue(), vec![(1 + FAST_DURATION, 1)]);
		assert_ok!(KillSwitch::unpause(fellows(), burn()));
		assert!(Expiries::<Test>::get().is_empty());
		assert_ok!(KillSwitch::do_try_state());
	});
}

#[test]
fn expiry_survives_ids_moving_on() {
	new_test_ext().execute_with(|| {
		// A pause that ends early, between two that end later.
		assert_ok!(KillSwitch::pause(fast(), transfer()));
		RelayBlock::set(3);
		assert_ok!(KillSwitch::pause(fellows(), call("burn")));
		assert_ok!(KillSwitch::unpause(fellows(), transfer()));
		assert_ok!(KillSwitch::pause(fellows(), transfer()));
		// The new pause of `transfer` got a new id.
		assert_eq!(Pauses::<Test>::get(transfer()).unwrap().id, 2);

		run_to_relay(3 + FELLOWS_DURATION);
		assert!(transfer_works());
		assert!(!is_paused("burn"));
		assert!(Pauses::<Test>::iter().next().is_none());
		assert_eq!(PauseTargets::<Test>::iter().count(), 0);
		assert_ok!(KillSwitch::do_try_state());
	});
}
