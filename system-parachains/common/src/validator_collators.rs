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

use alloc::{collections::BTreeSet, vec, vec::Vec};
use codec::Encode;
use core::marker::PhantomData;
use cumulus_primitives_core::ParaId;
use frame_support::{
	traits::{Get, OnRuntimeUpgrade},
	weights::Weight,
};
use frame_system::{pallet_prelude::BlockNumberFor, RawOrigin};
use pallet_validator_collators::{
	CollatorDraw, DrawnCollators, MaxCollators, ReportAuthoredBlocks,
};

const LOG_TARGET: &str = "runtime::validator-collators";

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

impl<Runtime, Router, AssetHubParaId, MaxMessageSize> ReportAuthoredBlocks<Runtime::AccountId>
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
				target: LOG_TARGET,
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

/// Block reporter that passes on only the blocks of the validators drawn as collators.
///
/// Before calling `Reporter`, which credits the blocks on Asset Hub or sends them there, drops
/// every author that is not in `DrawnCollators` at report time.
///
/// Invulnerables and candidates collate from their own slot in every era, so an undrawn validator
/// that is also a candidate earns nothing, also when it leaves candidacy before the report. A
/// drawn validator that is also a candidate is paid as drawn.
///
/// Counts are filtered by the draw at report time, not the one they were authored under. A redraw
/// happens on a new set or a cap change. After it, a validator not drawn again loses its blocks
/// since the last report, and a newly drawn candidate is paid for the blocks it collated as a
/// candidate. At a new set that is the blocks after the early report, at a cap change up to
/// `ReportPeriod`.
/// See <https://github.com/paritytech/polkadot-sdk/issues/14281>.
pub struct OnlyDrawnCollators<Runtime, Reporter>(PhantomData<(Runtime, Reporter)>);

impl<Runtime, Reporter> ReportAuthoredBlocks<Runtime::AccountId>
	for OnlyDrawnCollators<Runtime, Reporter>
where
	Runtime: pallet_validator_collators::Config,
	Reporter: ReportAuthoredBlocks<Runtime::AccountId>,
{
	fn report(blocks: &[(Runtime::AccountId, u32)]) -> Result<(), ()> {
		let drawn: BTreeSet<_> = DrawnCollators::<Runtime>::get()
			.map(|drawn| drawn.collators.into_iter().collect())
			.unwrap_or_default();
		let blocks: Vec<_> =
			blocks.iter().filter(|(who, _)| drawn.contains(who)).cloned().collect();
		match blocks.is_empty() {
			true => Ok(()),
			false => Reporter::report(&blocks),
		}
	}

	#[cfg(feature = "std")]
	fn message_size(blocks: &[(Runtime::AccountId, u32)]) -> usize
	where
		Runtime::AccountId: Encode,
	{
		Reporter::message_size(blocks)
	}

	#[cfg(feature = "std")]
	fn max_message_size() -> Option<usize> {
		Reporter::max_message_size()
	}

	/// Draws the whole stored set, so that the benchmark reaches `Reporter` and reads the largest
	/// `DrawnCollators`. The reported validators are in the set. Without a stored set it draws
	/// them.
	///
	/// The set is drawn in reverse order. In the set's order the draw encodes to the same bytes as
	/// `ExternalValidatorSet`, and the proof recorder would count the value once for both reads.
	#[cfg(feature = "runtime-benchmarks")]
	fn ensure_successful_report(blocks: &[(Runtime::AccountId, u32)]) {
		let (era, drawn) = match pallet_validator_collators::ExternalValidatorSet::<Runtime>::get()
		{
			Some(set) => (set.era, set.validators.into_iter().rev().collect()),
			None => (0, blocks.iter().map(|(who, _)| who.clone()).collect()),
		};
		DrawnCollators::<Runtime>::put(pallet_validator_collators::EraCollators {
			era,
			collators: frame_support::BoundedVec::truncate_from(drawn),
		});
		Reporter::ensure_successful_report(blocks)
	}
}

/// Whether the last runtime upgrade ran a `spec_version` below `version`.
///
/// Gates the one-off migrations of the upgrade that turns validator collation on.
pub fn upgraded_before<Runtime: frame_system::Config>(version: u32) -> bool {
	frame_system::LastRuntimeUpgrade::<Runtime>::get()
		.is_none_or(|last| last.spec_version.0 < version)
}

/// Sets the cap with `set_max_collators` unless governance already stored one.
pub fn set_max_collators_unless_stored<Runtime: pallet_validator_collators::Config>(
	max: CollatorDraw,
) -> Weight {
	let read = <Runtime as frame_system::Config>::DbWeight::get().reads(1);
	if MaxCollators::<Runtime>::exists() {
		log::info!(target: LOG_TARGET, "cap already stored, kept");
		return read;
	}
	if let Err(error) = pallet_validator_collators::Pallet::<Runtime>::set_max_collators(
		RawOrigin::Root.into(),
		max,
	) {
		log::error!(target: LOG_TARGET, "failed to set the cap {max:?}: {error:?}");
	}
	read.saturating_add(
		<<Runtime as pallet_validator_collators::Config>::WeightInfo as pallet_validator_collators::WeightInfo>::set_max_collators(),
	)
}

/// Cap set on each collating chain when validator collation is first turned on. Goes away with the
/// migrations that set it.
pub const INITIAL_MAX_COLLATORS: u32 = 20;

/// Sets the cap to `UpTo(Max)` at the upgrade to `Version`, unless governance already set one.
pub struct SetMaxCollators<Runtime, Max, Version>(PhantomData<(Runtime, Max, Version)>);

impl<Runtime, Max, Version> OnRuntimeUpgrade for SetMaxCollators<Runtime, Max, Version>
where
	Runtime: pallet_validator_collators::Config,
	Max: Get<u32>,
	Version: Get<u32>,
{
	fn on_runtime_upgrade() -> Weight {
		let read = <Runtime as frame_system::Config>::DbWeight::get().reads(1);
		match upgraded_before::<Runtime>(Version::get()) {
			true => read.saturating_add(set_max_collators_unless_stored::<Runtime>(
				CollatorDraw::UpTo(Max::get()),
			)),
			false => read,
		}
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<Vec<u8>, sp_runtime::TryRuntimeError> {
		let stored = MaxCollators::<Runtime>::exists().then(MaxCollators::<Runtime>::get);
		Ok((upgraded_before::<Runtime>(Version::get()), stored).encode())
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
		let (gated_in, stored): (bool, Option<CollatorDraw>) =
			codec::Decode::decode(&mut &state[..]).map_err(|_| "cannot decode the pre-state")?;
		if !gated_in {
			return Ok(());
		}
		let expected = stored.unwrap_or(CollatorDraw::UpTo(Max::get()));
		frame_support::ensure!(MaxCollators::<Runtime>::get() == expected, "unexpected cap");
		Ok(())
	}
}
