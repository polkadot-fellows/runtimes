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

//! The weights of `pallet-ct-migrator`.

use frame_support::weights::Weight;

/// Weight functions needed for `pallet_ct_migrator`.
pub trait WeightInfo {
	fn start_migration() -> Weight;
	fn end_lockdown() -> Weight;
	fn force_set_stage() -> Weight;
	fn set_manager() -> Weight;
	fn receive_accounts(n: u32) -> Weight;
	fn receive_proxies(n: u32) -> Weight;
}

/// No weight, for tests.
impl WeightInfo for () {
	fn start_migration() -> Weight {
		Weight::zero()
	}
	fn end_lockdown() -> Weight {
		Weight::zero()
	}
	fn force_set_stage() -> Weight {
		Weight::zero()
	}
	fn set_manager() -> Weight {
		Weight::zero()
	}
	fn receive_accounts(_n: u32) -> Weight {
		Weight::zero()
	}
	fn receive_proxies(_n: u32) -> Weight {
		Weight::zero()
	}
}
