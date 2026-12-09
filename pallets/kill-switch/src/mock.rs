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

use crate::{self as pallet_kill_switch, *};
use codec::{Decode, DecodeWithMemTracking, Encode, MaxEncodedLen};
use frame_support::{
	derive_impl, parameter_types,
	traits::{
		ConstU32, Contains, EnsureOrigin, EnsureOriginWithArg, Everything, GetCallMetadata,
		InsideBoth, NeverEnsureOrigin,
	},
};
use frame_system::{EnsureRoot, RawOrigin};
use pallet_tx_pause::RuntimeCallNameOf;
use scale_info::TypeInfo;
use sp_runtime::BuildStorage;

type Block = frame_system::mocking::MockBlock<Test>;

frame_support::construct_runtime!(
	pub enum Test {
		System: frame_system,
		Balances: pallet_balances,
		TxPause: pallet_tx_pause,
		KillSwitch: pallet_kill_switch,
	}
);

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
	type BaseCallFilter = InsideBoth<Everything, TxPause>;
	type Block = Block;
	type AccountData = pallet_balances::AccountData<u64>;
}

#[derive_impl(pallet_balances::config_preludes::TestDefaultConfig)]
impl pallet_balances::Config for Test {
	type AccountStore = System;
}

/// Calls tx-pause refuses to pause even if they have a price.
pub struct NeverPausable;
impl Contains<RuntimeCallNameOf<Test>> for NeverPausable {
	fn contains(name: &RuntimeCallNameOf<Test>) -> bool {
		matches!(
			(name.0.as_slice(), name.1.as_slice()),
			(b"System", _) | (b"KillSwitch", _) | (b"Balances", b"transfer_keep_alive")
		)
	}
}

impl pallet_tx_pause::Config for Test {
	type RuntimeEvent = RuntimeEvent;
	type RuntimeCall = RuntimeCall;
	// Only the kill switch touches tx-pause.
	type PauseOrigin = NeverEnsureOrigin<()>;
	type UnpauseOrigin = NeverEnsureOrigin<()>;
	type WhitelistedCalls = NeverPausable;
	type MaxNameLen = ConstU32<256>;
	type WeightInfo = ();
}

pub const MAX_CALLS: u32 = 2;
/// The seven groups and two more.
pub const MAX_ACTIVE_PAUSES: u32 = 9;

/// The groups the tests can pause.
#[derive(
	Clone,
	Copy,
	PartialEq,
	Eq,
	Debug,
	Encode,
	Decode,
	DecodeWithMemTracking,
	TypeInfo,
	MaxEncodedLen,
)]
pub enum Group {
	Transfer,
	ForceTransfer,
	TransferAll,
	Burn,
	ForceUnreserve,
	/// Shares its calls with `Transfer` and `Burn`.
	Money,
	SetBalance,
	/// Not one of the groups.
	Unknown,
	/// A call tx-pause refuses to pause.
	Whitelisted,
	/// The kill switch itself.
	KillSwitchCall,
}

pub struct Groups;
impl PauseGroups<Group, RuntimeCallNameOf<Test>> for Groups {
	fn all() -> Vec<Group> {
		use Group::*;
		vec![Transfer, ForceTransfer, TransferAll, Burn, ForceUnreserve, Money, SetBalance]
	}

	fn groups_of(call: &RuntimeCallNameOf<Test>) -> Vec<Group> {
		Self::all()
			.into_iter()
			.filter(|group| Self::calls(group).contains(call))
			.collect()
	}

	fn calls(group: &Group) -> Vec<RuntimeCallNameOf<Test>> {
		let balances =
			|calls: &[&str]| calls.iter().map(|call| full_name("Balances", call)).collect();
		match group {
			Group::Transfer => balances(&["transfer_allow_death"]),
			Group::ForceTransfer => balances(&["force_transfer"]),
			Group::TransferAll => balances(&["transfer_all"]),
			Group::Burn => balances(&["burn"]),
			Group::ForceUnreserve => balances(&["force_unreserve"]),
			// A runtime upgrade can change what a group pauses.
			Group::Money if MoneyUpgraded::get() =>
				balances(&["transfer_allow_death", "force_transfer"]),
			Group::Money => balances(&["transfer_allow_death", "burn"]),
			Group::SetBalance => balances(&["force_set_balance"]),
			Group::Unknown => vec![],
			Group::Whitelisted => balances(&["transfer_keep_alive"]),
			Group::KillSwitchCall => vec![full_name("KillSwitch", "unpause")],
		}
	}
}

/// Every call that exists in the runtime.
pub struct ExistingCall;
impl Contains<RuntimeCallNameOf<Test>> for ExistingCall {
	fn contains((pallet, call): &RuntimeCallNameOf<Test>) -> bool {
		let (Ok(pallet), Ok(call)) = (core::str::from_utf8(pallet), core::str::from_utf8(call))
		else {
			return false;
		};
		// `get_call_names` panics for a pallet that doesn't exist.
		RuntimeCall::get_module_names().contains(&pallet) &&
			RuntimeCall::get_call_names(pallet).contains(&call)
	}
}

parameter_types! {
	pub static RelayBlock: u64 = 1;
	// Like parameters, governance can change these or set them to zero.
	pub static BotLength: u64 = BOT_DURATION;
	pub static FastLength: u64 = FAST_DURATION;
	pub static WideLength: u64 = WIDE_DURATION;
	pub static FellowsLength: u64 = FELLOWS_DURATION;
	pub static CooldownLength: u64 = COOLDOWN;
	pub static MoneyUpgraded: bool = false;
}

/// Stands in for the relay chain block number.
pub struct MockRelay;
impl BlockNumberProvider for MockRelay {
	type BlockNumber = u64;

	fn current_block_number() -> u64 {
		RelayBlock::get()
	}

	fn set_block_number(n: u64) {
		RelayBlock::set(n);
	}
}

/// Accounts standing in for the origins of each level.
pub const BOT: u64 = 11;
pub const FAST: u64 = 12;
pub const WIDE: u64 = 13;
pub const FELLOWS: u64 = 14;

pub const BOT_LEVEL: Level = 1;
pub const FAST_LEVEL: Level = 2;
pub const WIDE_LEVEL: Level = 3;
pub const FELLOWS_LEVEL: Level = 4;
pub const ROOT_LEVEL: Level = Level::MAX;

pub const BOT_DURATION: u64 = 2;
pub const FAST_DURATION: u64 = 5;
pub const WIDE_DURATION: u64 = 10;
pub const FELLOWS_DURATION: u64 = 20;
pub const COOLDOWN: u64 = 30;

/// Bots, two fast tracks, the Fellowship and Root, like a runtime would set it up. The three low
/// levels can only pause groups. The Fellowship can renew its own pauses.
pub struct PauseOrigin;
impl EnsureOriginWithArg<RuntimeOrigin, TargetOf<Test>> for PauseOrigin {
	type Success = PauseRight<u64>;

	fn try_origin(
		o: RuntimeOrigin,
		target: &TargetOf<Test>,
	) -> Result<Self::Success, RuntimeOrigin> {
		let o = match <EnsureRoot<u64> as EnsureOrigin<_>>::try_origin(o) {
			Ok(_) =>
				return Ok(PauseRight {
					level: ROOT_LEVEL,
					duration: PauseFor::UntilLifted,
					renewable: false,
				}),
			Err(o) => o,
		};
		let raw: Result<RawOrigin<u64>, _> = o.clone().into();
		let right = match raw {
			Ok(RawOrigin::Signed(BOT)) => (BOT_LEVEL, BotLength::get()),
			Ok(RawOrigin::Signed(FAST)) => (FAST_LEVEL, FastLength::get()),
			Ok(RawOrigin::Signed(WIDE)) => (WIDE_LEVEL, WideLength::get()),
			Ok(RawOrigin::Signed(FELLOWS)) => (FELLOWS_LEVEL, FellowsLength::get()),
			_ => return Err(o),
		};
		// The low levels only pause groups, and a level with no duration is turned off.
		if (right.0 < FELLOWS_LEVEL && matches!(target, Target::Call(_))) || right.1 == 0 {
			return Err(o);
		}
		// The Fellowship can also lift pauses, so it can keep its own going.
		let renewable = right.0 == FELLOWS_LEVEL;
		Ok(PauseRight { level: right.0, duration: PauseFor::Blocks(right.1), renewable })
	}

	#[cfg(feature = "runtime-benchmarks")]
	fn try_successful_origin(_: &TargetOf<Test>) -> Result<RuntimeOrigin, ()> {
		Ok(RuntimeOrigin::signed(FELLOWS))
	}
}

/// The Fellowship can lift up to its own level, Root anything.
pub struct UnpauseOrigin;
impl EnsureOriginWithArg<RuntimeOrigin, TargetOf<Test>> for UnpauseOrigin {
	type Success = Level;

	fn try_origin(o: RuntimeOrigin, _: &TargetOf<Test>) -> Result<Level, RuntimeOrigin> {
		let o = match <EnsureRoot<u64> as EnsureOrigin<_>>::try_origin(o) {
			Ok(_) => return Ok(ROOT_LEVEL),
			Err(o) => o,
		};
		let raw: Result<RawOrigin<u64>, _> = o.clone().into();
		match raw {
			Ok(RawOrigin::Signed(FELLOWS)) => Ok(FELLOWS_LEVEL),
			_ => Err(o),
		}
	}

	#[cfg(feature = "runtime-benchmarks")]
	fn try_successful_origin(_: &TargetOf<Test>) -> Result<RuntimeOrigin, ()> {
		Ok(RuntimeOrigin::root())
	}
}

#[cfg(feature = "runtime-benchmarks")]
pub struct BenchmarkHelper;
#[cfg(feature = "runtime-benchmarks")]
impl crate::BenchmarkHelper<Group> for BenchmarkHelper {
	fn group() -> Group {
		Group::Money
	}
}

impl Config for Test {
	type Group = Group;
	type CallName = RuntimeCallNameOf<Test>;
	type Groups = Groups;
	type ValidCall = ExistingCall;
	type TransactionPause = TxPause;
	type PauseOrigin = PauseOrigin;
	type UnpauseOrigin = UnpauseOrigin;
	type BlockNumberProvider = MockRelay;
	type Cooldown = CooldownLength;
	type MaxCallsPerTarget = ConstU32<MAX_CALLS>;
	type MaxActivePauses = ConstU32<MAX_ACTIVE_PAUSES>;
	type WeightInfo = ();
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = BenchmarkHelper;
}

pub fn full_name(pallet: &str, call: &str) -> RuntimeCallNameOf<Test> {
	(pallet.as_bytes().to_vec().try_into().unwrap(), call.as_bytes().to_vec().try_into().unwrap())
}

pub fn new_test_ext() -> sp_io::TestExternalities {
	let mut t = frame_system::GenesisConfig::<Test>::default().build_storage().unwrap();
	pallet_balances::GenesisConfig::<Test> {
		balances: (1..=5).map(|who| (who, 1_000)).collect(),
		..Default::default()
	}
	.assimilate_storage(&mut t)
	.unwrap();

	let mut ext = sp_io::TestExternalities::new(t);
	ext.execute_with(|| System::set_block_number(1));
	ext
}
