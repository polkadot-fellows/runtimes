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

//! Benchmarks for the kill switch.
//!
//! [`Config::PauseOrigin`]'s successful origin has to be one with an end, so the pause lands in
//! the expiry list, which is the expensive path.

use super::*;
use frame_benchmarking::v2::*;

fn set_relay_block<T: Config>(n: u32) {
	T::BlockNumberProvider::set_block_number(n.into());
}

/// The group with the most calls.
fn target<T: Config>() -> TargetOf<T> {
	Target::Group(T::BenchmarkHelper::group())
}

fn pause_origin<T: Config>(target: &TargetOf<T>) -> Result<T::RuntimeOrigin, BenchmarkError> {
	T::PauseOrigin::try_successful_origin(target).map_err(|_| BenchmarkError::Weightless)
}

fn unpause_origin<T: Config>(target: &TargetOf<T>) -> Result<T::RuntimeOrigin, BenchmarkError> {
	T::UnpauseOrigin::try_successful_origin(target).map_err(|_| BenchmarkError::Weightless)
}

/// Pauses the benchmark target. It ends by itself.
fn paused_target<T: Config>() -> Result<TargetOf<T>, BenchmarkError> {
	let target = target::<T>();
	Pallet::<T>::pause(pause_origin::<T>(&target)?, target.clone())
		.map_err(|_| BenchmarkError::Stop("can't pause the benchmark target"))?;
	ensure!(
		Pauses::<T>::get(&target).is_some_and(|info| info.until.is_some()),
		BenchmarkError::Stop("the successful pause origin needs to pause with an end")
	);
	Ok(target)
}

/// Fills the expiry queue with entries that end long after anything else, leaving `room` free.
///
/// They use ids from the top down so they never match a real pause. They never come due, they are
/// only there so the queue has its full size.
fn fill_queue<T: Config>(room: u32) {
	let later = BlockNumberOf::<T>::from(u32::MAX);
	let size = T::MaxActivePauses::get().saturating_sub(room) as usize;
	Expiries::<T>::mutate(|queue| {
		let mut id = PauseId::MAX;
		while queue.len() < size && queue.try_push(Expiry { at: later, id }).is_ok() {
			id -= 1;
		}
	});
}

#[benchmarks]
mod benchmarks {
	use super::*;

	/// A new pause of the biggest group, into a queue with one slot left, cleaning up a cooldown
	/// that is over. Raising a pause does less: it doesn't pause any calls.
	#[benchmark]
	fn pause() -> Result<(), BenchmarkError> {
		set_relay_block::<T>(10);
		let target = target::<T>();
		let origin = pause_origin::<T>(&target)?;
		fill_queue::<T>(1);
		Cooldowns::<T>::insert(&target, CooldownInfo { level: 0, until: 5u32.into() });

		#[extrinsic_call]
		_(origin as T::RuntimeOrigin, target.clone());

		assert!(Pauses::<T>::contains_key(&target));
		assert!(!Cooldowns::<T>::contains_key(&target));
		Ok(())
	}

	/// Lifting a pause of the biggest group out of a full queue.
	#[benchmark]
	fn unpause() -> Result<(), BenchmarkError> {
		set_relay_block::<T>(10);
		let target = paused_target::<T>()?;
		fill_queue::<T>(0);
		let origin = unpause_origin::<T>(&target)?;

		#[extrinsic_call]
		_(origin as T::RuntimeOrigin, target.clone());

		assert!(!Pauses::<T>::contains_key(&target));
		Ok(())
	}

	/// Ending a cooldown early.
	#[benchmark]
	fn clear_cooldown() -> Result<(), BenchmarkError> {
		set_relay_block::<T>(10);
		let target = target::<T>();
		Cooldowns::<T>::insert(&target, CooldownInfo { level: 0, until: 100u32.into() });
		let origin = unpause_origin::<T>(&target)?;

		#[extrinsic_call]
		_(origin as T::RuntimeOrigin, target.clone());

		assert!(!Cooldowns::<T>::contains_key(&target));
		Ok(())
	}

	/// A full queue where nothing is due yet.
	#[benchmark]
	fn on_poll_base() -> Result<(), BenchmarkError> {
		set_relay_block::<T>(10);
		let target = paused_target::<T>()?;
		fill_queue::<T>(0);

		#[block]
		{
			Pallet::<T>::process_expiries(&mut WeightMeter::new());
		}

		assert!(Pauses::<T>::contains_key(&target));
		Ok(())
	}

	/// Ending a pause of the biggest group out of a full queue, and starting its cooldown. Also
	/// covers what `on_poll_base` measures.
	#[benchmark]
	fn on_poll_expire() -> Result<(), BenchmarkError> {
		set_relay_block::<T>(10);
		let target = paused_target::<T>()?;
		fill_queue::<T>(0);
		let until = Pauses::<T>::get(&target).and_then(|info| info.until).unwrap();
		T::BlockNumberProvider::set_block_number(until);

		#[block]
		{
			Pallet::<T>::process_expiries(&mut WeightMeter::new());
		}

		assert!(!Pauses::<T>::contains_key(&target));
		Ok(())
	}

	impl_benchmark_test_suite!(Pallet, crate::mock::new_test_ext(), crate::mock::Test);
}
