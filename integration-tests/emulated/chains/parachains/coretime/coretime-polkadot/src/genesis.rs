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

use coretime_polkadot_runtime::xcm_config::StakingPot;
use emulated_integration_tests_common::{
	accounts, build_genesis_storage, collators, SAFE_XCM_VERSION,
};
use parachains_common::Balance;
use sp_core::storage::Storage;

pub const PARA_ID: u32 = 1005;
pub const ED: Balance = coretime_polkadot_runtime::ExistentialDeposit::get();

pub fn genesis() -> Storage {
	let genesis_config = coretime_polkadot_runtime::RuntimeGenesisConfig {
		system: coretime_polkadot_runtime::SystemConfig::default(),
		balances: coretime_polkadot_runtime::BalancesConfig {
			balances: accounts::init_balances()
				.into_iter()
				.chain([StakingPot::get()])
				.map(|k| (k, ED * 4096))
				// Only the ED, as on chain: endowing it would forward on the first idle block.
				.chain([(coretime_polkadot_runtime::AccumulateForward::accumulation_account(), ED)])
				.chain([(
					coretime_polkadot_runtime::PolkadotXcm::trap_account()
						.expect("the trap location converts to an account"),
					ED,
				)])
				.collect(),
			dev_accounts: None,
		},
		parachain_info: coretime_polkadot_runtime::ParachainInfoConfig {
			parachain_id: PARA_ID.into(),
			..Default::default()
		},
		collator_selection: coretime_polkadot_runtime::CollatorSelectionConfig {
			invulnerables: collators::invulnerables()
				.iter()
				.cloned()
				.map(|(acc, _, _)| acc)
				.collect(),
			candidacy_bond: ED * 16,
			..Default::default()
		},
		session: coretime_polkadot_runtime::SessionConfig {
			keys: collators::invulnerables()
				.into_iter()
				.map(|(acc, aura, _)| {
					(
						acc.clone(),                                     // account id
						acc,                                             // validator id
						coretime_polkadot_runtime::SessionKeys { aura }, // session keys
					)
				})
				.collect(),
			..Default::default()
		},
		polkadot_xcm: coretime_polkadot_runtime::PolkadotXcmConfig {
			safe_xcm_version: Some(SAFE_XCM_VERSION),
			..Default::default()
		},
		..Default::default()
	};

	build_genesis_storage(
		&genesis_config,
		coretime_polkadot_runtime::WASM_BINARY
			.expect("WASM binary was not built, please build it!"),
	)
}
