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

use crate::*;
use bulletin_polkadot_runtime::ReportBlocksToAssetHub;
use polkadot_system_emulated_common_tests::validator_collators as shared;

#[test]
fn era_start_on_asset_hub_reaches_the_chain_without_drawing_collators_under_no_cap() {
	shared::era_start_on_asset_hub_reaches_the_chain_without_drawing_collators_under_no_cap::<
		BulletinPolkadot,
	>();
}

#[test]
fn relay_epoch_randomness_is_cached_from_the_next_block() {
	shared::relay_epoch_randomness_is_cached_from_the_next_block::<BulletinPolkadot>();
}

#[test]
fn blocks_earn_points_on_asset_hub_only_after_governance_sets_them() {
	shared::blocks_earn_points_on_asset_hub_only_after_governance_sets_them::<BulletinPolkadot>();
}

#[test]
fn report_decodes_on_asset_hub() {
	shared::report_decodes_on_asset_hub::<BulletinPolkadot>(ReportBlocksToAssetHub::encoded_call);
}

#[test]
fn validator_set_of_asset_hub_decodes() {
	shared::validator_set_of_asset_hub_decodes::<BulletinPolkadot>();
}

#[test]
fn asset_hub_staking_admin_sets_the_cap() {
	shared::asset_hub_staking_admin_sets_the_cap::<BulletinPolkadot>();
}

#[test]
fn an_era_start_draws_a_validator_with_keys_under_a_cap() {
	shared::an_era_start_draws_a_validator_with_keys_under_a_cap::<BulletinPolkadot>();
}

#[test]
fn asset_hub_staking_admin_stops_validator_collation() {
	shared::asset_hub_staking_admin_stops_validator_collation::<BulletinPolkadot>();
}

#[test]
#[ignore = "needs pallet-validator-collators with polkadot-sdk#14282"]
fn only_drawn_validators_earn_points() {
	shared::only_drawn_validators_earn_points::<BulletinPolkadot>();
}
