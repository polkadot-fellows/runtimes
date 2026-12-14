// Copyright (C) Parity Technologies (UK) Ltd.
// SPDX-License-Identifier: Apache-2.0

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// 	http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Runtime tests for the kill switch and the tx-pause instance behind it.

use asset_hub_polkadot_runtime::{
	dynamic_params::kill_switch::{
		BotPauseDuration, Cooldown, FastPauseDuration, FellowshipPauseDuration, WidePauseDuration,
	},
	kill_switch::{
		KillSwitchGroup, BOT_LEVEL, CONFIRM_LEVEL, FELLOWSHIP_LEVEL, RESPONDERS_LEVEL, ROOT_LEVEL,
	},
	xcm_config::{FellowshipLocation, KillSwitchTracks, WaivedLocations, XcmConfig},
	AllPalletsWithoutSystem, KillSwitch, Runtime, RuntimeCall, RuntimeOrigin, SessionKeys, TxPause,
};
use asset_test_utils::{ExtBuilder, RuntimeHelper};
use authority_discovery_primitives::AuthorityId as AuthorityDiscoveryId;
use cumulus_pallet_parachain_system::RelaychainDataProvider;
use frame_support::{
	assert_noop, assert_ok,
	traits::{Contains, Get, Hooks},
	weights::WeightMeter,
};
use pallet_kill_switch::{Error, Level, Pauses, Target, TargetOf};
use parachains_common::{AccountId, AssetHubPolkadotAuraId as AuraId};
use polkadot_runtime_constants::{system_parachain::COLLECTIVES_ID, xcm::body::KILL_SWITCH_INDEX};
use sp_runtime::{
	traits::{BlockNumberProvider, Dispatchable},
	DispatchError,
};
use system_parachains_constants::polkadot::currency::UNITS;
use xcm::latest::prelude::*;

const ALICE: [u8; 32] = [1u8; 32];
const BOB: [u8; 32] = [2u8; 32];

type TestRuntimeHelper = RuntimeHelper<Runtime, AllPalletsWithoutSystem>;

fn test_ext() -> sp_io::TestExternalities {
	let mut ext = ExtBuilder::<Runtime>::default()
		.with_tracing()
		.with_collators(vec![AccountId::from(ALICE)])
		.with_session_keys(vec![(
			AccountId::from(ALICE),
			AccountId::from(ALICE),
			SessionKeys {
				aura: AuraId::from(sp_core::ed25519::Public::from_raw(ALICE)),
				authority_discovery: AuthorityDiscoveryId::from(
					sp_core::sr25519::Public::from_raw(ALICE),
				),
			},
		)])
		.build();
	ext.execute_with(|| set_relay_block(1));
	ext
}

fn set_relay_block(n: u32) {
	RelaychainDataProvider::<Runtime>::set_block_number(n);
}

fn relay_block() -> u32 {
	RelaychainDataProvider::<Runtime>::current_block_number()
}

/// Runs the kill switch's hook once, like a new block would.
fn run_hook() {
	KillSwitch::on_poll(1, &mut WeightMeter::new());
}

fn asset_transfer() -> RuntimeCall {
	RuntimeCall::Assets(pallet_assets::Call::transfer {
		id: 1u32.into(),
		target: AccountId::from(BOB).into(),
		amount: 1,
	})
}

fn balance_transfer() -> RuntimeCall {
	RuntimeCall::Balances(pallet_balances::Call::transfer_allow_death {
		dest: AccountId::from(BOB).into(),
		value: UNITS,
	})
}

/// Whether the call filter stops `call` from Alice.
fn is_filtered(call: RuntimeCall) -> bool {
	match call.dispatch(TestRuntimeHelper::origin_of(AccountId::from(ALICE))) {
		Ok(_) => false,
		Err(e) => e.error == frame_system::Error::<Runtime>::CallFiltered.into(),
	}
}

/// Where a kill switch track on Collectives sends from.
fn track_location(level: u128) -> Location {
	Location::new(
		1,
		[
			Parachain(COLLECTIVES_ID),
			Plurality { id: BodyId::Index(KILL_SWITCH_INDEX), part: BodyPart::Voice },
			GeneralIndex(level),
		],
	)
}

fn track(level: Level) -> RuntimeOrigin {
	pallet_xcm::Origin::Xcm(track_location(level.into())).into()
}

fn fellowship() -> RuntimeOrigin {
	let voice = FellowshipLocation::get()
		.pushed_with_interior(Plurality { id: BodyId::Technical, part: BodyPart::Voice })
		.unwrap();
	pallet_xcm::Origin::Xcm(voice).into()
}

fn root() -> RuntimeOrigin {
	TestRuntimeHelper::root_origin()
}

fn group(group: KillSwitchGroup) -> TargetOf<Runtime> {
	Target::Group(group)
}

fn transfers() -> TargetOf<Runtime> {
	group(KillSwitchGroup::AssetTransfers)
}

fn single_call(pallet: &str, call: &str) -> TargetOf<Runtime> {
	Target::Call((
		pallet.as_bytes().to_vec().try_into().unwrap(),
		call.as_bytes().to_vec().try_into().unwrap(),
	))
}

/// The level and end of the pause of `target`.
fn pause_of(target: TargetOf<Runtime>) -> Option<(Level, Option<u32>)> {
	Pauses::<Runtime>::get(target).map(|pause| (pause.level, pause.until))
}

#[test]
fn bots_pause_for_an_hour() {
	test_ext().execute_with(|| {
		assert!(!is_filtered(asset_transfer()));

		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), transfers()));

		assert!(is_filtered(asset_transfer()));
		// Pool LP tokens too.
		let lp_transfer = RuntimeCall::PoolAssets(pallet_assets::Call::transfer {
			id: 0,
			target: AccountId::from(BOB).into(),
			amount: 1,
		});
		assert!(is_filtered(lp_transfer));
		// Wrapping it doesn't help.
		let batch =
			RuntimeCall::Utility(pallet_utility::Call::batch_all { calls: vec![asset_transfer()] });
		assert!(is_filtered(batch));
		// Other calls still go through.
		assert!(!is_filtered(balance_transfer()));

		let hour = polkadot_runtime_constants::time::HOURS;
		assert_eq!(BotPauseDuration::get(), hour);
		assert_eq!(pause_of(transfers()), Some((BOT_LEVEL, Some(1 + hour))));
	});
}

#[test]
fn every_level_raises_the_pause_once() {
	test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), transfers()));

		set_relay_block(10);
		assert_ok!(KillSwitch::pause(track(RESPONDERS_LEVEL), transfers()));
		assert_eq!(
			pause_of(transfers()),
			Some((RESPONDERS_LEVEL, Some(10 + FastPauseDuration::get())))
		);
		assert_noop!(
			KillSwitch::pause(track(BOT_LEVEL), transfers()),
			Error::<Runtime>::AlreadyPaused
		);
		assert_noop!(
			KillSwitch::pause(track(RESPONDERS_LEVEL), transfers()),
			Error::<Runtime>::AlreadyPaused
		);

		set_relay_block(20);
		assert_ok!(KillSwitch::pause(track(CONFIRM_LEVEL), transfers()));
		assert_eq!(
			pause_of(transfers()),
			Some((CONFIRM_LEVEL, Some(20 + WidePauseDuration::get())))
		);
		assert_noop!(
			KillSwitch::pause(track(CONFIRM_LEVEL), transfers()),
			Error::<Runtime>::AlreadyPaused
		);

		set_relay_block(30);
		assert_ok!(KillSwitch::pause(fellowship(), transfers()));
		assert_eq!(
			pause_of(transfers()),
			Some((FELLOWSHIP_LEVEL, Some(30 + FellowshipPauseDuration::get())))
		);
		// The Fellowship can renew its own, for a fix that takes longer than a week.
		set_relay_block(40);
		assert_ok!(KillSwitch::pause(fellowship(), transfers()));
		assert_eq!(
			pause_of(transfers()),
			Some((FELLOWSHIP_LEVEL, Some(40 + FellowshipPauseDuration::get())))
		);

		assert_ok!(KillSwitch::pause(root(), transfers()));
		assert_eq!(pause_of(transfers()), Some((ROOT_LEVEL, None)));
	});
}

#[test]
fn tracks_can_pause_single_calls_from_the_groups() {
	test_ext().execute_with(|| {
		// As targeted as possible: just the one call, out of a group.
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), single_call("Assets", "transfer")));
		assert!(is_filtered(asset_transfer()));
		assert!(!is_filtered(balance_transfer()));

		// Not a call that's in no group, like the admin calls other governance tracks use to
		// respond. Those take the Fellowship.
		for (pallet, call) in [
			("Staking", "cancel_deferred_slash"),
			("Psm", "set_asset_status"),
			("Balances", "transfer_allow_death"),
		] {
			for level in [BOT_LEVEL, RESPONDERS_LEVEL, CONFIRM_LEVEL] {
				assert_noop!(
					KillSwitch::pause(track(level), single_call(pallet, call)),
					DispatchError::BadOrigin
				);
			}
		}
		assert_ok!(KillSwitch::pause(
			fellowship(),
			single_call("Staking", "cancel_deferred_slash")
		));

		// And not a call whose group the Fellowship just lifted.
		assert_ok!(KillSwitch::pause(track(RESPONDERS_LEVEL), group(KillSwitchGroup::PsmMint)));
		assert_ok!(KillSwitch::unpause(fellowship(), group(KillSwitchGroup::PsmMint)));
		assert_noop!(
			KillSwitch::pause(track(BOT_LEVEL), single_call("Psm", "mint")),
			Error::<Runtime>::CoolingDown
		);
	});
}

#[test]
fn only_the_fellowship_and_root_lift_pauses() {
	test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(track(CONFIRM_LEVEL), transfers()));
		for origin in [
			track(BOT_LEVEL),
			track(RESPONDERS_LEVEL),
			track(CONFIRM_LEVEL),
			TestRuntimeHelper::origin_of(AccountId::from(ALICE)),
		] {
			assert_noop!(KillSwitch::unpause(origin, transfers()), DispatchError::BadOrigin);
		}
		assert_ok!(KillSwitch::unpause(fellowship(), transfers()));
		assert!(!is_filtered(asset_transfer()));
		// The bots and the fast tracks can't pause it again against that.
		for level in [BOT_LEVEL, RESPONDERS_LEVEL, CONFIRM_LEVEL] {
			assert_noop!(
				KillSwitch::pause(track(level), transfers()),
				Error::<Runtime>::CoolingDown
			);
		}

		// Not one Root started.
		assert_ok!(KillSwitch::pause(root(), transfers()));
		assert_noop!(KillSwitch::unpause(fellowship(), transfers()), Error::<Runtime>::LevelTooLow);
		assert_ok!(KillSwitch::unpause(root(), transfers()));
	});
}

#[test]
fn a_pause_that_runs_out_cools_down() {
	test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), transfers()));
		assert_ok!(KillSwitch::pause(track(RESPONDERS_LEVEL), transfers()));
		let until = pause_of(transfers()).unwrap().1.unwrap();

		set_relay_block(until);
		run_hook();
		assert!(!is_filtered(asset_transfer()));

		// Neither the bots nor the first track can start over.
		for level in [BOT_LEVEL, RESPONDERS_LEVEL] {
			assert_noop!(
				KillSwitch::pause(track(level), transfers()),
				Error::<Runtime>::CoolingDown
			);
		}
		// The next track up can.
		assert_ok!(KillSwitch::pause(track(CONFIRM_LEVEL), transfers()));
		assert_ok!(KillSwitch::unpause(fellowship(), transfers()));

		// After the cooldown, the bots can again.
		set_relay_block(until + Cooldown::get());
		assert_eq!(relay_block(), until + 7 * polkadot_runtime_constants::time::DAYS);
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), transfers()));
	});
}

#[test]
fn only_the_three_tracks_are_tracks() {
	test_ext().execute_with(|| {
		for level in [BOT_LEVEL, RESPONDERS_LEVEL, CONFIRM_LEVEL] {
			assert_eq!(KillSwitchTracks::level(&track_location(level.into())), Some(level));
		}
		// Not a level the tracks have.
		for level in [0, 4, 255, 256] {
			assert_eq!(KillSwitchTracks::level(&track_location(level)), None);
			assert_noop!(
				KillSwitch::pause(
					pallet_xcm::Origin::Xcm(track_location(level)).into(),
					transfers()
				),
				DispatchError::BadOrigin
			);
		}
		// The same body on another chain, or without a level.
		let elsewhere = Location::new(
			1,
			[
				Parachain(2000),
				Plurality { id: BodyId::Index(KILL_SWITCH_INDEX), part: BodyPart::Voice },
				GeneralIndex(1),
			],
		);
		let no_level = Location::new(
			1,
			[
				Parachain(COLLECTIVES_ID),
				Plurality { id: BodyId::Index(KILL_SWITCH_INDEX), part: BodyPart::Voice },
			],
		);
		for location in [elsewhere, no_level] {
			assert!(!KillSwitchTracks::contains(&location));
		}
		// A low Fellowship rank isn't a track either.
		let rank_one = FellowshipLocation::get()
			.pushed_with_interior(Plurality { id: BodyId::Technical, part: BodyPart::Voice })
			.unwrap()
			.pushed_with_interior(GeneralIndex(1))
			.unwrap();
		assert!(!KillSwitchTracks::contains(&rank_one));
		assert_noop!(
			KillSwitch::pause(pallet_xcm::Origin::Xcm(rank_one).into(), transfers()),
			DispatchError::BadOrigin
		);
	});
}

#[test]
fn tracks_dont_pay_for_xcm() {
	test_ext().execute_with(|| {
		for level in [BOT_LEVEL, RESPONDERS_LEVEL, CONFIRM_LEVEL] {
			assert!(WaivedLocations::contains(&track_location(level.into())));
		}
		assert!(!WaivedLocations::contains(&track_location(4)));
	});
}

#[test]
fn xcm_transact_respects_pauses() {
	test_ext().execute_with(|| {
		type SafeCallFilter = <XcmConfig as xcm_executor::Config>::SafeCallFilter;
		assert!(SafeCallFilter::contains(&asset_transfer()));

		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), transfers()));

		assert!(!SafeCallFilter::contains(&asset_transfer()));
		assert!(SafeCallFilter::contains(&balance_transfer()));
	});
}

#[test]
fn only_the_kill_switch_drives_tx_pause() {
	test_ext().execute_with(|| {
		let name = (
			b"Balances".to_vec().try_into().unwrap(),
			b"transfer_allow_death".to_vec().try_into().unwrap(),
		);
		assert_noop!(TxPause::pause(root(), name), DispatchError::BadOrigin);
	});
}

#[test]
fn lists_every_group() {
	test_ext().execute_with(|| {
		let groups = KillSwitch::pause_groups();
		assert_eq!(groups.len(), 6);
		assert!(groups.iter().all(|info| !info.calls.is_empty()));
	});
}

/// Whether tx-pause has `pallet::call` paused.
fn tx_paused(pallet: &str, call: &str) -> bool {
	let Target::Call(name) = single_call(pallet, call) else { unreachable!() };
	pallet_tx_pause::PausedCalls::<Runtime>::contains_key(name)
}

#[test]
fn psm_mint_and_redeem_pause_apart() {
	test_ext().execute_with(|| {
		// Stopping new mints leaves holders a way out.
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), group(KillSwitchGroup::PsmMint)));
		assert!(tx_paused("Psm", "mint"));
		assert!(!tx_paused("Psm", "redeem"));

		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), group(KillSwitchGroup::PsmRedeem)));
		assert!(tx_paused("Psm", "redeem"));
	});
}

#[test]
fn groups_cover_tips_and_aliases() {
	test_ext().execute_with(|| {
		// Snowbridge tips swap through the pools.
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), group(KillSwitchGroup::Swaps)));
		assert!(tx_paused("SnowbridgeSystemFrontend", "add_tip"));
		assert!(!tx_paused("PolkadotXcm", "add_authorized_alias"));

		// A new alias could move assets in from another chain.
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), transfers()));
		assert!(tx_paused("PolkadotXcm", "add_authorized_alias"));
		assert_ok!(KillSwitch::unpause(fellowship(), transfers()));
		assert!(!tx_paused("PolkadotXcm", "add_authorized_alias"));
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), group(KillSwitchGroup::XcmTransfers)));
		assert!(tx_paused("PolkadotXcm", "add_authorized_alias"));
	});
}

#[test]
fn staking_group_covers_rewards_and_stake() {
	test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), group(KillSwitchGroup::Staking)));
		for (pallet, call) in [
			("Staking", "payout_stakers"),
			("Staking", "withdraw_unbonded"),
			// Pools pay out pending rewards before these, so they'd be a way around the pause.
			("NominationPools", "claim_payout"),
			("NominationPools", "bond_extra"),
			("NominationPools", "unbond"),
		] {
			assert!(tx_paused(pallet, call), "{pallet}::{call}");
		}
		// Slashes still go through.
		assert!(!tx_paused("Staking", "apply_slash"));
		assert!(!tx_paused("NominationPools", "apply_slash"));
	});
}

#[test]
fn apply_slash_is_never_paused() {
	test_ext().execute_with(|| {
		for pallet in ["Staking", "NominationPools"] {
			assert_noop!(
				KillSwitch::pause(root(), single_call(pallet, "apply_slash")),
				Error::<Runtime>::NotPausable
			);
		}
		// The rest of the pallets still can be.
		assert_ok!(KillSwitch::pause(root(), single_call("Staking", "payout_stakers")));
	});
}

#[test]
fn dotns_gateway_is_never_paused() {
	use frame_support::traits::GetCallMetadata;
	test_ext().execute_with(|| {
		// It takes fee-free transactions, a paused one would still get into blocks for free.
		let call = RuntimeCall::get_call_names("DotnsGateway")[0];
		assert_noop!(
			KillSwitch::pause(fellowship(), single_call("DotnsGateway", call)),
			Error::<Runtime>::NotPausable
		);
	});
}

#[test]
fn fellowship_clears_a_cooldown_after_a_false_positive() {
	test_ext().execute_with(|| {
		assert_ok!(KillSwitch::pause(track(CONFIRM_LEVEL), transfers()));
		assert_ok!(KillSwitch::unpause(fellowship(), transfers()));
		assert_noop!(
			KillSwitch::pause(track(BOT_LEVEL), transfers()),
			Error::<Runtime>::CoolingDown
		);

		// The tracks can't clear it, the Fellowship can.
		assert_noop!(
			KillSwitch::clear_cooldown(track(CONFIRM_LEVEL), transfers()),
			DispatchError::BadOrigin
		);
		assert_ok!(KillSwitch::clear_cooldown(fellowship(), transfers()));
		assert_ok!(KillSwitch::pause(track(BOT_LEVEL), transfers()));
	});
}

#[test]
fn only_root_sets_the_durations() {
	use asset_hub_polkadot_runtime::{dynamic_params::kill_switch, Parameters, RuntimeParameters};
	test_ext().execute_with(|| {
		// Turn the first fast track off.
		let param = RuntimeParameters::KillSwitch(kill_switch::Parameters::FastPauseDuration(
			kill_switch::FastPauseDuration,
			Some(0),
		));
		for origin in [fellowship(), track(CONFIRM_LEVEL)] {
			assert_noop!(
				Parameters::set_parameter(origin, param.clone()),
				DispatchError::BadOrigin
			);
		}
		assert_ok!(Parameters::set_parameter(root(), param));

		// A level with no duration is turned off: its origin is refused.
		assert_noop!(
			KillSwitch::pause(track(RESPONDERS_LEVEL), transfers()),
			DispatchError::BadOrigin
		);
		assert_ok!(KillSwitch::pause(track(CONFIRM_LEVEL), transfers()));
	});
}
