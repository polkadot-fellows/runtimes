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

//! Benchmarks of `pallet-rc2-migrator`: its calls and its transaction extension.

use crate::*;
use frame_benchmarking::{account, v2::*};
use frame_support::{
	dispatch::{DispatchInfo, GetDispatchInfo, PostDispatchInfo},
	traits::IsSubType,
};
use frame_system::RawOrigin;
use sp_runtime::traits::{
	AsSystemOriginSigner, AsTransactionAuthorizedOrigin, DispatchTransaction, Dispatchable,
};

type RuntimeCallOf<T> = <T as frame_system::Config>::RuntimeCall;

/// The Relay Chain's limit on the size of a downward message, on the live networks.
const MAX_DOWNWARD_MESSAGE_SIZE: u32 = 51_200;

/// `pallet-xcm`'s default XCM version. The router needs it to write a message for a chain whose
/// version it does not know.
#[frame_support::storage_alias(verbatim)]
type SafeXcmVersion = StorageValue<XcmPallet, u32>;

/// Let this chain send to the Coretime chain and to Asset Hub.
fn open_downward_queues<T: Config>() {
	configuration::ActiveConfig::<T>::mutate(|config| {
		config.max_downward_message_size = MAX_DOWNWARD_MESSAGE_SIZE
	});
	for para in [T::CtParaId::get(), T::AhParaId::get()] {
		T::SendXcm::ensure_successful_delivery(Some(Location::new(0, [Parachain(para)])));
	}
	SafeXcmVersion::put(XCM_VERSION);
}

/// Set a manager, the origin the calls are expected from.
fn manager<T: Config>() -> T::AccountId {
	let who: T::AccountId = account("manager", 0, 0);
	Manager::<T>::put(&who);
	who
}

#[benchmarks(where
	T: Send + Sync,
	RuntimeCallOf<T>: From<Call<T>>
		+ IsSubType<Call<T>>
		+ GetDispatchInfo
		+ Dispatchable<Info = DispatchInfo, PostInfo = PostDispatchInfo>,
	<RuntimeCallOf<T> as Dispatchable>::RuntimeOrigin:
		AsSystemOriginSigner<T::AccountId> + AsTransactionAuthorizedOrigin + Clone,
)]
mod benchmarks {
	use super::*;

	// The calls, as the manager: the origin they are expected from, and the one that takes the
	// most to check.

	#[benchmark]
	fn schedule_migration() {
		let manager = manager::<T>();
		let start = T::TimeProvider::now() + 1u32.into();

		#[extrinsic_call]
		_(RawOrigin::Signed(manager), start, 1u32.into(), 1u32.into(), 1);

		assert_eq!(RcMigrationStage::<T>::get(), MigrationStage::Scheduled { start });
	}

	/// To a stage outside the run, which ends the pause too.
	#[benchmark]
	fn force_set_stage() {
		let manager = manager::<T>();
		RcMigrationStage::<T>::put(MigrationStage::ProxyOngoing);
		Paused::<T>::put(true);

		#[extrinsic_call]
		_(RawOrigin::Signed(manager), MigrationStage::Pending);

		assert_eq!(RcMigrationStage::<T>::get(), MigrationStage::Pending);
		assert!(!Paused::<T>::get());
	}

	/// The origin is first tried as the Coretime chain's, which the manager is not.
	#[benchmark]
	fn ct_ready() {
		let manager = manager::<T>();
		RcMigrationStage::<T>::put(MigrationStage::WaitingForCt);

		#[extrinsic_call]
		_(RawOrigin::Signed(manager));

		assert!(matches!(RcMigrationStage::<T>::get(), MigrationStage::WarmUp { .. }));
	}

	#[benchmark]
	fn cancel_migration() {
		let manager = manager::<T>();
		let start = T::TimeProvider::now() + 1u32.into();
		RcMigrationStage::<T>::put(MigrationStage::Scheduled { start });

		#[extrinsic_call]
		_(RawOrigin::Signed(manager));

		assert_eq!(RcMigrationStage::<T>::get(), MigrationStage::Pending);
	}

	/// By Root, as the manager cannot name another.
	#[benchmark]
	fn set_manager() {
		manager::<T>();
		let new: T::AccountId = account("new", 0, 0);

		#[extrinsic_call]
		_(RawOrigin::Root, Some(new.clone()));

		assert_eq!(Manager::<T>::get(), Some(new));
	}

	#[benchmark]
	fn pause_migration() {
		let manager = manager::<T>();
		RcMigrationStage::<T>::put(MigrationStage::WaitingForCt);

		#[extrinsic_call]
		_(RawOrigin::Signed(manager));

		assert!(Paused::<T>::get());
	}

	#[benchmark]
	fn resume_migration() {
		let manager = manager::<T>();
		RcMigrationStage::<T>::put(MigrationStage::WaitingForCt);
		Paused::<T>::put(true);

		#[extrinsic_call]
		_(RawOrigin::Signed(manager));

		assert!(!Paused::<T>::get());
	}

	#[benchmark]
	fn set_limits() {
		let manager = manager::<T>();
		// the largest message this chain sends is read, to check the limits against
		open_downward_queues::<T>();
		let limits = BlockLimits { items_per_xcm: 1, xcm_per_block: 1 };

		#[extrinsic_call]
		_(RawOrigin::Signed(manager), limits);

		assert_eq!(Limits::<T>::get(), limits);
	}

	#[benchmark]
	fn set_max_ti_correction() {
		let manager = manager::<T>();

		#[extrinsic_call]
		_(RawOrigin::Signed(manager), 1);

		assert_eq!(MaxTiCorrection::<T>::get(), 1);
	}

	/// A call to this pallet signed by the manager once the migration has started: the stage is
	/// read, and then the manager, to let the call through.
	#[benchmark]
	fn deny_signed_once_migration_starts() {
		let manager = manager::<T>();
		RcMigrationStage::<T>::put(MigrationStage::WaitingForCt);
		let call: RuntimeCallOf<T> = Call::<T>::pause_migration {}.into();
		let info = call.get_dispatch_info();

		#[block]
		{
			DenySignedOnceMigrationStarts::<T>::new()
				.test_run(RawOrigin::Signed(manager).into(), &call, &info, 0, 0, |_| Ok(().into()))
				.expect("the manager's call is let through")
				.expect("the call that stands in succeeds");
		}
	}

	impl_benchmark_test_suite!(Pallet, crate::mock::new_test_ext(), crate::mock::Test);
}
