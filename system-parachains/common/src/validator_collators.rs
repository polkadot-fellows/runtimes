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
// along with Polkadot. If not, see <http://www.gnu.org/licenses/>.

//! Helpers for the chains where validators collate through `pallet-validator-collators`.

use alloc::{vec, vec::Vec};
use codec::Encode;
use core::marker::PhantomData;
use cumulus_primitives_core::ParaId;
use frame_support::traits::Get;
use frame_system::pallet_prelude::BlockNumberFor;
use pallet_validator_collators::MaxCollators;

/// `SessionLength` under no cap, otherwise grows with the cap.
pub struct KickThreshold<Runtime, BlocksPerAuraSlot, SessionLength>(
	PhantomData<(Runtime, BlocksPerAuraSlot, SessionLength)>,
);

impl<Runtime, BlocksPerAuraSlot, SessionLength> Get<BlockNumberFor<Runtime>>
	for KickThreshold<Runtime, BlocksPerAuraSlot, SessionLength>
where
	Runtime: pallet_validator_collators::Config + pallet_collator_selection::Config,
	BlocksPerAuraSlot: Get<u32>,
	SessionLength: Get<BlockNumberFor<Runtime>>,
{
	fn get() -> BlockNumberFor<Runtime> {
		match CollatorCap::<Runtime>::get() {
			0 => SessionLength::get(),
			_ => parachains_common::impls::KickThreshold::<
				Runtime,
				CollatorCap<Runtime>,
				BlocksPerAuraSlot,
				SessionLength,
			>::get(),
		}
	}
}

pub struct CollatorCap<Runtime>(PhantomData<Runtime>);

impl<Runtime: pallet_validator_collators::Config> Get<u32> for CollatorCap<Runtime> {
	fn get() -> u32 {
		MaxCollators::<Runtime>::get()
			.limit()
			.min(<Runtime as pallet_validator_collators::Config>::MaxValidators::get())
	}
}

#[derive(Encode)]
enum AssetHubRuntimePallets<AccountId> {
	// index of `StakingPointsConverter` in the Asset Hub Polkadot runtime.
	#[codec(index = 28)]
	StakingPointsConverter(StakingPointsConverterCalls<AccountId>),
}

#[derive(Encode)]
enum StakingPointsConverterCalls<AccountId> {
	// index of `fn report_authored_blocks` in `pallet-staking-async-points-converter`.
	#[codec(index = 1)]
	ReportAuthoredBlocks { blocks: Vec<(AccountId, u32)> },
}

/// Reports the block counts to Asset Hub as an unpaid `Transact`.
///
/// Encodes the call with the pallet and call indices of the Asset Hub Polkadot runtime.
pub struct ReportBlocksToAssetHub<Runtime, Router, AssetHubParaId, MaxMessageSize>(
	PhantomData<(Runtime, Router, AssetHubParaId, MaxMessageSize)>,
);

impl<Runtime: frame_system::Config, Router, AssetHubParaId, MaxMessageSize>
	ReportBlocksToAssetHub<Runtime, Router, AssetHubParaId, MaxMessageSize>
{
	pub fn encoded_call(blocks: &[(Runtime::AccountId, u32)]) -> Vec<u8> {
		AssetHubRuntimePallets::StakingPointsConverter(
			StakingPointsConverterCalls::ReportAuthoredBlocks { blocks: blocks.to_vec() },
		)
		.encode()
	}
}

impl<Runtime, Router, AssetHubParaId, MaxMessageSize>
	pallet_validator_collators::ReportAuthoredBlocks<Runtime::AccountId>
	for ReportBlocksToAssetHub<Runtime, Router, AssetHubParaId, MaxMessageSize>
where
	Runtime: cumulus_pallet_parachain_system::Config,
	Router: xcm::latest::SendXcm,
	AssetHubParaId: Get<ParaId>,
	MaxMessageSize: Get<u32>,
{
	fn report(blocks: &[(Runtime::AccountId, u32)]) -> Result<(), ()> {
		use xcm::latest::prelude::*;
		let xcm = Xcm(vec![
			UnpaidExecution { weight_limit: Unlimited, check_origin: None },
			Transact {
				origin_kind: OriginKind::Native,
				fallback_max_weight: None,
				call: Self::encoded_call(blocks).into(),
			},
		]);
		let asset_hub = Location::new(1, Parachain(AssetHubParaId::get().into()));
		send_xcm::<Router>(asset_hub, xcm).map(|_| ()).map_err(|error| {
			log::warn!(
				target: "runtime::validator-collators",
				"failed to report the blocks of {} authors: {error:?}",
				blocks.len(),
			);
		})
	}

	#[cfg(feature = "std")]
	fn max_message_size() -> Option<usize> {
		Some(MaxMessageSize::get() as usize)
	}

	#[cfg(feature = "runtime-benchmarks")]
	fn ensure_successful_report(_: &[(Runtime::AccountId, u32)]) {
		use cumulus_pallet_parachain_system::Pallet as ParachainSystem;
		ParachainSystem::<Runtime>::open_outbound_hrmp_channel_for_benchmarks_or_tests(
			AssetHubParaId::get(),
		);
	}
}
