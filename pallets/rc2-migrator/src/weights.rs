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

//! The weights of `pallet-rc2-migrator`.

use frame_support::weights::Weight;

/// Weight functions needed for `pallet_rc2_migrator`.
pub trait WeightInfo {
	fn schedule_migration() -> Weight;
	fn force_set_stage() -> Weight;
	fn ct_ready() -> Weight;
	fn cancel_migration() -> Weight;
	fn set_manager() -> Weight;
	fn pause_migration() -> Weight;
	fn resume_migration() -> Weight;
	fn set_limits() -> Weight;
	fn set_max_ti_correction() -> Weight;
	fn deny_signed_once_migration_starts() -> Weight;
}

/// No weight, for tests.
impl WeightInfo for () {
	fn schedule_migration() -> Weight {
		Weight::zero()
	}
	fn force_set_stage() -> Weight {
		Weight::zero()
	}
	fn ct_ready() -> Weight {
		Weight::zero()
	}
	fn cancel_migration() -> Weight {
		Weight::zero()
	}
	fn set_manager() -> Weight {
		Weight::zero()
	}
	fn pause_migration() -> Weight {
		Weight::zero()
	}
	fn resume_migration() -> Weight {
		Weight::zero()
	}
	fn set_limits() -> Weight {
		Weight::zero()
	}
	fn set_max_ti_correction() -> Weight {
		Weight::zero()
	}
	fn deny_signed_once_migration_starts() -> Weight {
		Weight::zero()
	}
}
