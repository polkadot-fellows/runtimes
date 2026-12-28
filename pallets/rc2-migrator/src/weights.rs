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
	fn on_initialize_idle() -> Weight;
	fn on_initialize_transition() -> Weight;
	fn on_initialize_signal_ct() -> Weight;
	fn on_initialize_accounts_init(r: u32, p: u32) -> Weight;
	fn on_initialize_accounts_done(n: u32) -> Weight;
	fn on_initialize_data_stage() -> Weight;
	fn on_initialize_sweep() -> Weight;
	fn on_initialize_ti_correction() -> Weight;
	fn on_initialize_reap_manager() -> Weight;
	fn withdraw_account() -> Weight;
	fn migrate_proxy() -> Weight;
	fn remove_announcement() -> Weight;
	fn legacy_asset_traps() -> Weight;
	fn move_legacy_trap() -> Weight;
	fn move_held_trap() -> Weight;
	fn sweep_dust_account() -> Weight;
	fn clear_drained_delegator() -> Weight;
	fn send_xcm() -> Weight;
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
	fn on_initialize_idle() -> Weight {
		Weight::zero()
	}
	fn on_initialize_transition() -> Weight {
		Weight::zero()
	}
	fn on_initialize_signal_ct() -> Weight {
		Weight::zero()
	}
	fn on_initialize_accounts_init(_r: u32, _p: u32) -> Weight {
		Weight::zero()
	}
	fn on_initialize_accounts_done(_n: u32) -> Weight {
		Weight::zero()
	}
	fn on_initialize_data_stage() -> Weight {
		Weight::zero()
	}
	fn on_initialize_sweep() -> Weight {
		Weight::zero()
	}
	fn on_initialize_ti_correction() -> Weight {
		Weight::zero()
	}
	fn on_initialize_reap_manager() -> Weight {
		Weight::zero()
	}
	fn withdraw_account() -> Weight {
		Weight::zero()
	}
	fn migrate_proxy() -> Weight {
		Weight::zero()
	}
	fn remove_announcement() -> Weight {
		Weight::zero()
	}
	fn legacy_asset_traps() -> Weight {
		Weight::zero()
	}
	fn move_legacy_trap() -> Weight {
		Weight::zero()
	}
	fn move_held_trap() -> Weight {
		Weight::zero()
	}
	fn sweep_dust_account() -> Weight {
		Weight::zero()
	}
	fn clear_drained_delegator() -> Weight {
		Weight::zero()
	}
	fn send_xcm() -> Weight {
		Weight::zero()
	}
}
