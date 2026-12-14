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

use crate::*;
use frame_benchmarking::{account, v2::*};
use frame_support::{dispatch::RawOrigin, traits::Currency};

#[benchmarks]
pub mod benchmarks {
	use super::*;

	#[benchmark]
	fn unreserve_lease_deposit() {
		let sender = account("sender", 0, 0);
		let ed = <<T as crate::Config>::Currency as Currency<_>>::minimum_balance();
		let _ = <T as crate::Config>::Currency::deposit_creating(&sender, ed + ed);
		let _ = <T as crate::Config>::Currency::reserve(&sender, ed);
		let block = T::RcBlockNumberProvider::current_block_number();
		let para_id = ParaId::from(1u32);
		RcLeaseReserve::<T>::insert((block, para_id, &sender), ed);

		assert_eq!(<T as crate::Config>::Currency::reserved_balance(&sender), ed);

		#[extrinsic_call]
		_(RawOrigin::Signed(sender.clone()), block, None, para_id);

		assert_eq!(<T as crate::Config>::Currency::reserved_balance(&sender), 0);
		assert_eq!(RcLeaseReserve::<T>::get((block, para_id, &sender)), None);
	}

	#[benchmark]
	fn withdraw_crowdloan_contribution() {
		let pot = account("pot", 0, 0);
		let ed = <<T as crate::Config>::Currency as Currency<_>>::minimum_balance();
		let _ = <T as crate::Config>::Currency::deposit_creating(&pot, ed + ed);
		let _ = <T as crate::Config>::Currency::reserve(&pot, ed);
		let block = T::RcBlockNumberProvider::current_block_number();
		let para_id = ParaId::from(1u32);
		RcLeaseReserve::<T>::insert((block, para_id, &pot), ed);

		let sender = account("sender", 0, 0);
		RcCrowdloanContribution::<T>::insert((block, para_id, &sender), (pot.clone(), ed));

		assert_eq!(<T as crate::Config>::Currency::free_balance(&sender), 0);

		#[extrinsic_call]
		_(RawOrigin::Signed(sender.clone()), block, None, para_id);

		assert_eq!(RcCrowdloanContribution::<T>::get((block, para_id, &sender)), None);
		assert_eq!(RcLeaseReserve::<T>::get((block, para_id, &pot)), None);
		assert_eq!(<T as crate::Config>::Currency::free_balance(&pot), ed);
	}

	#[benchmark]
	fn unreserve_crowdloan_reserve() {
		let sender = account("sender", 0, 0);
		let ed = <<T as crate::Config>::Currency as Currency<_>>::minimum_balance();
		let _ = <T as crate::Config>::Currency::deposit_creating(&sender, ed + ed);
		let _ = <T as crate::Config>::Currency::reserve(&sender, ed);
		let block = T::RcBlockNumberProvider::current_block_number();
		let para_id = ParaId::from(1u32);
		RcCrowdloanReserve::<T>::insert((block, para_id, &sender), ed);

		assert_eq!(<T as crate::Config>::Currency::reserved_balance(&sender), ed);

		#[extrinsic_call]
		_(RawOrigin::Signed(sender.clone()), block, None, para_id);

		assert_eq!(<T as crate::Config>::Currency::reserved_balance(&sender), 0);
		assert_eq!(RcCrowdloanReserve::<T>::get((block, para_id, &sender)), None);
	}

	#[benchmark]
	fn remove_empty_holds(n: Linear<0, 1000>) {
		let caller: T::AccountId = whitelisted_caller();
		let who: Vec<T::AccountId> = (0..n).map(|i| account("empty", i, 0)).collect();
		for account in &who {
			pallet_balances::Holds::<T>::set(account, Default::default());
		}

		#[extrinsic_call]
		_(RawOrigin::Signed(caller), who.clone());

		for account in &who {
			assert!(!pallet_balances::Holds::<T>::contains_key(account));
		}
		if n > 0 {
			frame_system::Pallet::<T>::assert_last_event(
				<T as Config>::RuntimeEvent::from(Event::EmptyHoldsRemoved { removed: n }).into(),
			);
		}
	}

	#[cfg(feature = "std")]
	pub fn test_unreserve_lease_deposit<T: Config>() {
		_unreserve_lease_deposit::<T>(true)
	}

	#[cfg(feature = "std")]
	pub fn test_withdraw_crowdloan_contribution<T: Config>() {
		_withdraw_crowdloan_contribution::<T>(true)
	}

	#[cfg(feature = "std")]
	pub fn test_unreserve_crowdloan_reserve<T: Config>() {
		_unreserve_crowdloan_reserve::<T>(true)
	}

	impl_benchmark_test_suite!(Pallet, crate::mock::new_test_ext(), crate::mock::Runtime);
}
