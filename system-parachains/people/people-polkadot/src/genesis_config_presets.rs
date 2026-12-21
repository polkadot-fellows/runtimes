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

//! Genesis configs presets for the PeoplePolkadot runtime

use crate::*;
use frame_support::build_struct_json_patch;
use sp_genesis_builder::PresetId;
use system_parachains_constants::{genesis_presets::*, polkadot::INDIVIDUALITY_NETWORK_SUFFIX};

const PEOPLE_POLKADOT_ED: Balance = ExistentialDeposit::get();

fn people_polkadot_genesis(
	invulnerables: Vec<(AccountId, parachains_common::AuraId, AuthorityDiscoveryId)>,
	endowed_accounts: Vec<AccountId>,
	id: ParaId,
) -> serde_json::Value {
	build_struct_json_patch!(RuntimeGenesisConfig {
		balances: BalancesConfig {
			balances: endowed_accounts
				.iter()
				.cloned()
				.map(|k| (k, PEOPLE_POLKADOT_ED * 4096 * 4096))
				.chain(core::iter::once((
					AccumulateForward::accumulation_account(),
					PEOPLE_POLKADOT_ED,
				)))
				.chain(core::iter::once((
					crate::PolkadotXcm::trap_account()
						.expect("the trap location converts to an account"),
					PEOPLE_POLKADOT_ED,
				)))
				.collect(),
			dev_accounts: None,
		},
		parachain_info: ParachainInfoConfig { parachain_id: id },
		collator_selection: CollatorSelectionConfig {
			invulnerables: invulnerables.iter().cloned().map(|(acc, _, _)| acc).collect(),
			candidacy_bond: PEOPLE_POLKADOT_ED * 16,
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
		// no need to pass anything to aura, in fact it will panic if we do. Session will take care
		// of this. `aura: Default::default()`
	})
}

pub fn people_polkadot_local_testnet_genesis(para_id: ParaId) -> serde_json::Value {
	people_polkadot_genesis(invulnerables_with_authority_discovery(), testnet_accounts(), para_id)
}

fn people_polkadot_development_genesis(para_id: ParaId) -> serde_json::Value {
	people_polkadot_genesis(
		invulnerables_with_authority_discovery(),
		testnet_accounts_with([
			// Make sure `StakingPot` is funded for benchmarking purposes.
			StakingPot::get(),
		]),
		para_id,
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
		sp_genesis_builder::DEV_RUNTIME_PRESET => people_polkadot_development_genesis(1004.into()),
		sp_genesis_builder::LOCAL_TESTNET_RUNTIME_PRESET =>
			people_polkadot_local_testnet_genesis(1004.into()),
		_ => return None,
	};
	Some(
		serde_json::to_string(&patch)
			.expect("serialization to json is expected to work. qed.")
			.into_bytes(),
	)
}
