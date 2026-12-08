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

//! # Kill switch
//!
//! Lets governance pause something on the chain quickly, in steps, each step with its own origin
//! and its own limit on how long it can pause for.
//!
//! A [`Target`] is either a single call or a group of calls. The runtime defines the groups
//! through [`Config::Groups`], like everything around a stablecoin. Any call that
//! [`Config::ValidCall`] accepts can also be paused on its own. Either way the calls are paused
//! through [`Config::TransactionPause`].
//!
//! - [`Call::pause`]: [`Config::PauseOrigin`]. Pauses a target, or raises a pause that a lower
//!   level started.
//! - [`Call::unpause`]: [`Config::UnpauseOrigin`]. Ends a pause, if its level is at least the
//!   pause's.
//! - [`Call::clear_cooldown`]: [`Config::UnpauseOrigin`]. Ends a cooldown early, if its level is
//!   higher than the cooldown's. For a false positive, so the levels below can pause again.
//!
//! ## Levels
//!
//! Each origin that can pause comes with a [`PauseRight`]: a level, and how long a pause it starts
//! or raises lasts ([`PauseFor`]). For example bots, then a fast Fellowship track, then a slower
//! one with more support, then the full Fellowship, then Root. A pause can only be raised by a
//! higher level, so every level acts on a pause at most once, and nobody can keep a pause going by
//! running the same step again. Raising moves the end to the new level's duration from now, but
//! never earlier. A [`PauseRight`] can be `renewable`, then it can also take over a pause of its
//! own level, to keep it going. That's meant for the levels that can also lift pauses.
//!
//! A pause that runs out by itself puts the target on a cooldown for [`Config::Cooldown`]: until
//! then only a level higher than the highest the pause reached can pause it again. Otherwise a
//! timeout would mean nothing, the same step could just start over. A pause lifted with
//! [`Call::unpause`] puts the levels below whoever lifted it on the same cooldown, so they can't
//! just pause it again against that decision.
//!
//! A single call counts the cooldowns of the groups it's in too, so a group on cooldown can't be
//! paused call by call. Groups that share a call don't share cooldowns: a group on cooldown doesn't
//! stop another group from pausing the call they share. The runtime decides in
//! [`Config::PauseOrigin`] which levels can pause which targets.
//!
//! ## Expiry
//!
//! Time is measured with [`Config::BlockNumberProvider`], usually relay chain blocks. Pauses with
//! an end are kept in one list of ids, sorted by when they end, and `on_poll` ends the ones that
//! are due. There are only ever a handful of pauses, so a single bounded list is enough. Only
//! governance can pause, so [`Config::MaxActivePauses`] is one limit for groups and calls alike.
//!
//! Targets can share calls. A call stays paused as long as any active pause holds it, and every
//! pause keeps the list of calls it paused, so a runtime upgrade that changes a target can't leave
//! a call paused or unpaused by mistake.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

#[cfg(feature = "runtime-benchmarks")]
mod benchmarking;
#[cfg(test)]
mod mock;
#[cfg(test)]
mod tests;
pub mod weights;

pub use pallet::*;
pub use weights::WeightInfo;

use core::cmp::Ordering;
use frame_support::{
	pallet_prelude::*,
	traits::{Contains, EnsureOriginWithArg, TransactionPause},
	weights::WeightMeter,
};
use frame_system::pallet_prelude::*;
use sp_runtime::traits::{BlockNumberProvider, Saturating, Zero};

/// Block number of [`Config::BlockNumberProvider`].
pub type BlockNumberOf<T> =
	<<T as Config>::BlockNumberProvider as BlockNumberProvider>::BlockNumber;
/// The calls one pause holds.
pub type CallsOf<T> = BoundedVec<<T as Config>::CallName, <T as Config>::MaxCallsPerTarget>;
pub type TargetOf<T> = Target<<T as Config>::Group, <T as Config>::CallName>;
/// Identifies a pause in the expiry list.
pub type PauseId = u32;
/// How far up a pause is. A pause can only be raised by a higher level, and only lifted by an
/// [`Config::UnpauseOrigin`] of at least its level.
pub type Level = u8;

/// A pause in the expiry list.
#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
pub struct Expiry<BlockNumber> {
	/// When the pause ends.
	pub at: BlockNumber,
	/// Which pause it is.
	pub id: PauseId,
}

/// Something that can be paused.
#[derive(
	Encode, Decode, DecodeWithMemTracking, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen,
)]
pub enum Target<Group, CallName> {
	/// A group of calls the runtime defines.
	#[codec(index = 0)]
	Group(Group),
	/// A single call.
	#[codec(index = 1)]
	Call(CallName),
}

/// A group as the runtime offers it.
#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo)]
pub struct GroupInfo<Group, CallName> {
	/// The group itself.
	pub group: Group,
	/// The calls pausing it pauses.
	pub calls: alloc::vec::Vec<CallName>,
}

/// How long a pause lasts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PauseFor<BlockNumber> {
	/// This many blocks of [`Config::BlockNumberProvider`] from when it's started or raised.
	Blocks(BlockNumber),
	/// Until someone lifts it with [`Call::unpause`].
	UntilLifted,
}

/// What an origin that passed [`Config::PauseOrigin`] can do.
///
/// A runtime that wants to turn a level off refuses its origin, the pallet doesn't give any
/// duration a special meaning.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PauseRight<BlockNumber> {
	/// Its level. It can only raise pauses of a lower level.
	pub level: Level,
	/// How long a pause it starts or raises lasts.
	pub duration: PauseFor<BlockNumber>,
	/// Whether it can also take over a pause of its own level, to keep it going.
	pub renewable: bool,
}

/// The groups of calls a runtime lets governance pause.
pub trait PauseGroups<Group, CallName> {
	/// Every group, so they can be listed and checked.
	fn all() -> alloc::vec::Vec<Group>;

	/// The calls pausing `group` pauses. Empty if `group` isn't one of [`Self::all`].
	fn calls(group: &Group) -> alloc::vec::Vec<CallName>;

	/// The groups that pause `call`. Goes through every group by default, a runtime can look it
	/// up directly instead.
	fn groups_of(call: &CallName) -> alloc::vec::Vec<Group>
	where
		CallName: PartialEq,
	{
		Self::all()
			.into_iter()
			.filter(|group| Self::calls(group).contains(call))
			.collect()
	}
}

/// An active pause.
#[derive(
	Encode, Decode, CloneNoBound, PartialEqNoBound, EqNoBound, DebugNoBound, TypeInfo, MaxEncodedLen,
)]
#[scale_info(skip_type_params(T))]
#[codec(mel_bound())]
pub struct PauseInfo<T: Config> {
	/// Its id in the expiry list.
	pub id: PauseId,
	/// The calls this pause holds, as the target had them when the pause started.
	pub calls: CallsOf<T>,
	/// When the pause ends by itself. `None` means it only ends through [`Call::unpause`].
	pub until: Option<BlockNumberOf<T>>,
	/// The highest level that started or raised it.
	pub level: Level,
}

/// A target that recently stopped being paused because its pause ran out.
#[derive(
	Encode, Decode, CloneNoBound, PartialEqNoBound, EqNoBound, DebugNoBound, TypeInfo, MaxEncodedLen,
)]
#[scale_info(skip_type_params(T))]
#[codec(mel_bound())]
pub struct CooldownInfo<T: Config> {
	/// The highest level the pause reached. Only a higher level can pause the target until
	/// `until`.
	pub level: Level,
	/// When the cooldown ends.
	pub until: BlockNumberOf<T>,
}

/// Benchmark setup that only the runtime knows.
#[cfg(feature = "runtime-benchmarks")]
pub trait BenchmarkHelper<Group> {
	/// A group to pause. Should be the one with the most calls.
	fn group() -> Group;
}

#[frame_support::pallet]
pub mod pallet {
	use super::*;

	const STORAGE_VERSION: StorageVersion = StorageVersion::new(0);

	#[pallet::pallet]
	#[pallet::storage_version(STORAGE_VERSION)]
	pub struct Pallet<T>(_);

	#[pallet::config]
	pub trait Config: frame_system::Config<RuntimeEvent: From<Event<Self>>> {
		/// A group of calls that can be paused together. Defined by the runtime.
		type Group: Parameter + MaxEncodedLen;

		/// The name of a single call, the `(pallet, call)` pair `pallet-tx-pause` uses.
		type CallName: Parameter + MaxEncodedLen;

		/// What each group pauses.
		///
		/// None of the calls may be this pallet's own, or anything governance needs to reach
		/// [`Call::unpause`].
		type Groups: PauseGroups<Self::Group, Self::CallName>;

		/// Calls that can be paused on their own. Usually every call that exists, tx-pause still
		/// refuses the ones it never pauses.
		type ValidCall: Contains<Self::CallName>;

		/// Pauses and unpauses single calls. Nothing else should be able to touch it.
		type TransactionPause: TransactionPause<CallIdentifier = Self::CallName>;

		/// Who can pause what, at which level and for how long. See [`PauseRight`].
		type PauseOrigin: EnsureOriginWithArg<
			Self::RuntimeOrigin,
			TargetOf<Self>,
			Success = PauseRight<BlockNumberOf<Self>>,
		>;

		/// Who can end a pause, and up to which level.
		type UnpauseOrigin: EnsureOriginWithArg<
			Self::RuntimeOrigin,
			TargetOf<Self>,
			Success = Level,
		>;

		/// Measures time for pauses.
		type BlockNumberProvider: BlockNumberProvider;

		/// How long a target that ran out of its pause can only be paused by a higher level than
		/// the pause reached. Zero means no cooldown.
		type Cooldown: Get<BlockNumberOf<Self>>;

		/// How many calls one group can pause.
		#[pallet::constant]
		type MaxCallsPerTarget: Get<u32>;

		/// How many pauses with an end can be active at once, groups and single calls together.
		#[pallet::constant]
		type MaxActivePauses: Get<u32>;

		/// Weight information for extrinsics in this pallet.
		type WeightInfo: WeightInfo;

		#[cfg(feature = "runtime-benchmarks")]
		type BenchmarkHelper: BenchmarkHelper<Self::Group>;
	}

	/// Active pauses.
	#[pallet::storage]
	pub type Pauses<T: Config> = StorageMap<_, Blake2_128Concat, TargetOf<T>, PauseInfo<T>>;

	/// The target of each active pause, by id.
	#[pallet::storage]
	pub type PauseTargets<T: Config> = StorageMap<_, Twox64Concat, PauseId, TargetOf<T>>;

	/// The id the next pause gets.
	#[pallet::storage]
	pub type NextPauseId<T: Config> = StorageValue<_, PauseId, ValueQuery>;

	/// Pauses that end by themselves, sorted by the block they end at.
	#[pallet::storage]
	pub type Expiries<T: Config> =
		StorageValue<_, BoundedVec<Expiry<BlockNumberOf<T>>, T::MaxActivePauses>, ValueQuery>;

	/// How many active pauses hold each call. A call is only unpaused once none do.
	#[pallet::storage]
	pub type PausedCalls<T: Config> = StorageMap<_, Blake2_128Concat, T::CallName, u32, ValueQuery>;

	/// Targets whose pause ran out recently. Cleaned up the next time the target is paused.
	#[pallet::storage]
	pub type Cooldowns<T: Config> = StorageMap<_, Blake2_128Concat, TargetOf<T>, CooldownInfo<T>>;

	#[pallet::event]
	#[pallet::generate_deposit(pub(super) fn deposit_event)]
	pub enum Event<T: Config> {
		/// A target was paused.
		Paused { target: TargetOf<T>, level: Level, until: Option<BlockNumberOf<T>> },
		/// A higher level took over a pause, or a renewable one renewed its own.
		Raised { target: TargetOf<T>, level: Level, until: Option<BlockNumberOf<T>> },
		/// A pause was ended early by `level`. Until `cooldown_until`, only `level` or higher can
		/// pause the target again.
		Unpaused { target: TargetOf<T>, level: Level, cooldown_until: BlockNumberOf<T> },
		/// A pause ran out and its calls work again. Until `cooldown_until`, only a level above
		/// `level` can pause the target again.
		Expired { target: TargetOf<T>, level: Level, cooldown_until: BlockNumberOf<T> },
		/// `level` ended the cooldown of a target early.
		CooldownCleared { target: TargetOf<T>, level: Level },
	}

	#[pallet::error]
	pub enum Error<T> {
		/// The group doesn't exist or has no calls, or one of its calls can't be paused.
		NotPausable,
		/// The call doesn't exist.
		InvalidCall,
		/// The target is already paused at this level or higher.
		AlreadyPaused,
		/// The target isn't paused.
		NotPaused,
		/// The target's last pause ran out recently, and this level can't pause it again yet.
		CoolingDown,
		/// The target has no cooldown.
		NoCooldown,
		/// The pause is of a higher level than this origin can lift.
		LevelTooLow,
		/// `TransactionPause` refused to pause one of the calls.
		PauseFailed,
		/// There's no room left for another pause with an end.
		TooManyPauses,
		/// The group pauses more than [`Config::MaxCallsPerTarget`] calls.
		TooManyCalls,
	}

	#[pallet::hooks]
	impl<T: Config> Hooks<BlockNumberFor<T>> for Pallet<T> {
		fn on_poll(_: BlockNumberFor<T>, meter: &mut WeightMeter) {
			Self::process_expiries(meter);
		}

		fn integrity_test() {
			assert!(T::MaxActivePauses::get() > 0, "there must be room for at least one pause");

			let groups = T::Groups::all();
			assert!(
				groups.len() <= T::MaxActivePauses::get() as usize,
				"every group must be able to be paused at the same time"
			);
			for group in groups {
				let calls = T::Groups::calls(&group);
				assert!(!calls.is_empty(), "a group has no calls: {group:?}");
				assert!(
					calls.len() <= T::MaxCallsPerTarget::get() as usize,
					"a group has too many calls: {group:?}"
				);
				assert!(
					calls.iter().all(T::ValidCall::contains),
					"a group has a call that doesn't exist: {group:?}"
				);
			}
		}

		#[cfg(feature = "try-runtime")]
		fn try_state(_: BlockNumberFor<T>) -> Result<(), sp_runtime::TryRuntimeError> {
			Self::do_try_state()
		}
	}

	#[pallet::call]
	impl<T: Config> Pallet<T> {
		/// Pause `target`, or raise its pause to the origin's level.
		///
		/// A new pause lasts as long as the origin's [`PauseRight`] says. Raising a pause moves
		/// its end to that long from now, unless it already ends later. The call carries no block
		/// number, so everyone who wants the same pause submits the same call.
		#[pallet::call_index(0)]
		#[pallet::weight(T::WeightInfo::pause())]
		pub fn pause(origin: OriginFor<T>, target: TargetOf<T>) -> DispatchResult {
			let right = T::PauseOrigin::ensure_origin(origin, &target)?;
			let now = T::BlockNumberProvider::current_block_number();
			let until = match right.duration {
				PauseFor::Blocks(blocks) => Some(now.saturating_add(blocks)),
				PauseFor::UntilLifted => None,
			};

			if let Some(mut pause) = Pauses::<T>::get(&target) {
				let takes_over = match right.level.cmp(&pause.level) {
					Ordering::Greater => true,
					Ordering::Equal => right.renewable,
					Ordering::Less => false,
				};
				ensure!(takes_over, Error::<T>::AlreadyPaused);
				// Never earlier than it already ends, and open ended stays open ended.
				let until = match (pause.until, until) {
					(Some(current), Some(new)) => Some(current.max(new)),
					_ => None,
				};
				Self::reschedule_expiry(&mut pause, until)?;
				pause.level = right.level;
				Pauses::<T>::insert(&target, pause);

				Self::deposit_event(Event::Raised { target, level: right.level, until });
				return Ok(());
			}

			Self::ensure_no_cooldown(&target, right.level, now)?;
			let calls = Self::calls_to_pause(&target)?;
			Self::do_pause(&target, calls, until, right.level)?;

			Self::deposit_event(Event::Paused { target, level: right.level, until });
			Ok(())
		}

		/// End a pause early. The origin's level has to be at least the pause's.
		///
		/// The levels below the origin's can't pause the target again for [`Config::Cooldown`].
		#[pallet::call_index(1)]
		#[pallet::weight(T::WeightInfo::unpause())]
		pub fn unpause(origin: OriginFor<T>, target: TargetOf<T>) -> DispatchResult {
			let level = T::UnpauseOrigin::ensure_origin(origin, &target)?;
			let pause = Pauses::<T>::get(&target).ok_or(Error::<T>::NotPaused)?;
			ensure!(level >= pause.level, Error::<T>::LevelTooLow);

			if let Some(until) = pause.until {
				Self::unschedule_expiry(pause.id, until);
			}
			Self::lift(&target, &pause);
			let cooldown_until = Self::start_cooldown(&target, level.saturating_sub(1));

			Self::deposit_event(Event::Unpaused { target, level, cooldown_until });
			Ok(())
		}

		/// End the cooldown of `target` early, so the levels below can pause it again. The
		/// origin's level has to be higher than the cooldown's.
		///
		/// Meant for a false positive: once the Fellowship has looked at it, it can let the bots
		/// and fast tracks react to the next real incident on the same target.
		#[pallet::call_index(2)]
		#[pallet::weight(T::WeightInfo::clear_cooldown())]
		pub fn clear_cooldown(origin: OriginFor<T>, target: TargetOf<T>) -> DispatchResult {
			let level = T::UnpauseOrigin::ensure_origin(origin, &target)?;
			let cooldown = Cooldowns::<T>::get(&target).ok_or(Error::<T>::NoCooldown)?;
			ensure!(level > cooldown.level, Error::<T>::LevelTooLow);
			Cooldowns::<T>::remove(&target);

			Self::deposit_event(Event::CooldownCleared { target, level });
			Ok(())
		}
	}

	#[pallet::view_functions]
	impl<T: Config> Pallet<T> {
		/// Every group the runtime offers, with its calls.
		pub fn pause_groups() -> alloc::vec::Vec<GroupInfo<T::Group, T::CallName>> {
			T::Groups::all()
				.into_iter()
				.map(|group| GroupInfo { calls: T::Groups::calls(&group), group })
				.collect()
		}
	}
}

impl<T: Config> Pallet<T> {
	/// Fails if `target` is on a cooldown and `level` isn't higher. A single call also counts the
	/// cooldowns of the groups it's in, so a group on cooldown can't be paused call by call. Drops
	/// cooldowns that are over.
	fn ensure_no_cooldown(
		target: &TargetOf<T>,
		level: Level,
		now: BlockNumberOf<T>,
	) -> DispatchResult {
		let mut targets = alloc::vec![target.clone()];
		if let Target::Call(call) = target {
			targets.extend(T::Groups::groups_of(call).into_iter().map(Target::Group));
		}
		for target in targets.iter() {
			let Some(cooldown) = Cooldowns::<T>::get(target) else { continue };
			if now < cooldown.until {
				ensure!(level > cooldown.level, Error::<T>::CoolingDown);
			} else {
				Cooldowns::<T>::remove(target);
			}
		}
		Ok(())
	}

	/// Whether tx-pause would pause `call`. A call another pause already holds looks unpausable
	/// to tx-pause, but that's fine.
	fn can_pause(call: &T::CallName) -> bool {
		PausedCalls::<T>::contains_key(call) || T::TransactionPause::can_pause(call.clone())
	}

	/// The calls `target` pauses, if all of them can be paused.
	fn calls_to_pause(target: &TargetOf<T>) -> Result<CallsOf<T>, DispatchError> {
		let calls = match target {
			Target::Group(group) => T::Groups::calls(group),
			Target::Call(call) => {
				ensure!(T::ValidCall::contains(call), Error::<T>::InvalidCall);
				alloc::vec![call.clone()]
			},
		};
		ensure!(!calls.is_empty(), Error::<T>::NotPausable);
		let calls = CallsOf::<T>::try_from(calls).map_err(|_| Error::<T>::TooManyCalls)?;
		ensure!(calls.iter().all(Self::can_pause), Error::<T>::NotPausable);
		Ok(calls)
	}

	fn do_pause(
		target: &TargetOf<T>,
		calls: CallsOf<T>,
		until: Option<BlockNumberOf<T>>,
		level: Level,
	) -> DispatchResult {
		let id = NextPauseId::<T>::mutate(|next| {
			let id = *next;
			*next = next.wrapping_add(1);
			id
		});
		if let Some(until) = until {
			Self::schedule_expiry(until, id)?;
		}
		for call in calls.iter() {
			Self::hold_call(call)?;
		}
		PauseTargets::<T>::insert(id, target);
		Pauses::<T>::insert(target, PauseInfo { id, calls, until, level });
		Ok(())
	}

	/// Removes the pause and lifts its calls. Doesn't touch the expiry list.
	fn lift(target: &TargetOf<T>, pause: &PauseInfo<T>) {
		Pauses::<T>::remove(target);
		PauseTargets::<T>::remove(pause.id);
		for call in pause.calls.iter() {
			Self::release_call(call);
		}
	}

	/// Counts one more pause holding `call`, and pauses it if it's the first.
	fn hold_call(call: &T::CallName) -> DispatchResult {
		PausedCalls::<T>::try_mutate(call, |holders| {
			if *holders == 0 {
				T::TransactionPause::pause(call.clone()).map_err(|_| Error::<T>::PauseFailed)?;
			}
			holders.saturating_inc();
			Ok(())
		})
	}

	/// Counts one pause less holding `call`, and unpauses it once none do.
	fn release_call(call: &T::CallName) {
		let holders = PausedCalls::<T>::get(call).saturating_sub(1);
		if holders > 0 {
			PausedCalls::<T>::insert(call, holders);
			return;
		}
		PausedCalls::<T>::remove(call);
		// Nothing else can touch tx-pause, so anything we paused is still paused.
		if T::TransactionPause::unpause(call.clone()).is_err() {
			frame_support::defensive!("could not unpause a call the kill switch paused");
		}
	}

	/// Ends a pause that ran out and starts the target's cooldown. The hook already took it off
	/// the expiry list.
	pub(crate) fn do_expire(target: &TargetOf<T>, pause: &PauseInfo<T>) {
		Self::lift(target, pause);
		let cooldown_until = Self::start_cooldown(target, pause.level);
		Self::deposit_event(Event::Expired {
			target: target.clone(),
			level: pause.level,
			cooldown_until,
		});
	}

	/// Puts `target` on cooldown: until [`Config::Cooldown`] from now, only levels above `level`
	/// can pause it. Returns when it ends.
	///
	/// Any cooldown still running is replaced. It was of a lower level, since the pause that just
	/// ended had to get past it, and whoever lifted it had to be at least the pause's level. With
	/// no cooldown configured, an old one is dropped too, so nothing blocks after the event said
	/// it wouldn't.
	fn start_cooldown(target: &TargetOf<T>, level: Level) -> BlockNumberOf<T> {
		let now = T::BlockNumberProvider::current_block_number();
		let until = now.saturating_add(T::Cooldown::get());
		if T::Cooldown::get().is_zero() {
			Cooldowns::<T>::remove(target);
		} else {
			Cooldowns::<T>::insert(target, CooldownInfo { level, until });
		}
		until
	}

	/// Moves the end of `pause` to `until`. `None` takes it off the expiry list.
	fn reschedule_expiry(
		pause: &mut PauseInfo<T>,
		until: Option<BlockNumberOf<T>>,
	) -> DispatchResult {
		if pause.until == until {
			return Ok(());
		}
		if let Some(current) = pause.until {
			Self::unschedule_expiry(pause.id, current);
		}
		if let Some(until) = until {
			Self::schedule_expiry(until, pause.id)?;
		}
		pause.until = until;
		Ok(())
	}

	fn schedule_expiry(at: BlockNumberOf<T>, id: PauseId) -> DispatchResult {
		Expiries::<T>::try_mutate(|queue| -> DispatchResult {
			// After everything that ends at the same block or earlier, so the list stays sorted.
			let index = queue.partition_point(|expiry| expiry.at <= at);
			queue
				.try_insert(index, Expiry { at, id })
				.map_err(|_| Error::<T>::TooManyPauses.into())
		})
	}

	/// Takes pause `id`, which ends at `at`, off the expiry list.
	fn unschedule_expiry(id: PauseId, at: BlockNumberOf<T>) {
		Expiries::<T>::mutate(|queue| {
			// The list is sorted, so only the entries ending at `at` need a look.
			let start = queue.partition_point(|expiry| expiry.at < at);
			let found = queue[start..]
				.iter()
				.take_while(|expiry| expiry.at == at)
				.position(|expiry| expiry.id == id);
			match found {
				Some(offset) => {
					queue.remove(start + offset);
				},
				None => {
					frame_support::defensive!("a pause wasn't in the expiry list");
				},
			}
		});
	}

	/// Ends every pause that is due, as far as `meter` allows. The rest is picked up in the next
	/// block.
	pub(crate) fn process_expiries(meter: &mut WeightMeter) {
		if meter.try_consume(T::WeightInfo::on_poll_base()).is_err() {
			return;
		}
		let now = T::BlockNumberProvider::current_block_number();
		let mut queue = Expiries::<T>::get();

		let mut due = 0;
		for expiry in queue.iter() {
			if expiry.at > now || meter.try_consume(T::WeightInfo::on_poll_expire()).is_err() {
				break;
			}
			due += 1;
		}
		if due == 0 {
			return;
		}

		// Take them off the list first, so ending them doesn't have to touch it again.
		let expired: alloc::vec::Vec<_> = queue.drain(..due).collect();
		Expiries::<T>::put(queue);
		for Expiry { at, id, .. } in expired {
			Self::expire_queued(at, id);
		}
	}

	pub(crate) fn expire_queued(at: BlockNumberOf<T>, id: PauseId) {
		let Some(target) = PauseTargets::<T>::get(id) else {
			frame_support::defensive!("an expiry was queued for a pause that doesn't exist");
			return;
		};
		match Pauses::<T>::get(&target) {
			Some(pause) if pause.id == id && pause.until == Some(at) =>
				Self::do_expire(&target, &pause),
			_ => {
				frame_support::defensive!("an expiry was queued for a pause that doesn't end then");
			},
		}
	}

	/// Checks that the expiry queue, the pauses and the paused calls agree with each other.
	#[cfg(any(feature = "try-runtime", test))]
	pub(crate) fn do_try_state() -> Result<(), sp_runtime::TryRuntimeError> {
		let queue = Expiries::<T>::get();
		ensure!(queue.windows(2).all(|w| w[0].at <= w[1].at), "the expiry queue isn't sorted");
		for Expiry { at, id } in queue.iter() {
			let target = PauseTargets::<T>::get(id).ok_or("queued expiry without a pause")?;
			let pause = Pauses::<T>::get(target).ok_or("queued expiry without a pause")?;
			ensure!(pause.id == *id, "queued expiry points at another pause");
			ensure!(pause.until == Some(*at), "queued expiry doesn't match the pause");
		}
		ensure!(
			PauseTargets::<T>::iter().count() == Pauses::<T>::iter().count(),
			"pause ids and pauses don't match"
		);

		for (call, holders) in PausedCalls::<T>::iter() {
			let expected: usize = Pauses::<T>::iter_values()
				.map(|p| p.calls.iter().filter(|c| **c == call).count())
				.sum();
			ensure!(holders as usize == expected, "a call's pause count is off");
			ensure!(T::TransactionPause::is_paused(call), "a held call isn't paused");
		}

		for (target, pause) in Pauses::<T>::iter() {
			ensure!(
				PauseTargets::<T>::get(pause.id) == Some(target),
				"a pause's id points somewhere else"
			);
			ensure!(!pause.calls.is_empty(), "a pause holds no calls");
			for call in pause.calls.iter() {
				ensure!(PausedCalls::<T>::contains_key(call), "a pause's call isn't counted");
			}
			let queued = queue.iter().filter(|expiry| expiry.id == pause.id).count();
			ensure!(queued == usize::from(pause.until.is_some()), "a pause is queued wrongly");
		}
		Ok(())
	}
}
