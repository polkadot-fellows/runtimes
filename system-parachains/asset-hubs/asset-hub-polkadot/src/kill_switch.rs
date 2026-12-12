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

//! The kill switch and the tx-pause instance it drives.
//!
//! Governance can pause one of the [`KillSwitchGroup`]s, or a single call, in steps. Each step is
//! a level with its own origin and its own limit on how long it pauses for:
//!
//! | Level | Origin | Pauses for |
//! | --- | --- | --- |
//! | 1 | the Fellowship's bots on Collectives | `BotPauseDuration`, 1 hour |
//! | 2 | Fellowship fast track, about 15% of rank 3+ | `FastPauseDuration`, 12 hours |
//! | 3 | Fellowship fast track, about 45% of rank 3+ | `WidePauseDuration`, 2 days |
//! | 4 | the Fellowship's voice | `FellowshipPauseDuration`, 7 days |
//! | 255 | Root | until it's lifted |
//!
//! A pause can only be raised by a higher level, so every step acts on a pause once. The
//! Fellowship can also renew its own pause, to keep it going for a fix that takes longer than a
//! week. When a pause runs out, levels up to the highest it reached can't pause the same target
//! again for `Cooldown`, 7 days. When a pause is lifted, the levels below whoever lifted it can't
//! either. A single call counts the cooldowns of the groups it's in, so a group on cooldown can't
//! be paused call by call.
//!
//! The Fellowship's voice and Root can lift a pause up to their level. The bots and the fast
//! tracks can't lift anything. Nothing but the kill switch can pause or unpause through tx-pause.

use super::*;
use crate::xcm_config::KillSwitchTracks;
use frame_support::traits::{
	Contains, EnsureOrigin, EnsureOriginWithArg, GetCallMetadata, NeverEnsureOrigin,
	PalletInfoAccess,
};
use pallet_kill_switch::{Level, PauseFor, PauseRight, Target};
use pallet_tx_pause::RuntimeCallNameOf;

/// The Fellowship's bots.
pub const BOT_LEVEL: Level = 1;
/// The Fellowship's first fast track.
pub const FAST_LEVEL: Level = 2;
/// The Fellowship's second fast track.
pub const WIDE_LEVEL: Level = 3;
/// The levels that come from [`KillSwitchTracks`] on Collectives, as their `GeneralIndex`.
pub const TRACK_LEVELS: [Level; 3] = [BOT_LEVEL, FAST_LEVEL, WIDE_LEVEL];
/// The Fellowship's voice.
pub const FELLOWSHIP_LEVEL: Level = 4;
/// Root.
pub const ROOT_LEVEL: Level = Level::MAX;

parameter_types! {
	pub const MaxNameLen: u32 = 256;
}

impl pallet_tx_pause::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type RuntimeCall = RuntimeCall;
	// Only the kill switch pauses and unpauses calls.
	type PauseOrigin = NeverEnsureOrigin<()>;
	type UnpauseOrigin = NeverEnsureOrigin<()>;
	type WhitelistedCalls = NeverPausable;
	type MaxNameLen = MaxNameLen;
	// Its calls can't be dispatched, so the weights don't matter.
	type WeightInfo = pallet_tx_pause::weights::SubstrateWeight<Runtime>;
}

/// Pallets whose calls can never be paused:
///
/// - what keeps the chain running, and what governance and the Fellowship need to step in,
/// - what other chains call over XCM, like bridge status reports and People chain updates,
/// - what takes unsigned or authorized transactions. Those don't pay fees, so a paused one would
///   still get into blocks for free.
///
/// Wrappers like `Utility` are in here too. The call filter still checks every call inside them.
pub fn never_pausable_pallets() -> [&'static str; 31] {
	[
		System::name(),
		ParachainSystem::name(),
		Timestamp::name(),
		Session::name(),
		CollatorSelection::name(),
		ValidatorCollators::name(),
		StakingPointsConverter::name(),
		XcmpQueue::name(),
		MessageQueue::name(),
		StakingRcClient::name(),
		MultiBlockElection::name(),
		MultiBlockElectionVerifier::name(),
		MultiBlockElectionUnsigned::name(),
		MultiBlockElectionSigned::name(),
		TxPause::name(),
		KillSwitch::name(),
		Preimage::name(),
		Scheduler::name(),
		Referenda::name(),
		ConvictionVoting::name(),
		Whitelist::name(),
		Utility::name(),
		Multisig::name(),
		Proxy::name(),
		Parameters::name(),
		ToKusamaXcmRouter::name(),
		MembersSubscriber::name(),
		AliasAccounts::name(),
		Pgas::name(),
		// Its ring proofs come in as fee-free transactions.
		DotnsGateway::name(),
		Claims::name(),
	]
}

/// Single calls that can never be paused, in pallets whose other calls can be:
///
/// - `PolkadotXcm::send`, so governance and the Fellowship can still send messages out,
/// - `apply_slash` of staking and pools. Staking applies slashes in its era hook, which pausing the
///   call doesn't stop, so a pause wouldn't help against a slashing bug, and unapplied slashes
///   block every staker's withdrawals. Pools apply a member's pending slash on withdrawal anyway.
/// - `receive_credit_trees` of NFT claims, which the People chain calls over XCM. It drops the
///   trees from its queue once they're sent, so a paused call would lose them until they're
///   replayed.
/// - `sweep_expired_trees` and `send_tree_deletions` of NFT claims, and `transfer` and `burn` of
///   Scarcity. They come in as fee-free transactions, so a paused one would still get into blocks
///   for free.
pub fn never_pausable_calls() -> [(&'static str, &'static str); 8] {
	[
		(PolkadotXcm::name(), "send"),
		(Staking::name(), "apply_slash"),
		(NominationPools::name(), "apply_slash"),
		(NftClaims::name(), "receive_credit_trees"),
		(NftClaims::name(), "sweep_expired_trees"),
		(NftClaims::name(), "send_tree_deletions"),
		(Scarcity::name(), "transfer"),
		(Scarcity::name(), "burn"),
	]
}

/// Every call of [`never_pausable_pallets`], and the [`never_pausable_calls`].
pub struct NeverPausable;
impl Contains<RuntimeCallNameOf<Runtime>> for NeverPausable {
	fn contains((pallet, call): &RuntimeCallNameOf<Runtime>) -> bool {
		never_pausable_pallets()
			.iter()
			.any(|never| never.as_bytes() == pallet.as_slice()) ||
			never_pausable_calls().iter().any(|(never_pallet, never_call)| {
				never_pallet.as_bytes() == pallet.as_slice() &&
					never_call.as_bytes() == call.as_slice()
			})
	}
}

/// Groups of calls that can be paused together on Asset Hub. Any other call can still be paused on
/// its own.
///
/// tx-pause works on whole calls, so a group covers every asset those calls touch, not a single
/// asset. It only stops extrinsics and XCM `Transact`. The precompiles (called directly or from a
/// contract), assets arriving over XCM, including from an account's authorized aliases, and swaps
/// for paying fees in another asset aren't covered yet.
#[derive(
	Clone,
	Copy,
	PartialEq,
	Eq,
	Debug,
	Encode,
	Decode,
	DecodeWithMemTracking,
	scale_info::TypeInfo,
	MaxEncodedLen,
)]
pub enum KillSwitchGroup {
	/// Minting through the PSM. Redeeming keeps working, so holders can still get out.
	#[codec(index = 0)]
	PsmMint,
	/// Swaps and liquidity changes in asset conversion pools, and Snowbridge tips, which swap
	/// through them. Also pauses `PolkadotXcm::execute`, since `ExchangeAsset` swaps through the
	/// same pools.
	#[codec(index = 1)]
	Swaps,
	/// Moving local and foreign assets, and pool LP tokens. Also pauses `PolkadotXcm::execute`,
	/// since a local XCM can move them too, and adding XCM aliases, since an alias can move them
	/// from another chain.
	#[codec(index = 2)]
	AssetTransfers,
	/// Sending assets to other chains, and adding XCM aliases.
	#[codec(index = 3)]
	XcmTransfers,
	/// Redeeming through the PSM.
	#[codec(index = 4)]
	PsmRedeem,
	/// Everything that moves staked funds or rewards, for direct staking and pools. Pausing it is
	/// cheap: unbonding takes 28 days anyway and rewards stay claimable for 84 eras. `bond_extra`
	/// and `unbond` of pools pay out pending rewards first, so they're in too.
	#[codec(index = 5)]
	Staking,
}

impl KillSwitchGroup {
	/// The calls this group pauses, by pallet.
	fn calls(&self) -> Vec<(&'static str, &'static [&'static str])> {
		const EXECUTE: &[&str] = &["execute"];
		const EXECUTE_AND_ALIAS: &[&str] = &["execute", "add_authorized_alias"];
		const MINT: &[&str] = &["mint"];
		const REDEEM: &[&str] = &["redeem"];
		const TIP: &[&str] = &["add_tip"];
		const STAKING: &[&str] = &[
			"payout_stakers",
			"payout_stakers_by_page",
			"bond",
			"bond_extra",
			"rebond",
			"unbond",
			"withdraw_unbonded",
		];
		const POOLS: &[&str] = &[
			"join",
			"create",
			"create_with_pool_id",
			"bond_extra",
			"bond_extra_other",
			"unbond",
			"withdraw_unbonded",
			"pool_withdraw_unbonded",
			"claim_payout",
			"claim_payout_other",
			"claim_commission",
		];
		const SWAPS: &[&str] = &[
			"swap_exact_tokens_for_tokens",
			"swap_tokens_for_exact_tokens",
			"add_liquidity",
			"remove_liquidity",
		];
		const ASSET_TRANSFERS: &[&str] = &[
			"transfer",
			// The asset's admin can move anyone's balance with it.
			"force_transfer",
			"transfer_keep_alive",
			"transfer_approved",
			"transfer_all",
			"approve_transfer",
		];
		const XCM_TRANSFERS: &[&str] = &[
			"transfer_assets",
			"transfer_assets_using_type_and_then",
			"limited_reserve_transfer_assets",
			"limited_teleport_assets",
			"reserve_transfer_assets",
			"teleport_assets",
			"execute",
			"add_authorized_alias",
		];
		match self {
			Self::PsmMint => vec![(Psm::name(), MINT)],
			Self::PsmRedeem => vec![(Psm::name(), REDEEM)],
			Self::Swaps => vec![
				(AssetConversion::name(), SWAPS),
				(SnowbridgeSystemFrontend::name(), TIP),
				(PolkadotXcm::name(), EXECUTE),
			],
			Self::AssetTransfers => vec![
				(Assets::name(), ASSET_TRANSFERS),
				(ForeignAssets::name(), ASSET_TRANSFERS),
				(PoolAssets::name(), ASSET_TRANSFERS),
				(PolkadotXcm::name(), EXECUTE_AND_ALIAS),
			],
			Self::XcmTransfers => vec![(PolkadotXcm::name(), XCM_TRANSFERS)],
			Self::Staking => vec![(Staking::name(), STAKING), (NominationPools::name(), POOLS)],
		}
	}
}

/// The Fellowship's voice from Collectives.
type FellowshipVoice = EnsureXcm<IsFellowshipVoice<FellowshipLocation>>;

/// Who can pause, at which level and for how long, see the table at the top.
pub struct KillSwitchPauseOrigin;
impl EnsureOriginWithArg<RuntimeOrigin, Target<KillSwitchGroup, RuntimeCallNameOf<Runtime>>>
	for KillSwitchPauseOrigin
{
	type Success = PauseRight<BlockNumber>;

	fn try_origin(
		o: RuntimeOrigin,
		_: &Target<KillSwitchGroup, RuntimeCallNameOf<Runtime>>,
	) -> Result<Self::Success, RuntimeOrigin> {
		use dynamic_params::kill_switch::*;

		let o = match <EnsureRoot<AccountId> as EnsureOrigin<_>>::try_origin(o) {
			Ok(_) =>
				return Ok(PauseRight {
					level: ROOT_LEVEL,
					duration: PauseFor::UntilLifted,
					renewable: false,
				}),
			Err(o) => o,
		};
		let (level, duration, renewable) =
			if <FellowshipVoice as EnsureOrigin<_>>::try_origin(o.clone()).is_ok() {
				// It can also lift pauses, so it can keep its own going for a fix that takes
				// longer than a week.
				(FELLOWSHIP_LEVEL, FellowshipPauseDuration::get(), true)
			} else {
				let location =
					<EnsureXcm<KillSwitchTracks> as EnsureOrigin<_>>::try_origin(o.clone())?;
				let Some(level) = KillSwitchTracks::level(&location) else { return Err(o) };
				let duration = match level {
					BOT_LEVEL => BotPauseDuration::get(),
					FAST_LEVEL => FastPauseDuration::get(),
					// `level` only gives back one of `TRACK_LEVELS`.
					_ => WidePauseDuration::get(),
				};
				(level, duration, false)
			};
		// Governance turns a level off by setting its duration to zero.
		if duration == 0 {
			return Err(o);
		}
		Ok(PauseRight { level, duration: PauseFor::Blocks(duration), renewable })
	}

	/// The Fellowship's voice, so the pause has an end and goes through the expiry list.
	#[cfg(feature = "runtime-benchmarks")]
	fn try_successful_origin(
		_: &Target<KillSwitchGroup, RuntimeCallNameOf<Runtime>>,
	) -> Result<RuntimeOrigin, ()> {
		let voice = FellowshipLocation::get()
			.pushed_with_interior(Plurality { id: BodyId::Technical, part: BodyPart::Voice })
			.map_err(|_| ())?;
		Ok(pallet_xcm::Origin::Xcm(voice).into())
	}
}

/// The Fellowship's voice can lift pauses up to its level, Root anything.
pub struct KillSwitchUnpauseOrigin;
impl EnsureOriginWithArg<RuntimeOrigin, Target<KillSwitchGroup, RuntimeCallNameOf<Runtime>>>
	for KillSwitchUnpauseOrigin
{
	type Success = Level;

	fn try_origin(
		o: RuntimeOrigin,
		_: &Target<KillSwitchGroup, RuntimeCallNameOf<Runtime>>,
	) -> Result<Level, RuntimeOrigin> {
		let o = match <EnsureRoot<AccountId> as EnsureOrigin<_>>::try_origin(o) {
			Ok(_) => return Ok(ROOT_LEVEL),
			Err(o) => o,
		};
		<FellowshipVoice as EnsureOrigin<_>>::try_origin(o).map(|_| FELLOWSHIP_LEVEL)
	}

	#[cfg(feature = "runtime-benchmarks")]
	fn try_successful_origin(
		_: &Target<KillSwitchGroup, RuntimeCallNameOf<Runtime>>,
	) -> Result<RuntimeOrigin, ()> {
		Ok(RuntimeOrigin::root())
	}
}

/// The groups and their calls.
pub struct KillSwitchGroups;
impl pallet_kill_switch::PauseGroups<KillSwitchGroup, RuntimeCallNameOf<Runtime>>
	for KillSwitchGroups
{
	fn all() -> Vec<KillSwitchGroup> {
		use KillSwitchGroup::*;
		vec![PsmMint, PsmRedeem, Swaps, AssetTransfers, XcmTransfers, Staking]
	}

	fn groups_of(call: &RuntimeCallNameOf<Runtime>) -> Vec<KillSwitchGroup> {
		Self::all()
			.into_iter()
			.filter(|group| Self::calls(group).contains(call))
			.collect()
	}

	fn calls(group: &KillSwitchGroup) -> Vec<RuntimeCallNameOf<Runtime>> {
		group
			.calls()
			.into_iter()
			.flat_map(|(pallet, calls)| calls.iter().map(move |call| (pallet, *call)))
			.map(|(pallet, call)| {
				Some((
					pallet.as_bytes().to_vec().try_into().ok()?,
					call.as_bytes().to_vec().try_into().ok()?,
				))
			})
			// A name longer than `MaxNameLen` leaves the group empty, so `integrity_test` fails
			// instead of the group quietly pausing less.
			.collect::<Option<_>>()
			.unwrap_or_default()
	}
}

/// Every call that exists in the runtime. tx-pause still refuses the [`NeverPausable`] ones.
pub struct ExistingCall;
impl Contains<RuntimeCallNameOf<Runtime>> for ExistingCall {
	fn contains((pallet, call): &RuntimeCallNameOf<Runtime>) -> bool {
		let (Ok(pallet), Ok(call)) = (core::str::from_utf8(pallet), core::str::from_utf8(call))
		else {
			return false;
		};
		// `get_call_names` panics for a pallet that doesn't exist.
		RuntimeCall::get_module_names().contains(&pallet) &&
			RuntimeCall::get_call_names(pallet).contains(&call)
	}
}

#[cfg(feature = "runtime-benchmarks")]
pub struct KillSwitchBenchmarkHelper;
#[cfg(feature = "runtime-benchmarks")]
impl pallet_kill_switch::BenchmarkHelper<KillSwitchGroup> for KillSwitchBenchmarkHelper {
	fn group() -> KillSwitchGroup {
		// The one with the most calls.
		KillSwitchGroup::AssetTransfers
	}
}

impl pallet_kill_switch::Config for Runtime {
	type Group = KillSwitchGroup;
	type CallName = RuntimeCallNameOf<Runtime>;
	type Groups = KillSwitchGroups;
	type ValidCall = ExistingCall;
	type TransactionPause = TxPause;
	type PauseOrigin = KillSwitchPauseOrigin;
	type UnpauseOrigin = KillSwitchUnpauseOrigin;
	type BlockNumberProvider = RelaychainDataProvider<Runtime>;
	type Cooldown = dynamic_params::kill_switch::Cooldown;
	// `AssetTransfers` is the biggest group, with 20 calls.
	type MaxCallsPerTarget = ConstU32<24>;
	// Groups and single calls together, far more than governance would ever have running.
	type MaxActivePauses = ConstU32<64>;
	type WeightInfo = weights::pallet_kill_switch::WeightInfo<Runtime>;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = KillSwitchBenchmarkHelper;
}

#[cfg(test)]
mod tests {
	use super::*;
	use frame_support::traits::GetCallMetadata;
	use pallet_kill_switch::PauseGroups;

	#[test]
	fn every_group_call_exists() {
		for group in KillSwitchGroups::all() {
			for (pallet, calls) in group.calls() {
				let known = RuntimeCall::get_call_names(pallet);
				for call in calls {
					assert!(known.contains(call), "{pallet}::{call} doesn't exist");
				}
			}
			// None got dropped for being too long.
			let expected: usize = group.calls().iter().map(|(_, calls)| calls.len()).sum();
			assert_eq!(KillSwitchGroups::calls(&group).len(), expected);
			assert!(KillSwitchGroups::calls(&group).iter().all(ExistingCall::contains));
		}
	}

	#[test]
	fn no_group_touches_a_whitelisted_call() {
		for group in KillSwitchGroups::all() {
			for call in KillSwitchGroups::calls(&group) {
				assert!(!NeverPausable::contains(&call), "{group:?} would pause {call:?}");
			}
		}
	}

	/// A new pallet has to go here or into [`never_pausable_pallets`], so nobody adds one whose
	/// calls anyone can pause without thinking about it.
	#[test]
	fn every_pallet_is_pausable_or_not() {
		let pausable = [
			ParachainInfo::name(),
			WeightReclaim::name(),
			MultiBlockMigrations::name(),
			Balances::name(),
			TransactionPayment::name(),
			AssetTxPayment::name(),
			Vesting::name(),
			Dap::name(),
			Authorship::name(),
			Aura::name(),
			AuraExt::name(),
			PolkadotXcm::name(),
			CumulusXcm::name(),
			SnowbridgeSystemFrontend::name(),
			Indices::name(),
			VerifySignature::name(),
			Assets::name(),
			Uniques::name(),
			Nfts::name(),
			ForeignAssets::name(),
			PoolAssets::name(),
			AssetConversion::name(),
			Psm::name(),
			AssetsFreezer::name(),
			AssetsHolder::name(),
			Treasury::name(),
			Origins::name(),
			Bounties::name(),
			ChildBounties::name(),
			AssetRate::name(),
			MultiAssetBounties::name(),
			NominationPools::name(),
			VoterList::name(),
			DelegatedStaking::name(),
			Staking::name(),
			Revive::name(),
			AssetsPrecompiles::name(),
			AssetsPrecompilesPermit::name(),
			VestingPrecompiles::name(),
			NftClaims::name(),
			OriginRestriction::name(),
			NetworkSuffix::name(),
			Scarcity::name(),
			PgasAllowance::name(),
			AhOps::name(),
		];
		let never = never_pausable_pallets();
		for pallet in RuntimeCall::get_module_names() {
			let listed = pausable.contains(pallet) as u8 + never.contains(pallet) as u8;
			assert_eq!(listed, 1, "{pallet} must be either pausable or never pausable");
		}
	}

	#[test]
	fn never_pausable_calls_exist() {
		for (pallet, call) in never_pausable_calls() {
			assert!(RuntimeCall::get_call_names(pallet).contains(&call), "{pallet}::{call}");
		}
	}

	#[test]
	fn existing_call_only_takes_real_calls() {
		let name = |pallet: &str, call: &str| -> RuntimeCallNameOf<Runtime> {
			(
				pallet.as_bytes().to_vec().try_into().unwrap(),
				call.as_bytes().to_vec().try_into().unwrap(),
			)
		};
		assert!(ExistingCall::contains(&name("Balances", "transfer_allow_death")));
		assert!(!ExistingCall::contains(&name("Balances", "no_such_call")));
		// Doesn't panic for a pallet that doesn't exist.
		assert!(!ExistingCall::contains(&name("NoSuchPallet", "transfer")));
		assert!(!ExistingCall::contains(&(
			vec![0xff].try_into().unwrap(),
			vec![].try_into().unwrap()
		)));
	}
}
