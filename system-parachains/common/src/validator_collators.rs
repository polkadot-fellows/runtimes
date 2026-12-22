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
use pallet_validator_collators::{CollatorDraw, MaxCollators, ReportAuthoredBlocks};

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

/// Session manager for the chains where validators collate. It builds each session's list of Aura
/// authors from the invulnerables and candidates of `pallet-collator-selection` and the validators
/// drawn by `pallet-validator-collators`.
///
/// Each invulnerable is followed by an even share of the drawn validators, then come the
/// candidates. Invulnerable `i` gets the drawn validators from `i * drawn / invulnerables` up to
/// `(i + 1) * drawn / invulnerables`, both rounded down, so shares differ by at most one. With 3
/// invulnerables, 2 candidates and 5 drawn validators the shares are 1, 2 and 2:
/// `inv0 d0 inv1 d1 d2 inv2 d3 d4 cand0 cand1`.
///
/// Aura has no fallback author, so a drawn validator that runs no collator leaves its slot empty.
/// Spread out this way, at most `ceil(drawn / invulnerables)` empty slots come in a row instead of
/// one long gap. Candidates are permissionless and come last, so one that withholds its block
/// can't make a drawn validator miss its slot. Without invulnerables, each candidate is followed
/// by an even share of the drawn validators.
///
/// Aura keeps at most `MaxAuthorities` authors, and only drawn validators are left out.
/// `pallet-session` then drops accounts without keys, which can join two runs of drawn validators.
pub struct InterleavedSessionManager<Runtime>(PhantomData<Runtime>);

/// Puts `drawn` after the first `num_invulnerables` accounts of `collators`, see
/// [`InterleavedSessionManager`]. `collators` holds the invulnerables then the candidates.
fn interleave<ValidatorId: Clone + Ord>(
	collators: Option<Vec<ValidatorId>>,
	drawn: Option<Vec<ValidatorId>>,
	num_invulnerables: u32,
	max_authorities: u32,
) -> Option<Vec<ValidatorId>> {
	let (collators, drawn) = match (collators, drawn) {
		(Some(collators), Some(drawn)) => (collators, drawn),
		(collators, None) => return collators,
		(None, drawn) => return drawn,
	};
	let mut seen = BTreeSet::new();
	let collators: Vec<_> = collators.into_iter().filter(|id| seen.insert(id.clone())).collect();
	let room = (max_authorities as usize).saturating_sub(collators.len());
	let drawn: Vec<_> = drawn.into_iter().filter(|id| seen.insert(id.clone())).take(room).collect();
	let num_gaps = match (num_invulnerables as usize).min(collators.len()) {
		0 => collators.len(),
		num_gaps => num_gaps,
	};
	if num_gaps == 0 {
		return Some(drawn);
	}
	let num_drawn = drawn.len();
	let mut drawn = drawn.into_iter();
	let mut authors = Vec::with_capacity(collators.len() + num_drawn);
	for (i, collator) in collators.into_iter().enumerate() {
		authors.push(collator);
		if i < num_gaps {
			// The gap after `collators[i]` takes
			// `drawn[i * num_drawn / num_gaps..(i + 1) * num_drawn / num_gaps]`.
			authors.extend(
				drawn.by_ref().take((i + 1) * num_drawn / num_gaps - i * num_drawn / num_gaps),
			);
		}
	}
	Some(authors)
}

impl<Runtime> InterleavedSessionManager<Runtime>
where
	Runtime: pallet_collator_selection::Config
		+ pallet_validator_collators::Config
		+ pallet_aura::Config,
{
	fn interleave(
		collators: Option<Vec<Runtime::AccountId>>,
		drawn: Option<Vec<Runtime::AccountId>>,
	) -> Option<Vec<Runtime::AccountId>> {
		let num_invulnerables =
			pallet_collator_selection::Invulnerables::<Runtime>::decode_len().unwrap_or_default();
		let max_authorities = <Runtime as pallet_aura::Config>::MaxAuthorities::get();
		interleave(collators, drawn, num_invulnerables as u32, max_authorities)
	}
}

impl<Runtime> pallet_session::SessionManager<Runtime::AccountId>
	for InterleavedSessionManager<Runtime>
where
	Runtime: pallet_collator_selection::Config
		+ pallet_validator_collators::Config
		+ pallet_aura::Config,
{
	fn new_session(new_index: u32) -> Option<Vec<Runtime::AccountId>> {
		Self::interleave(
			pallet_collator_selection::Pallet::<Runtime>::new_session(new_index),
			pallet_validator_collators::Pallet::<Runtime>::new_session(new_index),
		)
	}

	fn new_session_genesis(new_index: u32) -> Option<Vec<Runtime::AccountId>> {
		Self::interleave(
			pallet_collator_selection::Pallet::<Runtime>::new_session_genesis(new_index),
			pallet_validator_collators::Pallet::<Runtime>::new_session_genesis(new_index),
		)
	}

	fn start_session(start_index: u32) {
		pallet_collator_selection::Pallet::<Runtime>::start_session(start_index);
		pallet_validator_collators::Pallet::<Runtime>::start_session(start_index);
	}

	fn end_session(end_index: u32) {
		pallet_collator_selection::Pallet::<Runtime>::end_session(end_index);
		pallet_validator_collators::Pallet::<Runtime>::end_session(end_index);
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

/// Whether the last runtime upgrade ran a `spec_version` below `version`.
///
/// Gates the one-off migrations of the upgrade that turns validator collation on.
pub fn upgraded_before<Runtime: frame_system::Config>(version: u32) -> bool {
	frame_system::LastRuntimeUpgrade::<Runtime>::get()
		.is_none_or(|last| last.spec_version.0 < version)
}

/// Sets the cap with `set_max_collators` if the stored one differs.
pub fn set_max_collators_if_different<Runtime: pallet_validator_collators::Config>(
	max: CollatorDraw,
) -> Weight {
	let read = <Runtime as frame_system::Config>::DbWeight::get().reads(1);
	if MaxCollators::<Runtime>::get() == max {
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

/// Sets the cap to `UpTo(Max)` at the upgrade to `Version`, also over a cap governance set.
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
			true => read.saturating_add(set_max_collators_if_different::<Runtime>(
				CollatorDraw::UpTo(Max::get()),
			)),
			false => read,
		}
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<Vec<u8>, sp_runtime::TryRuntimeError> {
		let gated_in = upgraded_before::<Runtime>(Version::get());
		frame_support::ensure!(
			!gated_in ||
				!MaxCollators::<Runtime>::exists() ||
				MaxCollators::<Runtime>::get() == CollatorDraw::UpTo(Max::get()),
			"a stored cap would be replaced"
		);
		Ok(gated_in.encode())
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
		let gated_in: bool =
			codec::Decode::decode(&mut &state[..]).map_err(|_| "cannot decode the pre-state")?;
		frame_support::ensure!(
			!gated_in || MaxCollators::<Runtime>::get() == CollatorDraw::UpTo(Max::get()),
			"unexpected cap"
		);
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// `invulnerables` accounts from `0`, then `candidates`, and `num_drawn` drawn validators from
	/// `1000`.
	fn sets(invulnerables: u32, candidates: u32, num_drawn: u32) -> (Vec<u32>, Vec<u32>) {
		((0..invulnerables + candidates).collect(), (1000..1000 + num_drawn).collect())
	}

	fn is_drawn(id: &u32) -> bool {
		*id >= 1000
	}

	/// Longest run of drawn validators in Aura's ring of authors.
	fn longest_ring_run(authors: &[u32]) -> usize {
		if authors.iter().all(is_drawn) {
			return authors.len();
		}
		let (mut longest, mut run) = (0, 0);
		for id in authors.iter().chain(authors.iter()) {
			run = if is_drawn(id) { run + 1 } else { 0 };
			longest = longest.max(run);
		}
		longest
	}

	/// Whether a drawn validator directly follows a candidate, across the wrap too.
	fn drawn_follows_a_candidate(authors: &[u32], invulnerables: u32) -> bool {
		let is_candidate = |id: &u32| !is_drawn(id) && *id >= invulnerables;
		authors
			.iter()
			.zip(authors.iter().cycle().skip(1))
			.any(|(id, next)| is_candidate(id) && is_drawn(next))
	}

	fn interleave_all(collators: &[u32], drawn: &[u32], num_invulnerables: u32) -> Vec<u32> {
		interleave(Some(collators.to_vec()), Some(drawn.to_vec()), num_invulnerables, u32::MAX)
			.expect("both sides are set")
	}

	#[test]
	fn longest_run_of_drawn_validators_is_the_ceiling_over_the_invulnerables() {
		// (invulnerables, candidates, drawn, longest run)
		let cases = [
			(10, 4, 20, 2),
			(8, 0, 20, 3),
			(14, 0, 14, 1),
			(3, 11, 20, 7),
			// Without invulnerables each candidate is followed by an even share.
			(0, 4, 8, 2),
		];
		for (invulnerables, candidates, m, longest) in cases {
			let case = format!("{invulnerables} + {candidates} + {m}");
			// GIVEN invulnerables, candidates and drawn validators
			let (a, b) = sets(invulnerables, candidates, m);
			// WHEN they are interleaved
			let authors = interleave_all(&a, &b, invulnerables);
			// THEN drawn validators that run no collator cost a few slots in a row, not one long
			// gap
			assert_eq!(longest_ring_run(&authors), longest, "{case}");
			// AND no candidate is followed by a drawn validator while there are invulnerables
			if invulnerables > 0 {
				assert!(!drawn_follows_a_candidate(&authors, invulnerables), "{case}");
			}
		}
	}

	#[test]
	fn exact_order_is_pinned() {
		// GIVEN small sets
		// WHEN they are interleaved
		// THEN the order is fixed. A change of the formula moves the slots at the first rotation
		// after the upgrade.
		assert_eq!(interleave_all(&[1, 2], &[10], 2), vec![1, 2, 10]);
		assert_eq!(interleave_all(&[1, 2], &[10, 11], 2), vec![1, 10, 2, 11]);
		assert_eq!(interleave_all(&[1, 2, 3], &[10, 11, 12], 2), vec![1, 10, 2, 11, 12, 3]);
		assert_eq!(interleave_all(&[1, 2, 3], &[10, 11], 0), vec![1, 2, 10, 3, 11]);
	}

	#[test]
	fn any_sizes_keep_the_bound_the_order_and_every_account_once() {
		for n in 1..=30u32 {
			// A count above `n` is capped to `n`.
			for counted in 0..=n + 2 {
				let invulnerables = counted.min(n);
				for m in 0..=60u32 {
					let case = format!("{counted} counted, {invulnerables} of {n} + {m}");
					// GIVEN n invulnerables and candidates, and m drawn validators
					let (a, b) = sets(invulnerables, n - invulnerables, m);
					// WHEN they are interleaved
					let authors = interleave_all(&a, &b, counted);
					// THEN a count above n gives the same order as a count of n
					assert_eq!(authors, interleave_all(&a, &b, invulnerables), "{case}");
					// AND the longest run, wrap included, is ceil(m / invulnerables), or
					// ceil(m / n) without invulnerables
					let gaps = if invulnerables == 0 { n } else { invulnerables };
					assert_eq!(longest_ring_run(&authors), m.div_ceil(gaps) as usize, "{case}");
					// AND no candidate is followed by a drawn validator
					if invulnerables > 0 {
						assert!(!drawn_follows_a_candidate(&authors, invulnerables), "{case}");
					}
					// AND the first account of `a` still opens the round
					assert_eq!(authors.first(), a.first(), "{case}");
					// AND every account is there once, each side in its own order
					assert_eq!(authors.len(), a.len() + b.len(), "{case}");
					let (drawn, not_drawn): (Vec<u32>, Vec<u32>) =
						authors.iter().partition(|id| is_drawn(id));
					assert_eq!(not_drawn, a, "{case}");
					assert_eq!(drawn, b, "{case}");
				}
			}
		}
	}

	#[test]
	fn aura_limit_leaves_out_only_drawn_validators() {
		// GIVEN 10 invulnerables, 4 candidates, 20 drawn validators and room for 20 authors
		let (a, b) = sets(10, 4, 20);
		// WHEN they are interleaved
		let authors = interleave(Some(a.clone()), Some(b.clone()), 10, 20).expect("both are set");
		// THEN every invulnerable and candidate keeps a slot, and only the first 6 drawn validators
		assert_eq!(authors.len(), 20);
		let (drawn, not_drawn): (Vec<u32>, Vec<u32>) = authors.iter().partition(|id| is_drawn(id));
		assert_eq!(not_drawn, a);
		assert_eq!(drawn, b[..6]);
		// AND the bound still holds
		assert_eq!(longest_ring_run(&authors), 1);

		// GIVEN more invulnerables and candidates than room
		// WHEN they are interleaved
		// THEN no drawn validator is added
		let authors = interleave(Some(a.clone()), Some(b), 10, 12).expect("both are set");
		assert_eq!(authors, a);
	}

	#[test]
	fn a_drawn_invulnerable_or_candidate_keeps_its_place() {
		// GIVEN a drawn validator that is also an invulnerable, and duplicates on each side
		// WHEN they are interleaved
		let authors = interleave_all(&[1, 2, 1, 3], &[2, 10, 10, 11], 3);
		// THEN each account appears once, the invulnerable in its place, as with the union
		assert_eq!(authors, vec![1, 2, 10, 3, 11]);
	}

	#[test]
	fn a_missing_side_changes_nothing() {
		// GIVEN one side has no new set
		// THEN the other side's set is used unchanged, and no set from either keeps the session
		assert_eq!(interleave(Some(vec![1, 1]), None, 1, u32::MAX), Some(vec![1, 1]));
		assert_eq!(interleave(None, Some(vec![10, 10]), 1, u32::MAX), Some(vec![10, 10]));
		assert_eq!(interleave::<u32>(None, None, 1, u32::MAX), None);
	}

	#[test]
	fn without_invulnerables_or_candidates_only_drawn_validators_remain() {
		// GIVEN no invulnerables or candidates
		// WHEN validators are drawn
		// THEN they make the whole set, without a division by zero
		assert_eq!(interleave(Some(vec![]), Some(vec![10, 11, 10]), 0, 10), Some(vec![10, 11]));
		// AND no drawn validators leave the invulnerables and candidates
		assert_eq!(interleave(Some(vec![1, 2]), Some(vec![]), 1, 10), Some(vec![1, 2]));
	}
}
