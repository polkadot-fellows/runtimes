// Copyright (C) Parity Technologies (UK) Ltd.
// This file is part of Polkadot.

// Polkadot is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// Polkadot is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with Polkadot.  If not, see <http://www.gnu.org/licenses/>.

//! Genesis configs presets for the AssetHubPolkadot runtime

use crate::{xcm_config::UniversalLocation, *};
use alloc::vec::Vec;
use frame_support::build_struct_json_patch;
use pallet_revive::AddressMapper;
use parachains_common::AssetHubPolkadotAuraId;
use sp_core::sr25519;
use sp_genesis_builder::PresetId;
use system_parachains_constants::{genesis_presets::*, polkadot::INDIVIDUALITY_NETWORK_SUFFIX};
use xcm::latest::prelude::*;
use xcm_builder::GlobalConsensusConvertsFor;
use xcm_executor::traits::ConvertLocation;

const ASSET_HUB_POLKADOT_ED: Balance = ExistentialDeposit::get();

/// Invulnerable Collators for the particular case of AssetHubPolkadot
pub fn invulnerables_asset_hub_polkadot(
) -> Vec<(AccountId, AssetHubPolkadotAuraId, AuthorityDiscoveryId)> {
	vec![
		(
			get_account_id_from_seed::<sr25519::Public>("Alice"),
			get_from_seed::<AssetHubPolkadotAuraId>("Alice"),
			get_from_seed::<AuthorityDiscoveryId>("Alice"),
		),
		(
			get_account_id_from_seed::<sr25519::Public>("Bob"),
			get_from_seed::<AssetHubPolkadotAuraId>("Bob"),
			get_from_seed::<AuthorityDiscoveryId>("Bob"),
		),
	]
}

fn asset_hub_polkadot_genesis(
	invulnerables: Vec<(AccountId, AssetHubPolkadotAuraId, AuthorityDiscoveryId)>,
	endowed_accounts: Vec<AccountId>,
	id: ParaId,
	foreign_assets: Vec<(Location, AccountId, Balance)>,
	foreign_assets_endowed_accounts: Vec<(Location, AccountId, Balance)>,
) -> serde_json::Value {
	let mut balances: Vec<(AccountId, Balance)> = endowed_accounts
		.iter()
		.cloned()
		.map(|k| (k, ASSET_HUB_POLKADOT_ED * 4096 * 4096))
		.collect();
	// The DAP buffer receives slashes and is the reward pot for the election signed phase. Reward
	// payouts transfer with `Preservation::Preserve`, so it needs spendable balance above ED,
	// sized in rounds of `RewardBase`.
	balances
		.push((Dap::buffer_account(), ASSET_HUB_POLKADOT_ED + staking::RewardBase::get() * 1_000));
	// The staging account only receives, so ED is enough for it to exist.
	balances.push((Dap::staging_account(), ASSET_HUB_POLKADOT_ED));
	balances.push((
		crate::PolkadotXcm::trap_account().expect("the trap location converts to an account"),
		ASSET_HUB_POLKADOT_ED,
	));

	build_struct_json_patch!(RuntimeGenesisConfig {
		balances: BalancesConfig { balances, dev_accounts: None },
		parachain_info: ParachainInfoConfig { parachain_id: id },
		collator_selection: CollatorSelectionConfig {
			invulnerables: invulnerables.iter().cloned().map(|(acc, _, _)| acc).collect(),
			candidacy_bond: ASSET_HUB_POLKADOT_ED * 16,
		},
		session: SessionConfig {
			keys: invulnerables
				.into_iter()
				.map(|(acc, aura, authority_discovery)| {
					(
						acc.clone(),                               // account id
						acc,                                       // validator id
						SessionKeys { aura, authority_discovery }, // session keys
					)
				})
				.collect(),
		},
		polkadot_xcm: PolkadotXcmConfig { safe_xcm_version: Some(SAFE_XCM_VERSION) },
		network_suffix: NetworkSuffixConfig {
			network_suffix: INDIVIDUALITY_NETWORK_SUFFIX
				.to_vec()
				.try_into()
				.expect("network suffix fits"),
		},
		staking: StakingConfig { validator_count: 600, dev_stakers: Some((2_000, 25_000)) },
		foreign_assets: ForeignAssetsConfig {
			assets: foreign_assets
				.into_iter()
				.map(|asset| (asset.0, asset.1, false, asset.2))
				.collect(),
			accounts: foreign_assets_endowed_accounts
				.into_iter()
				.map(|asset| (asset.0, asset.1, asset.2))
				.collect(),
		},
		revive: ReviveConfig {
			mapped_accounts: endowed_accounts
				.iter()
				.filter(|x| !<Runtime as pallet_revive::Config>::AddressMapper::is_mapped(x))
				.cloned()
				.collect(),
			accounts: Vec::new(),
			debug_settings: None,
		},
		// no need to pass anything to aura, in fact it will panic if we do. Session will take care
		// of this. `aura: Default::default()`
	})
}

pub fn asset_hub_polkadot_local_testnet_genesis(para_id: ParaId) -> serde_json::Value {
	asset_hub_polkadot_genesis(
		invulnerables_asset_hub_polkadot(),
		testnet_accounts(),
		para_id,
		vec![
			// bridged KSM
			(
				Location::new(2, [GlobalConsensus(Kusama)]),
				GlobalConsensusConvertsFor::<UniversalLocation, AccountId>::convert_location(
					&Location { parents: 2, interior: [GlobalConsensus(Kusama)].into() },
				)
				.unwrap(),
				10000000,
			),
		],
		vec![
			// bridged KSM to Bob
			(
				Location::new(2, [GlobalConsensus(Kusama)]),
				get_account_id_from_seed::<sp_core::sr25519::Public>("Bob"),
				10000000 * 4096 * 4096,
			),
		],
	)
}

fn asset_hub_polkadot_development_genesis(para_id: ParaId) -> serde_json::Value {
	asset_hub_polkadot_genesis(
		invulnerables_asset_hub_polkadot(),
		testnet_accounts(),
		para_id,
		vec![],
		vec![],
	)
}

/// Provides the names of the predefined genesis configs for this runtime.
pub fn preset_names() -> Vec<PresetId> {
	vec![
		PresetId::from(sp_genesis_builder::DEV_RUNTIME_PRESET),
		PresetId::from(sp_genesis_builder::LOCAL_TESTNET_RUNTIME_PRESET),
	]
}

/// Provides the JSON representation of predefined genesis config for given `id`.
pub fn get_preset(id: &PresetId) -> Option<Vec<u8>> {
	let patch = match id.as_ref() {
		sp_genesis_builder::DEV_RUNTIME_PRESET =>
			asset_hub_polkadot_development_genesis(1000.into()),
		sp_genesis_builder::LOCAL_TESTNET_RUNTIME_PRESET =>
			asset_hub_polkadot_local_testnet_genesis(1000.into()),
		_ => return None,
	};
	Some(
		serde_json::to_string(&patch)
			.expect("serialization to json is expected to work. qed.")
			.into_bytes(),
	)
}
