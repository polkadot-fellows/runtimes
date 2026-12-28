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

//! Benchmarks of `pallet-ct-migrator`'s calls.
//!
//! The two that receive data are measured per item, each item the heaviest the Relay Chain can
//! send, so that the weight of a message bounds what processing it costs whatever it carries.

use crate::{accounts::PortableAccountOf, proxy::PortableProxyOf, *};
use frame_benchmarking::{account, v2::*};
use frame_support::{
	traits::{
		fungible::{Inspect, InspectHold, Mutate, MutateHold},
		Get,
	},
	BoundedVec,
};
use frame_system::RawOrigin;
use migrator_types::{
	MaxPortableProxies, PortableAccount, PortableHold, PortableHoldReason, PortableProxy,
	PortableProxyDelegate,
};

/// The most items a batch is measured with. The Relay Chain puts fewer in a message: at most 97,
/// its `MAX_TELEPORTS_PER_XCM`.
const MAX_ITEMS: u32 = 100;

fn assert_last_event<T: Config>(event: Event<T>) {
	let event: <T as Config>::RuntimeEvent = event.into();
	frame_system::Pallet::<T>::assert_last_event(event.into());
}

#[benchmarks]
mod benchmarks {
	use super::*;

	/// The handshake: the readiness reply is sent to the Relay Chain.
	#[benchmark]
	fn start_migration() {
		T::SendXcm::ensure_successful_delivery(Some(Location::parent()));

		#[extrinsic_call]
		_(RawOrigin::Root);

		assert_eq!(CtMigrationStage::<T>::get(), MigrationStage::DataMigrationOngoing);
	}

	#[benchmark]
	fn end_lockdown() {
		CtMigrationStage::<T>::put(MigrationStage::DataMigrationOngoing);

		#[extrinsic_call]
		_(RawOrigin::Root);

		assert_eq!(CtMigrationStage::<T>::get(), MigrationStage::MigrationDone);
	}

	#[benchmark]
	fn force_set_stage() {
		#[extrinsic_call]
		_(RawOrigin::Root, MigrationStage::MigrationDone);

		assert_eq!(CtMigrationStage::<T>::get(), MigrationStage::MigrationDone);
	}

	#[benchmark]
	fn set_manager() {
		let old: T::AccountId = account("old", 0, 0);
		let new: T::AccountId = account("new", 0, 0);
		Manager::<T>::put(&old);

		#[extrinsic_call]
		_(RawOrigin::Root, Some(new.clone()));

		assert_eq!(Manager::<T>::get(), Some(new));
	}

	/// Every account is new to this chain and has one hold of each kind, the most the wire
	/// carries.
	#[benchmark]
	fn receive_accounts(n: Linear<1, MAX_ITEMS>) {
		let ed = <CurrencyOf<T> as Inspect<T::AccountId>>::minimum_balance();
		let holds: BoundedVec<_, _> = [
			PortableHoldReason::RegistrarDeposit,
			PortableHoldReason::HrmpDeposit,
			PortableHoldReason::ProxyDeposit,
			PortableHoldReason::UnattributedReserve,
		]
		.into_iter()
		.map(|reason| PortableHold { reason, amount: ed })
		.collect::<Vec<_>>()
		.try_into()
		.expect("one hold per reason is what the bound allows");
		let accounts: Vec<PortableAccountOf<T>> = (0..n)
			.map(|i| PortableAccount {
				who: account("account", i, 0),
				free: ed,
				holds: holds.clone(),
			})
			.collect();

		#[extrinsic_call]
		_(RawOrigin::Root, accounts);

		assert_last_event::<T>(Event::AccountsReceived { count_good: n, count_bad: 0 });
	}

	/// Every set is the largest this chain's proxy pallet takes, for a delegator with no entry
	/// here yet and a migrated deposit that covers this chain's.
	#[benchmark]
	fn receive_proxies(n: Linear<1, MAX_ITEMS>) {
		let delegates = <T as pallet_proxy::Config>::MaxProxies::get()
			.min(<MaxPortableProxies as Get<u32>>::get());
		let deposit = pallet_proxy::Pallet::<T>::deposit(delegates);
		let reason: T::RuntimeHoldReason = HoldReason::ProxyDeposit.into();
		let ed = <CurrencyOf<T> as Inspect<T::AccountId>>::minimum_balance();

		let proxies: Vec<PortableProxyOf<T>> = (0..n)
			.map(|i| {
				let delegator: T::AccountId = account("delegator", i, 0);
				// the state the accounts stage leaves: the deposit on hold, and the
				// existential deposit free
				CurrencyOf::<T>::mint_into(&delegator, ed + deposit)
					.expect("a new account can be minted");
				CurrencyOf::<T>::hold(&reason, &delegator, deposit)
					.expect("what is above the existential deposit can be held");
				let delegates: Vec<_> = (0..delegates)
					.map(|j| PortableProxyDelegate {
						delegate: account("delegate", i, j),
						proxy_type: PortableProxyType::Any,
						delay: u32::MAX,
					})
					.collect();
				PortableProxy {
					delegator,
					delegates: delegates.try_into().expect("within the wire's bound"),
				}
			})
			.collect();
		let last = proxies.last().expect("at least one set").delegator.clone();

		#[extrinsic_call]
		_(RawOrigin::Root, proxies);

		assert_last_event::<T>(Event::ProxiesReceived { count_good: n, count_bad: 0 });
		assert_eq!(pallet_proxy::Proxies::<T>::get(&last).0.len() as u32, delegates);
		assert!(CurrencyOf::<T>::balance_on_hold(&reason, &last).is_zero());
	}

	impl_benchmark_test_suite!(Pallet, crate::mock::new_test_ext(), crate::mock::Test);
}
