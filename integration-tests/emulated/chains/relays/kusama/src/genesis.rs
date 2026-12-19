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

// Substrate
use authority_discovery_primitives::AuthorityId as AuthorityDiscoveryId;
use babe_primitives::AuthorityId as BabeId;
use beefy_primitives::ecdsa_crypto::AuthorityId as BeefyId;
use grandpa::AuthorityId as GrandpaId;

// Polkadot
use polkadot_primitives::{AssignmentId, ValidatorId};

// Cumulus
use emulated_integration_tests_common::{
	accounts, build_genesis_storage, get_host_config, validators,
};
use kusama_runtime_constants::currency::UNITS as KSM;
use parachains_common::Balance;

pub const ED: Balance = kusama_runtime::ExistentialDeposit::get();
const ENDOWMENT: u128 = 1_000_000 * KSM;

fn session_keys(
	babe: BabeId,
	grandpa: GrandpaId,
	para_validator: ValidatorId,
	para_assignment: AssignmentId,
	authority_discovery: AuthorityDiscoveryId,
	beefy: BeefyId,
) -> kusama_runtime::SessionKeys {
	kusama_runtime::SessionKeys {
		grandpa,
		babe,
		para_validator,
		para_assignment,
		authority_discovery,
		beefy,
	}
}

pub fn genesis() -> sp_core::storage::Storage {
	let genesis_config = kusama_runtime::RuntimeGenesisConfig {
		system: kusama_runtime::SystemConfig::default(),
		balances: kusama_runtime::BalancesConfig {
			balances: accounts::init_balances()
				.iter()
				.map(|k| (k.clone(), ENDOWMENT))
				.chain([(
					kusama_runtime::XcmPallet::trap_account()
						.expect("the trap location converts to an account"),
					ED,
				)])
				.collect(),
			dev_accounts: None,
		},
		session: kusama_runtime::SessionConfig {
			keys: validators::initial_authorities()
				.iter()
				.map(|x| {
					(
						x.0.clone(),
						x.0.clone(),
						session_keys(
							x.2.clone(),
							x.3.clone(),
							x.4.clone(),
							x.5.clone(),
							x.6.clone(),
							x.7.clone(),
						),
					)
				})
				.collect::<Vec<_>>(),
			..Default::default()
		},
		babe: kusama_runtime::BabeConfig {
			authorities: Default::default(),
			epoch_config: kusama_runtime::BABE_GENESIS_EPOCH_CONFIG,
			..Default::default()
		},
		configuration: kusama_runtime::ConfigurationConfig { config: get_host_config() },
		registrar: kusama_runtime::RegistrarConfig {
			next_free_para_id: polkadot_primitives::LOWEST_PUBLIC_ID,
			..Default::default()
		},
		..Default::default()
	};

	build_genesis_storage(&genesis_config, kusama_runtime::WASM_BINARY.unwrap())
}
