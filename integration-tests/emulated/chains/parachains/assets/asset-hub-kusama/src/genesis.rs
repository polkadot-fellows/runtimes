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

use asset_hub_kusama_runtime::xcm_config::{CheckingAccount, StakingPot, TreasuryAccount};
use emulated_integration_tests_common::{
	accounts, build_genesis_storage, collators, xcm_emulator::ConvertLocation, PenpalALocation,
	PenpalAPen2TeleportableAssetLocation, PenpalASiblingSovereignAccount, PenpalBLocation,
	PenpalBPen2TeleportableAssetLocation, PenpalBSiblingSovereignAccount, RESERVABLE_ASSET_ID,
	SAFE_XCM_VERSION,
};
use integration_tests_helpers::snowbridge::{EthLocation, WethLocation, MIN_ETHER_BALANCE};
use parachains_common::{AccountId, Balance};
use sp_keyring::Sr25519Keyring as Keyring;
use xcm::prelude::*;
use xcm_builder::ExternalConsensusLocationsConverterFor;

pub const PARA_ID: u32 = 1000;
pub const ED: Balance = asset_hub_kusama_runtime::ExistentialDeposit::get();
pub const USDT_ID: u32 = 1984;
pub const USDT_ED: Balance = 70_000;

frame_support::parameter_types! {
	pub AssetHubKusamaAssetOwner: AccountId = Keyring::Alice.to_account_id();
	pub UniversalLocation: InteriorLocation = [GlobalConsensus(Kusama), Parachain(PARA_ID)].into();
	pub AssetHubPolkadotLocation: Location = Location::new(2, [GlobalConsensus(Polkadot), Parachain(1000)]);
	pub AssetHubPolkadotSovereignAccount: AccountId = ExternalConsensusLocationsConverterFor::<UniversalLocation, AccountId>::convert_location(
		&AssetHubPolkadotLocation::get(),
	).unwrap();
}

pub fn genesis() -> sp_core::storage::Storage {
	let genesis_config = asset_hub_kusama_runtime::RuntimeGenesisConfig {
		system: asset_hub_kusama_runtime::SystemConfig::default(),
		balances: asset_hub_kusama_runtime::BalancesConfig {
			balances: accounts::init_balances()
				.into_iter()
				.chain([TreasuryAccount::get(), StakingPot::get()])
				.map(|k| (k, ED * 4096 * 4096 * 4096))
				// pre-fund checking account to avoid pre-funding for every test scenario
				// teleporting funds to asset hub
				.chain(std::iter::once((CheckingAccount::get(), ED * 4096 * 4096 * 4096 * 4096)))
				.chain([(
					asset_hub_kusama_runtime::PolkadotXcm::trap_account()
						.expect("the trap location converts to an account"),
					ED,
				)])
				.collect(),
			dev_accounts: None,
		},
		parachain_info: asset_hub_kusama_runtime::ParachainInfoConfig {
			parachain_id: PARA_ID.into(),
			..Default::default()
		},
		collator_selection: asset_hub_kusama_runtime::CollatorSelectionConfig {
			invulnerables: collators::invulnerables()
				.iter()
				.cloned()
				.map(|(acc, _, _)| acc)
				.collect(),
			candidacy_bond: ED * 16,
			..Default::default()
		},
		session: asset_hub_kusama_runtime::SessionConfig {
			keys: collators::invulnerables()
				.into_iter()
				.map(|(acc, aura, authority_discovery)| {
					(
						acc.clone(), // account id
						acc,         // validator id
						asset_hub_kusama_runtime::SessionKeys { aura, authority_discovery },
					)
				})
				.collect(),
			..Default::default()
		},
		polkadot_xcm: asset_hub_kusama_runtime::PolkadotXcmConfig {
			safe_xcm_version: Some(SAFE_XCM_VERSION),
			..Default::default()
		},
		assets: asset_hub_kusama_runtime::AssetsConfig {
			assets: vec![
				(RESERVABLE_ASSET_ID, AssetHubKusamaAssetOwner::get(), false, ED),
				(USDT_ID, AssetHubKusamaAssetOwner::get(), true, USDT_ED),
			],
			..Default::default()
		},
		foreign_assets: asset_hub_kusama_runtime::ForeignAssetsConfig {
			assets: vec![
				// Penpal's teleportable asset representation
				(
					PenpalAPen2TeleportableAssetLocation::get(),
					PenpalASiblingSovereignAccount::get(),
					false,
					ED,
				),
				(
					PenpalBPen2TeleportableAssetLocation::get(),
					PenpalBSiblingSovereignAccount::get(),
					false,
					ED,
				),
				// Ether
				(
					EthLocation::get(),
					AssetHubPolkadotSovereignAccount::get(),
					true,
					MIN_ETHER_BALANCE,
				),
				// Weth
				(
					WethLocation::get(),
					AssetHubPolkadotSovereignAccount::get(),
					true,
					MIN_ETHER_BALANCE,
				),
			],
			reserves: vec![
				(
					PenpalAPen2TeleportableAssetLocation::get(),
					vec![(PenpalALocation::get(), true).into()],
				),
				(
					PenpalBPen2TeleportableAssetLocation::get(),
					vec![(PenpalBLocation::get(), true).into()],
				),
				(EthLocation::get(), vec![(AssetHubPolkadotLocation::get(), false).into()]),
				(WethLocation::get(), vec![(AssetHubPolkadotLocation::get(), false).into()]),
			],
			..Default::default()
		},
		..Default::default()
	};

	build_genesis_storage(
		&genesis_config,
		asset_hub_kusama_runtime::WASM_BINARY.expect("WASM binary was not built, please build it!"),
	)
}
