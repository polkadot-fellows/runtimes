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

//! The operational pallet for the Relay Chain, designed to manage and facilitate the migration of
//! the parachain registrar, HRMP and the accounts holding their deposits from the Relay Chain to
//! the Coretime chain. This pallet works alongside its counterpart, `pallet_ct_migrator`, which
//! handles migration processes on the Coretime chain side.
//!
//! This pallet is responsible for controlling the initiation, progression, and completion of the
//! migration process, including managing its various stages and transferring the necessary data.
//! The pallet directly accesses the storage of other pallets for read/write operations while
//! maintaining compatibility with their existing APIs.
//!
//! Every `TODO(ahm-v2)` here and in `pallet-ct-migrator` is work this migration needs before it
//! runs for real. Go through all of them before release.
//!
//! This pallet follows `pallet_rc_migrator` (removed in polkadot-fellows/runtimes#1016, readable at
//! <https://github.com/polkadot-fellows/runtimes/tree/985df25829b3385730ff66acc50161ac57f0692c/pallets/rc-migrator>).

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

#[cfg(test)]
mod mock;
#[cfg(feature = "std")]
pub mod test_utils;
#[cfg(test)]
mod tests;
pub mod transaction_extension;
pub mod xcm_config;

pub mod accounts;
pub mod proxy;
pub mod sweep;

pub use pallet::*;
pub use transaction_extension::DenySignedOnceMigrationStarts;

use alloc::{vec, vec::Vec};
use codec::Compact;
use frame_support::{
	defensive, defensive_assert,
	dispatch::DispatchErrorWithPostInfo,
	pallet_prelude::*,
	sp_runtime::traits::Saturating,
	storage::with_storage_layer,
	traits::{
		fungible::{Inspect, Mutate},
		tokens::{Fortitude, Precision, Preservation},
		Contains, EnsureOrigin, GetCallMetadata, Time,
	},
};
use frame_system::pallet_prelude::*;
use migrator_types::{MaxPortableProxies, PortableAccount, PortableProxy, PortableProxyType};
use polkadot_parachain_primitives::primitives::{HrmpChannelId, Id as ParaId};
use polkadot_runtime_common::paras_registrar;
use runtime_parachains::configuration;
use sp_core::H256;
use sp_runtime::{
	traits::{BlakeTwo256, Bounded, Hash as _},
	AccountId32,
};
use xcm::prelude::*;

const LOG_TARGET: &str = "runtime::rc2-migrator";

/// Per-block limits of the data stages. Set by [`Pallet::set_limits`].
///
/// An item is whatever the stage moves: an account, a proxy entry, a registrar or HRMP record.
#[derive(
	Encode,
	Decode,
	DecodeWithMemTracking,
	Clone,
	Copy,
	PartialEq,
	Eq,
	Debug,
	TypeInfo,
	MaxEncodedLen,
)]
pub struct BlockLimits {
	/// Items per message, at most [`Pallet::max_items_per_xcm`].
	pub items_per_xcm: u32,
	/// Messages sent per block; together at most [`Self::MAX_ITEMS_PER_BLOCK`] items.
	pub xcm_per_block: u32,
}

impl Default for BlockLimits {
	// TODO(ahm-v2): take the values from the benchmarks. These are guesses; v1 moved 1,600 items
	// and sent 10 messages a block.
	fn default() -> Self {
		Self { items_per_xcm: 20, xcm_per_block: 10 }
	}
}

impl BlockLimits {
	/// A teleport to Asset Hub uses one instruction per item and an XCM can have at most 100
	/// instructions, with two header instructions and a final `SetTopic` added by the router.
	const MAX_TELEPORTS_PER_XCM: u32 = 97;

	/// Soft limit on the DMP message size.
	///
	/// The hard limit should be about 64KiB which means that we stay well below that to avoid
	/// any trouble.
	pub const MAX_XCM_SIZE: u32 = 50_000;

	/// The most items a block may be told to move.
	pub const MAX_ITEMS_PER_BLOCK: u32 = 1600;

	/// Whether the limits are within their bounds, and neither is zero. `max_items_per_xcm` is
	/// [`Pallet::max_items_per_xcm`].
	pub fn validate(&self, max_items_per_xcm: u32) -> bool {
		(1..=max_items_per_xcm).contains(&self.items_per_xcm) &&
			(1..=Self::MAX_ITEMS_PER_BLOCK).contains(&self.items_per_block())
	}

	/// Items moved per block: as many as its messages carry.
	pub fn items_per_block(&self) -> u32 {
		self.items_per_xcm.saturating_mul(self.xcm_per_block)
	}
}

/// Total balance kept on the Relay Chain and total migrated, by destination.
#[derive(
	Encode,
	Decode,
	DecodeWithMemTracking,
	Clone,
	Copy,
	Default,
	PartialEq,
	Eq,
	Debug,
	TypeInfo,
	MaxEncodedLen,
)]
pub struct MigratedBalances {
	/// Issuance still on the Relay Chain. Seeded with the total issuance when the accounts stage
	/// starts, and falls as the stages burn balance here. Zero once the migration ends.
	pub kept: u128,
	/// Deposits burned here and re-established as holds on the Coretime chain.
	pub ct_reserved: u128,
	/// Free working buffer burned here and minted liquid on the Coretime chain.
	pub ct_free: u128,
	/// Free balance burned here and teleported to Asset Hub.
	pub ah_free: u128,
	/// Phantom issuance burned by the `TiCorrection` stage (issuance no account held).
	pub ti_corrected: u128,
	/// Legacy asset traps the `PayAssetTraps` stage paid out on Asset Hub. Nothing is burned here
	/// for them, so they do not come out of `kept`. A held asset trap is burned out of the trap
	/// account when it moves to Asset Hub, so it comes out of `kept` and is counted in `ah_free`.
	pub ah_asset_traps: u128,
}

/// The legacy asset traps of `pallet-xcm`, its `LegacyAssetTraps`: the number of times each was
/// made, under the hash of its claimer and assets. Both relays have the pallet as `XcmPallet`.
///
/// These are the traps made before polkadot-sdk stable2612. Their assets are in no account, and
/// claiming one mints them. None is added anymore, so [`Config::LegacyAssetTraps`] can list them
/// all.
#[frame_support::storage_alias(verbatim)]
pub type AssetTraps = StorageMap<XcmPallet, Identity, H256, u32, ValueQuery>;

/// The held asset traps of `pallet-xcm`: for each claimer and asset, the amount the claimer can
/// claim. Both relays have the pallet as `XcmPallet`.
///
/// These are the traps made since polkadot-sdk stable2612. Their assets are in the trap account,
/// [`Config::AssetTrapAccount`].
#[frame_support::storage_alias(verbatim)]
pub type HeldAssetTraps = StorageDoubleMap<
	XcmPallet,
	Blake2_128Concat,
	VersionedLocation,
	Blake2_128Concat,
	VersionedAssetId,
	u128,
	ValueQuery,
>;

/// A legacy XCM asset trap, as `pallet-xcm`'s `AssetsTrapped` event reported it.
#[derive(
	Encode, Decode, DecodeWithMemTracking, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen,
)]
pub struct AssetTrap {
	/// The location that may claim the assets.
	pub claimer: VersionedLocation,
	/// The assets, in the XCM version they were trapped in. For an XCM v1 trap, in any version.
	pub assets: VersionedAssets,
	/// Whether the trap was made under XCM v1, which the current XCM types can no longer write.
	pub xcm_v1: bool,
}

impl AssetTrap {
	/// The trap a failed message from `claimer` left behind when it held `amount` of this chain's
	/// native token, written in XCM `version`. A trap made while XCM v2 was current is written in
	/// v1, since v2 kept v1's assets.
	///
	/// `None` if the current XCM types cannot write the assets in that version.
	pub fn native(claimer: Location, version: u32, amount: u128) -> Option<Self> {
		let assets = VersionedAssets::from(Assets::from((Here, amount)));
		Some(match version {
			1 => Self { claimer: claimer.into(), assets, xcm_v1: true },
			_ => Self {
				claimer: claimer.into(),
				assets: assets.into_version(version).ok()?,
				xcm_v1: false,
			},
		})
	}

	/// The key `pallet-xcm` keeps this trap under: the hash of the claimer, in the current XCM
	/// version, and the assets.
	///
	/// `None` if no key can be worked out: the claimer has no form in the current XCM version,
	/// or an XCM v1 trap is not one [`Self::xcm_v1_preimage`] can write.
	pub fn hash(&self) -> Option<H256> {
		let claimer = Location::try_from(self.claimer.clone()).ok()?;
		if self.xcm_v1 {
			return Some(BlakeTwo256::hash(&Self::xcm_v1_preimage(
				&claimer,
				self.native_amount()?,
			)?));
		}
		Some(BlakeTwo256::hash_of(&(claimer, &self.assets)))
	}

	/// The bytes an XCM v1 trap of `amount` of the native token, claimable by `claimer`, is hashed
	/// from. Only for the claimers v1 traps have: a parachain, or an account here.
	///
	/// v1 wrote a lone native-token asset the way v3 does, under its own version byte, and a
	/// parachain the way the current version does. It wrote an account's network without the
	/// `Option` around it.
	fn xcm_v1_preimage(claimer: &Location, amount: u128) -> Option<Vec<u8>> {
		let mut preimage = match claimer.unpack() {
			(0, [Parachain(_)]) => claimer.encode(),
			(0, [Junction::AccountId32 { network, id }]) => {
				// v1's `NetworkId`: `Any`, `Named`, `Polkadot`, `Kusama`
				let network: u8 = match network {
					None => 0,
					Some(NetworkId::Polkadot) => 2,
					Some(NetworkId::Kusama) => 3,
					Some(_) => return None,
				};
				// no parents, one junction, `AccountId32`
				(0u8, 1u8, 1u8, network, id).encode()
			},
			_ => return None,
		};
		let asset = xcm::v3::MultiAsset {
			id: xcm::v3::AssetId::Concrete(xcm::v3::MultiLocation::here()),
			fun: xcm::v3::Fungibility::Fungible(amount),
		};
		// `VersionedMultiAssets::V1`
		preimage.push(1);
		preimage.extend(xcm::v3::MultiAssets::from(vec![asset]).encode());
		Some(preimage)
	}

	/// How much of this chain's native token one such trap holds. `None` if it holds anything
	/// else.
	pub fn native_amount(&self) -> Option<u128> {
		let assets = Assets::try_from(self.assets.clone()).ok()?;
		match assets.inner().as_slice() {
			[Asset { id: AssetId(id), fun: Fungibility::Fungible(amount) }]
				if *id == Location::here() =>
				Some(*amount),
			_ => None,
		}
	}

	/// The claimer's location from Asset Hub, see [`ah_beneficiary`].
	pub fn ah_beneficiary(&self, ah_para_id: u32) -> Option<Location> {
		ah_beneficiary(&self.claimer, ah_para_id)
	}
}

/// The location a legacy asset trap is paid to on Asset Hub, if Asset Hub has an account for its
/// `claimer`. A relay account and an account on Asset Hub are the account with the same ID
/// there, and Asset Hub itself is `Here`. Another parachain's path goes through the relay and
/// keeps the parachain ID.
///
/// `None` for every other claimer. A payout is a deposit to this location, and a deposit Asset
/// Hub cannot resolve to an account fails the message it is in, with every other payout in it.
/// So only the locations Asset Hub's `LocationToAccountId` is known to resolve are returned: a
/// sibling parachain, and inside one a pallet, an account or a body.
pub fn ah_beneficiary(claimer: &VersionedLocation, ah_para_id: u32) -> Option<Location> {
	let claimer = Location::try_from(claimer.clone()).ok()?;
	let account = |id: &[u8; 32]| Junction::AccountId32 { network: None, id: *id };
	match claimer.unpack() {
		(0, [Junction::AccountId32 { id, .. }]) => Some(Location::new(0, [account(id)])),
		(0, [Parachain(para)]) if *para == ah_para_id => Some(Location::here()),
		(0, [Parachain(para), Junction::AccountId32 { id, .. }]) if *para == ah_para_id =>
			Some(Location::new(0, [account(id)])),
		(0, [Parachain(para)]) => Some(Location::new(1, [Parachain(*para)])),
		(
			0,
			[Parachain(para), inside @ (PalletInstance(_) |
			Junction::AccountId32 { .. } |
			AccountKey20 { .. } |
			Plurality { .. })],
		) if *para != ah_para_id => Some(Location::new(1, [Parachain(*para), *inside])),
		_ => None,
	}
}

/// The location that claims a held asset trap once it has moved to Asset Hub: the `claimer`, as
/// Asset Hub names it. Any claimer has one, since nothing has to be resolved to an account.
///
/// An account here is the account with the same ID there, written the same way, which is how
/// Asset Hub names an account that signs a claim. Asset Hub itself is `Here`, and what is inside
/// it keeps only its local path. Everything else is seen through the relay: a parachain becomes
/// a sibling, and this chain becomes the parent.
///
/// `None` only if the current XCM version cannot write the location.
pub fn ah_claimer(claimer: &VersionedLocation, ah_para_id: u32) -> Option<Location> {
	let claimer = Location::try_from(claimer.clone()).ok()?;
	Some(match claimer.unpack() {
		(0, [Junction::AccountId32 { .. }]) => claimer,
		(0, [Parachain(para), ..]) if *para == ah_para_id => claimer.split_first_interior().0,
		(parents, _) => Location::new(parents.checked_add(1)?, claimer.interior().clone()),
	})
}

/// The total issuance against the balances the accounts stage read, so the `TiCorrection` stage
/// burns only the issuance no account held.
#[derive(
	Encode,
	Decode,
	DecodeWithMemTracking,
	Clone,
	Copy,
	Default,
	PartialEq,
	Eq,
	Debug,
	TypeInfo,
	MaxEncodedLen,
)]
pub struct IssuanceAudit {
	/// Total issuance when the accounts stage started its walk.
	pub starting_issuance: u128,
	/// The `free + reserved` of every account the walk visited, read before it was withdrawn.
	pub counted: u128,
	/// Whether the walk visited every account. A walk cut short read only part of the balances.
	pub finished: bool,
}

/// Wall-clock type the schedule is expressed in.
pub type MomentOf<T> = <<T as Config>::TimeProvider as Time>::Moment;
pub type MigrationStageOf<T> =
	MigrationStage<<T as frame_system::Config>::AccountId, BlockNumberFor<T>, MomentOf<T>>;

/// The migration stage of the Relay Chain. Advanced by `on_initialize`, except where noted, and
/// only while [`Paused`] is clear.
///
/// Variants are in the order the migration progresses through them.
#[derive(Encode, Decode, DecodeWithMemTracking, Clone, Default, PartialEq, Eq, Debug, TypeInfo)]
pub enum MigrationStage<AccountId, BlockNumber, Moment> {
	/// The migration has not yet started but will start in the future.
	#[default]
	Pending,
	/// The migration has been scheduled to start at the given moment.
	Scheduled {
		/// The wall-clock time at which the migration will start.
		///
		/// The moment at which we notify the Coretime chain about the start of the migration and
		/// move to `WaitingForCt` stage. After we receive the confirmation, the Relay Chain will
		/// enter the `WarmUp` stage and wait for the warm-up period to end (`WarmUpPeriod`)
		/// before starting to send the migration data to the Coretime chain.
		start: Moment,
	},
	/// The migration is waiting for confirmation from the Coretime chain to go ahead.
	///
	/// This stage involves waiting for the notification from the Coretime chain that it is ready
	/// to receive the migration data.
	WaitingForCt,
	WarmUp {
		/// The block number at which the warm-up period will end. It is absolute and a pause
		/// does not move it.
		///
		/// After the warm-up period ends, the Relay Chain will start to send the migration data
		/// to the Coretime chain. Calls are filtered from `WaitingForCt` on; inbound messages and
		/// teleports keep executing until then, so what other chains queued drains.
		end_at: BlockNumber,
	},
	/// Initializing the account migration process.
	AccountsInit,
	/// Migrating account balances, their reserves, and the holds those reserves become.
	AccountsOngoing {
		/// Last migrated account.
		last_key: Option<AccountId>,
	},
	/// Note that the `*Done` stages do not have any logic attached to themselves. They exist to
	/// make it easier to swap out what stage should run next for testing, and as a clean
	/// `force_set_stage` target for rewinding a single stage.
	///
	/// This one pauses the migration when an account was not withdrawn.
	AccountsDone,
	/// Proxy entries: the definitions with a meaning on the Coretime chain are recreated there,
	/// and every entry is removed, announcements included.
	ProxyInit,
	ProxyOngoing,
	ProxyDone,
	/// `paras_registrar` records and their deposits.
	RegistrarInit,
	RegistrarOngoing {
		last_key: Option<ParaId>,
	},
	RegistrarDone,
	/// HRMP channels, pending open requests, and their deposits.
	HrmpInit,
	HrmpOngoing {
		last_key: Option<HrmpChannelId>,
	},
	HrmpDone,
	/// Take the XCM asset traps out of `pallet-xcm` and send them to Asset Hub, with nobody
	/// handing anything over. The legacy traps, the ones of [`Config::LegacyAssetTraps`], are
	/// paid to their claimers there. The held traps, read from [`HeldAssetTraps`], become held
	/// traps of Asset Hub's `pallet-xcm`, for the same claimers to claim there.
	///
	/// Inbound messages are refused since [`Self::AccountsInit`] unless they come from the
	/// Coretime chain or Asset Hub, and accounts here lost `claim_assets` at `WaitingForCt`. So
	/// only those two chains could still make or claim a trap before this stage.
	PayAssetTraps {
		/// Where the next block continues in [`Config::LegacyAssetTraps`]. The held traps
		/// follow the last of them.
		next: u32,
	},
	/// Sweep the pallet accounts in [`Config::SweptAccounts`]. Burn each one's free balance and
	/// teleport the total to [`Config::SweepBeneficiary`] on Asset Hub in one message. A failed
	/// burn or send rolls back the sweep and emits [`Event::SweepFailed`] before the migration
	/// advances to [`Self::SweepDust`].
	Sweep,
	/// Empty the accounts left below the existential deposit and remove those nothing else needs.
	///
	/// Runs before [`Self::TiCorrection`]. Afterwards, balance is left only on the manager and on
	/// accounts at or above the existential deposit.
	SweepDust {
		last_key: Option<AccountId>,
	},
	/// Burn the issuance no account held when the accounts stage read every balance, from
	/// [`RcIssuanceAudit`], up to [`MaxTiCorrection`].
	TiCorrection,
	/// Wait for the cool-off to end before reaping the manager.
	CoolOff {
		/// The block number at which the post migration cool-off period will end. It is absolute
		/// and a pause does not move it.
		end_at: BlockNumber,
	},
	/// Burn the manager's free balance and teleport it to Asset Hub. If the initial attempt and
	/// all [`Config::MaxManagerReapRetries`] retries fail, leave the balance on the Relay Chain.
	/// In either case, clear [`Manager`] and advance to [`Self::SendEndLockdown`].
	ReapManager {
		/// Retry number for this attempt. Zero is the initial attempt.
		retries: u32,
	},
	/// Tell Coretime to end its lockdown. Retry a failed send on the next unpaused block.
	SendEndLockdown,
	/// The migration is done.
	MigrationDone,
}

/// Where a [`MigrationStage`] falls in the migration. The call filter, the teleport filter and
/// the inbound barrier key on the phase, not on single stages.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MigrationPhase {
	/// [`MigrationStage::Pending`] and [`MigrationStage::Scheduled`]: only
	/// [`Config::PreMigrationCalls`] pass, and a scheduled migration can still be cancelled.
	NotStarted,
	/// [`MigrationStage::WaitingForCt`] and [`MigrationStage::WarmUp`]: the Coretime chain has
	/// been told to start and only [`Config::IntraMigrationCalls`] pass. Inbound messages and
	/// teleports still execute, so what other chains sent before the start drains.
	WarmUp,
	/// [`MigrationStage::AccountsInit`] through [`MigrationStage::SendEndLockdown`]: the data is
	/// snapshotted and sent to the Coretime chain. Inbound messages are refused unless they come
	/// from the Coretime chain or Asset Hub, and no teleport is trusted.
	DataMigration,
	/// [`MigrationStage::MigrationDone`]: what closed stays closed, except that
	/// [`Config::PostMigrationCalls`] pass.
	Done,
}

impl<AccountId, BlockNumber, Moment> MigrationStage<AccountId, BlockNumber, Moment> {
	/// The phase this stage belongs to.
	pub fn phase(&self) -> MigrationPhase {
		match self {
			Self::Pending | Self::Scheduled { .. } => MigrationPhase::NotStarted,
			Self::WaitingForCt | Self::WarmUp { .. } => MigrationPhase::WarmUp,
			Self::AccountsInit |
			Self::AccountsOngoing { .. } |
			Self::AccountsDone |
			Self::ProxyInit |
			Self::ProxyOngoing |
			Self::ProxyDone |
			Self::RegistrarInit |
			Self::RegistrarOngoing { .. } |
			Self::RegistrarDone |
			Self::HrmpInit |
			Self::HrmpOngoing { .. } |
			Self::HrmpDone |
			Self::PayAssetTraps { .. } |
			Self::Sweep |
			Self::SweepDust { .. } |
			Self::TiCorrection |
			Self::CoolOff { .. } |
			Self::ReapManager { .. } |
			Self::SendEndLockdown => MigrationPhase::DataMigration,
			Self::MigrationDone => MigrationPhase::Done,
		}
	}

	/// Whether the migration is finished.
	///
	/// This is not the same as `!self.is_ongoing()` since it may not have started.
	pub fn is_finished(&self) -> bool {
		self.phase() == MigrationPhase::Done
	}

	/// Whether the migration is ongoing.
	///
	/// This is not the same as `!self.is_finished()` since it may not have started.
	pub fn is_ongoing(&self) -> bool {
		matches!(self.phase(), MigrationPhase::WarmUp | MigrationPhase::DataMigration)
	}

	/// Whether the machine has left [`Self::Pending`]/[`Self::Scheduled`]. Stays true after
	/// [`Self::MigrationDone`].
	pub fn has_started(&self) -> bool {
		self.phase() != MigrationPhase::NotStarted
	}

	/// Whether data has started moving: true from [`Self::AccountsInit`] on, and stays true
	/// after [`Self::MigrationDone`].
	pub fn data_migration_started(&self) -> bool {
		matches!(self.phase(), MigrationPhase::DataMigration | MigrationPhase::Done)
	}
}

/// `CtMigrator`'s pallet index in the Coretime (receiver) chain.
pub const CT_MIGRATOR_PALLET_INDEX: u8 = 255;

/// Call encoding for the Coretime chain runtime, reduced to the pallet this chain dispatches into.
#[derive(Encode, Decode, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum CtRuntimeCall {
	CtMigrator(CtMigratorCall) = CT_MIGRATOR_PALLET_INDEX,
}

/// Call encoding for the calls needed from the ct-migrator pallet.
///
/// Indices are the `#[pallet::call_index]`es in `pallet-ct-migrator`.
#[derive(Encode, Decode, PartialEq, Eq, Debug)]
pub enum CtMigratorCall {
	#[codec(index = 0)]
	StartMigration,
	#[codec(index = 1)]
	EndLockdown,
	// 2 and 3 are `force_set_stage` and `set_manager`, which the relay chain never sends.
	#[codec(index = 4)]
	ReceiveAccounts { accounts: Vec<PortableAccount<AccountId32, u128>> },
	// 5 is reserved for `reconcile_balances`.
	#[codec(index = 6)]
	ReceiveProxies { proxies: Vec<PortableProxy<AccountId32>> },
}

impl CtMigratorCall {
	/// The encoded size of the largest item a batch carries.
	pub fn max_item_len() -> u32 {
		PortableAccount::<AccountId32, u128>::max_encoded_len()
			.max(PortableProxy::<AccountId32>::max_encoded_len()) as u32
	}
}

#[frame_support::pallet]
pub mod pallet {
	use super::*;

	/// Bound to `pallet_balances` rather than the fungible traits because the accounts stage
	/// edits `frame_system::Account` and `pallet_balances::TotalIssuance` directly: a migrating
	/// account is burned whole, including one that other pallets still reference, and no
	/// fungible API allows that.
	#[pallet::config]
	pub trait Config:
		frame_system::Config<
			AccountId = AccountId32,
			AccountData = pallet_balances::AccountData<u128>,
		> + pallet_balances::Config<Balance = u128>
		+ paras_registrar::Config<Currency = pallet_balances::Pallet<Self>>
		+ runtime_parachains::hrmp::Config
		// `AccountsInit` clears the on-demand revenue record.
		+ runtime_parachains::on_demand::Config<Currency = pallet_balances::Pallet<Self>>
		// The runtime says which proxy permissions have a meaning on the Coretime chain.
		+ pallet_proxy::Config<
			Currency = pallet_balances::Pallet<Self>,
			ProxyType: TryInto<PortableProxyType>,
		> + pallet_multisig::Config<Currency = pallet_balances::Pallet<Self>>
		+ pallet_preimage::Config
		// `AccountsInit` stops the treasury spending.
		+ pallet_treasury::Config<Currency = pallet_balances::Pallet<Self>>
	{
		/// The overarching event type.
		#[allow(deprecated)]
		type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;

		/// Send DMP message.
		type SendXcm: SendXcm;

		/// Para id of the Coretime chain.
		type CtParaId: Get<u32>;

		/// Para id of Asset Hub, where free balance is teleported to.
		type AhParaId: Get<u32>;

		/// Asset Hub's existential deposit.
		#[pallet::constant]
		type AhExistentialDeposit: Get<u128>;

		/// Free balance that follows a migrated deposit to the Coretime chain, so the owner can
		/// pay fees there without a teleport first.
		#[pallet::constant]
		type CtFreeBuffer: Get<u128>;

		/// Wall clock that [`MigrationStage::Scheduled`] is compared against, so a schedule set
		/// weeks ahead does not drift with block times.
		type TimeProvider: Time;

		/// The origin of the Coretime chain's messages on this chain.
		type CtOrigin: EnsureOrigin<<Self as frame_system::Config>::RuntimeOrigin>;

		/// The origin that can perform permissioned operations like setting the migration stage.
		type AdminOrigin: EnsureOrigin<<Self as frame_system::Config>::RuntimeOrigin>;

		/// Calls that are allowed before the migration starts.
		type PreMigrationCalls: Contains<<Self as frame_system::Config>::RuntimeCall>;

		/// Calls that are allowed during the migration.
		type IntraMigrationCalls: Contains<<Self as frame_system::Config>::RuntimeCall>;

		/// Calls that are allowed after the migration finished.
		type PostMigrationCalls: Contains<<Self as frame_system::Config>::RuntimeCall>;

		/// The chain's pots. The accounts stage leaves them alone; Sweep empties each one in turn.
		///
		/// Each pot must hold only free balance, with no hold, reserve, lock, freeze or consumer
		/// reference.
		///
		/// [`Config::AssetTrapAccount`] must be one of them.
		type SweptAccounts: Get<Vec<Self::AccountId>>;

		/// Maximum retries after the initial attempt to reap the manager, one per unpaused block.
		#[pallet::constant]
		type MaxManagerReapRetries: Get<u32>;

		/// The account on Asset Hub that receives swept pot balances and the portion of Asset Hub's
		/// Relay Chain sovereign balance destined for Asset Hub.
		type SweepBeneficiary: Get<Self::AccountId>;
		/// Receives the legacy asset traps that cannot be paid to their claimer: traps claimed by
		/// Asset Hub itself, and payouts below its existential deposit. This account must already
		/// exist on Asset Hub to receive the smallest payouts.
		type AssetTrapDustBeneficiary: Get<Self::AccountId>;

		/// The legacy asset traps of `pallet-xcm`, see [`AssetTraps`]. `pallet-xcm` keeps only
		/// the hash of each, so the runtime lists what they hold, and the
		/// [`MigrationStage::PayAssetTraps`] stage pays the ones still held.
		///
		/// The list is complete if it was made after the upgrade to polkadot-sdk stable2612 was
		/// enacted: since then no legacy trap is made. One that is no longer held, because it was
		/// claimed since, is skipped. One that is held but not listed stays in `pallet-xcm`,
		/// unpaid.
		type LegacyAssetTraps: Get<Vec<AssetTrap>>;

		/// The account `pallet-xcm` holds trapped assets in, its `trap_account`. The
		/// [`MigrationStage::PayAssetTraps`] stage moves the held asset traps out of it, to Asset
		/// Hub's.
		///
		/// It must be one of [`Config::SweptAccounts`]: the accounts stage then leaves its balance
		/// for that stage, and Sweep takes what is left, which is the existential deposit the
		/// account was set up with.
		type AssetTrapAccount: Get<Self::AccountId>;
	}

	#[pallet::pallet]
	pub struct Pallet<T>(_);

	/// The Relay Chain migration state.
	#[pallet::storage]
	#[pallet::unbounded]
	pub type RcMigrationStage<T: Config> = StorageValue<_, MigrationStageOf<T>, ValueQuery>;

	/// Balance kept on the Relay Chain versus migrated away. Set up by the accounts stage.
	#[pallet::storage]
	pub type RcMigratedBalance<T: Config> = StorageValue<_, MigratedBalances, ValueQuery>;

	/// Total issuance against the balances the accounts stage read. Started afresh by each walk
	/// from the first account, and taken by the `TiCorrection` stage.
	#[pallet::storage]
	pub type RcIssuanceAudit<T: Config> = StorageValue<_, IssuanceAudit, ValueQuery>;

	/// Per-block limits of the data stages.
	#[pallet::storage]
	pub type Limits<T: Config> = StorageValue<_, BlockLimits, ValueQuery>;

	/// What each account's reserved balance is made of, from the records of the pallets that took
	/// the deposits. Built when the accounts stage starts, consumed as accounts are withdrawn.
	#[pallet::storage]
	pub type ExpectedReserves<T: Config> =
		StorageMap<_, Blake2_128Concat, T::AccountId, accounts::ExpectedReserve, ValueQuery>;

	/// Delegators whose removed proxy set contained an `Any` delegate. Sweep Dust uses this
	/// with the account nonce to identify pure proxies, then clears it in bounded batches.
	#[pallet::storage]
	pub type DrainedAnyDelegators<T: Config> = StorageMap<_, Blake2_128Concat, T::AccountId, ()>;

	/// Accounts the accounts stage could not withdraw in its current run.
	#[pallet::storage]
	pub type AccountsNotWithdrawn<T: Config> = StorageValue<_, u32, ValueQuery>;

	/// The duration of the pre migration warm-up period.
	///
	/// This is the duration of the warm-up period before the data migration starts. During this
	/// period, the migration will be in ongoing state and the concerned extrinsics will be locked.
	#[pallet::storage]
	pub type WarmUpPeriod<T: Config> = StorageValue<_, BlockNumberFor<T>, ValueQuery>;

	/// The duration of the post migration cool-off period.
	///
	/// This is the duration of the cool-off period after the data migration is finished. During
	/// this period, the migration will be still in ongoing state and the concerned extrinsics will
	/// be locked.
	#[pallet::storage]
	pub type CoolOffPeriod<T: Config> = StorageValue<_, BlockNumberFor<T>, ValueQuery>;

	/// The most TI Correction may burn, set by [`Pallet::schedule_migration`] and
	/// [`Pallet::set_max_ti_correction`].
	#[pallet::storage]
	pub type MaxTiCorrection<T: Config> = StorageValue<_, u128, ValueQuery>;

	/// An optional account id of a manager.
	///
	/// This account id has similar privileges to [`Config::AdminOrigin`] except that it
	/// can not set the manager account id via `set_manager` call.
	///
	/// Cleared when the manager reap succeeds or exhausts its retries.
	#[pallet::storage]
	pub type Manager<T: Config> = StorageValue<_, T::AccountId, OptionQuery>;

	/// Whether the migration is paused.
	///
	/// The stage is untouched, so the migration still counts as ongoing. While paused the machine
	/// may be repositioned with `force_set_stage`, and `resume_migration` continues from whatever
	/// stage it then holds. Inbound signals such as `ct_ready` are still recorded; only
	/// `on_initialize` stands still.
	///
	/// Only set while the stage is ongoing. Forcing the stage out of the run clears it.
	///
	/// Different from v1's `MigrationStage::MigrationPaused` variant: an independent flag, so the
	/// stage paused at is kept.
	#[pallet::storage]
	pub type Paused<T: Config> = StorageValue<_, bool, ValueQuery>;

	#[pallet::error]
	pub enum Error<T> {
		/// The migration can only be scheduled while it is pending.
		AlreadyScheduled,
		/// Indicates that the specified start moment is in the past.
		StartInPast,
		/// Readiness was confirmed while the machine was not waiting for it.
		NotWaitingForCt,
		/// Failed to send XCM message.
		XcmSendFailed,
		/// The migration can only be cancelled while it is scheduled.
		NotScheduled,
		/// The account is referenced by some other pallet. It might have freezes or holds.
		AccountReferenced,
		/// The migration can only be paused while it is running.
		NotRunning,
		/// The migration is already paused.
		AlreadyPaused,
		/// The migration is not paused.
		NotPaused,
		/// A limit is zero, or `items_per_xcm` is above [`Pallet::max_items_per_xcm`].
		BadLimits,
		/// The account's balance could not be withdrawn whole.
		FailedToWithdrawAccount,
		/// The accounts stage can only be set to the start of its walk, not to the middle of it.
		AccountsWalkMidway,
	}

	#[pallet::event]
	#[pallet::generate_deposit(pub(super) fn deposit_event)]
	pub enum Event<T: Config> {
		/// A stage transition has occurred.
		StageTransition {
			/// The old stage before the transition.
			old: MigrationStageOf<T>,
			/// The new stage after the transition.
			new: MigrationStageOf<T>,
		},
		/// The manager account id was set.
		ManagerSet {
			/// The old manager account id.
			old: Option<T::AccountId>,
			/// The new manager account id.
			new: Option<T::AccountId>,
		},
		/// The migration was paused.
		MigrationPaused {
			/// The stage at which the migration was paused.
			stage: MigrationStageOf<T>,
		},
		/// The migration was resumed.
		MigrationResumed {
			/// The stage from which the migration continues.
			stage: MigrationStageOf<T>,
		},
		/// A batch of free balances was teleported to Asset Hub.
		AccountsTeleported { count: u32, amount: u128 },
		/// An account another pallet references (a validator's session keys) was drained to a
		/// zero-balance shell.
		AccountShellDrained { who: T::AccountId, amount: u128 },
		/// A batch of withdrawn accounts was sent to the Coretime chain.
		AccountsBatchSent { count: u32 },
		/// A deposit with no purpose after the migration was released; it leaves as free balance.
		DepositRefunded { who: T::AccountId, amount: u128 },
		/// Reserve that no deposit record explains; it is parked on the Coretime chain.
		UnattributedReserve { who: T::AccountId, amount: u128 },
		/// An account could not be withdrawn and was left as it was. The migration pauses at
		/// `AccountsDone`; rewind to `AccountsInit` to retry it.
		AccountNotWithdrawn { who: T::AccountId, error: DispatchError },
		/// A pot was emptied. Its balance is sent to the sweep beneficiary with the other swept
		/// balances.
		PotSwept { who: T::AccountId, amount: u128 },
		/// An account below the existential deposit was emptied. Its balance is sent to `to` on
		/// Asset Hub: its owner's account there, or the sweep beneficiary.
		DustSwept { who: T::AccountId, amount: u128, to: T::AccountId },
		/// Unclaimed on-demand revenue was cleared from the on-demand pallet's record.
		OnDemandRevenueCleared { amount: u128 },
		/// The total issuance no longer equals the balance this pallet recorded as kept: something
		/// else minted or burned balance after `AccountsInit`. Emitted in every block while they
		/// differ, except while paused.
		IssuanceMismatch { kept: u128, total_issuance: u128 },
		/// The pot sweep rolled back. All pot balances remain on the Relay Chain.
		SweepFailed { error: DispatchError },
		/// A batch of proxy sets was sent to the Coretime chain.
		ProxiesBatchSent { count: u32 },
		/// Issuance that no account held was burned.
		IssuanceCorrected { burned: u128 },
		/// The audit found more issuance no account held than [`MaxTiCorrection`] allows, so TI
		/// Correction burned only `max`.
		IssuanceCorrectionCapped { unheld: u128, max: u128 },
		/// The most TI Correction may burn was changed.
		MaxTiCorrectionSet { old: u128, new: u128 },
		/// The audit counted more than the starting issuance, so nothing was burned.
		IssuanceCorrectionSkipped { starting_issuance: u128, counted: u128 },
		/// A legacy asset trap was removed from `pallet-xcm` and paid out to `beneficiary` on
		/// Asset Hub: `amount`, for the `count` times it was made. Traps claimed by Asset Hub
		/// itself and payouts below its existential deposit go to
		/// [`Config::AssetTrapDustBeneficiary`].
		AssetTrapPaid { trap: AssetTrap, count: u32, beneficiary: Location, amount: u128 },
		/// A held asset trap was removed from `pallet-xcm`, burned out of the trap account, and
		/// sent to Asset Hub to be trapped there for `ah_claimer`, the same claimer as Asset Hub
		/// names it.
		HeldAssetTrapMoved { claimer: VersionedLocation, ah_claimer: Location, amount: u128 },
		/// A held asset trap was removed from `pallet-xcm` without moving to Asset Hub: it does
		/// not hold this chain's `native` token, or the trap account does not hold `amount`.
		/// Neither happens unless `pallet-xcm` failed to put the trapped assets in the trap
		/// account. What the account does hold goes to the sweep beneficiary.
		HeldAssetTrapNotMoved { claimer: VersionedLocation, native: bool, amount: u128 },
		/// The manager was reaped and its free balance sent to Asset Hub.
		ManagerReaped { who: T::AccountId, amount: u128 },
		/// The manager reap rolled back. The next unpaused block will make the numbered retry.
		ManagerReapRetryScheduled { retry: u32, error: DispatchError },
		/// The final reap attempt rolled back. The relay cleared the manager role and left the
		/// account's balance on the Relay Chain.
		ManagerReapRetriesExhausted { retries: u32, error: DispatchError },
	}

	#[pallet::hooks]
	impl<T: Config> Hooks<BlockNumberFor<T>> for Pallet<T> {
		fn on_initialize(now: BlockNumberFor<T>) -> Weight {
			Self::progress_migration(now)
		}

		fn integrity_test() {
			assert!(
				<T as pallet_proxy::Config>::MaxProxies::get() <=
					<MaxPortableProxies as Get<u32>>::get(),
				"a proxy set has to fit the wire"
			);
			assert!(
				T::SweptAccounts::get().contains(&T::AssetTrapAccount::get()),
				"the trap account has to be left for the asset trap payout, and then swept"
			);
		}
	}

	#[pallet::call]
	impl<T: Config> Pallet<T> {
		/// Schedule the migration to start at a given moment.
		///
		/// ### Parameters:
		/// - `start`: The wall-clock time at which the migration will start.
		/// - `warm_up`: Duration in blocks used to prepare for the migration. Calls are filtered
		///   during this period, while inbound messages still execute so the UMP queues drain.
		///   Counted from the transition to the warm-up stage. Must be longer than one Coretime
		///   timeslice: on-demand orders close at the start, and the Coretime chain claims the
		///   revenue earned before it at its next timeslice boundary.
		/// - `cool_off`: Duration in blocks of the post migration cool-off period. Counted from the
		///   transition to the cool-off stage.
		/// - `max_ti_correction`: The most TI Correction may burn. Measure the issuance no account
		///   holds off-chain, and pass exactly that. [`Pallet::set_max_ti_correction`] changes it
		///   later.
		///
		/// Read [`MigrationStage::Scheduled`] documentation for more details.
		#[pallet::call_index(0)]
		#[pallet::weight(T::DbWeight::get().reads_writes(2, 4))]
		pub fn schedule_migration(
			origin: OriginFor<T>,
			start: MomentOf<T>,
			warm_up: BlockNumberFor<T>,
			cool_off: BlockNumberFor<T>,
			max_ti_correction: u128,
		) -> DispatchResultWithPostInfo {
			Self::free_for_manager(origin, |origin| {
				Self::ensure_admin_or_manager(origin)?;
				ensure!(
					RcMigrationStage::<T>::get() == MigrationStage::Pending,
					Error::<T>::AlreadyScheduled
				);
				ensure!(start > T::TimeProvider::now(), Error::<T>::StartInPast);

				WarmUpPeriod::<T>::put(warm_up);
				CoolOffPeriod::<T>::put(cool_off);
				MaxTiCorrection::<T>::put(max_ti_correction);
				Self::transition(MigrationStage::Scheduled { start });
				Ok(())
			})
		}

		/// Set the migration stage.
		///
		/// This call is intended for emergency use only and is guarded by the
		/// [`Config::AdminOrigin`] or the [`Manager`]. Unlike v1 it is only accepted while
		/// [`Paused`]: pause, force, then resume.
		///
		/// A target outside the run (`Pending`, `Scheduled`, `MigrationDone`) ends the pause with
		/// it, so no `resume_migration` follows. `Scheduled` with a `start` already in the past
		/// starts on the next block.
		///
		/// The accounts stage can only be entered at the start of its walk: `AccountsInit` or
		/// `AccountsOngoing { last_key: None }`.
		#[pallet::call_index(1)]
		#[pallet::weight(T::DbWeight::get().reads_writes(2, 2))]
		pub fn force_set_stage(
			origin: OriginFor<T>,
			stage: MigrationStageOf<T>,
		) -> DispatchResultWithPostInfo {
			Self::free_for_manager(origin, |origin| {
				Self::ensure_admin_or_manager(origin)?;
				ensure!(Paused::<T>::get(), Error::<T>::NotPaused);
				// Only a walk from the first account resets the issuance audit. Entered midway, the
				// walk would read some accounts a second time, or never, and TI Correction would
				// burn the wrong amount.
				ensure!(
					!matches!(stage, MigrationStage::AccountsOngoing { last_key: Some(_) }),
					Error::<T>::AccountsWalkMidway
				);

				if !stage.is_ongoing() {
					Paused::<T>::kill();
				}
				Self::transition(stage);
				Ok(())
			})
		}

		/// Start the data migration.
		///
		/// This is typically called by the Coretime chain to indicate its readiness to receive the
		/// migration data, in response to [`CtMigratorCall::StartMigration`]. The admin origin and
		/// the [`Manager`] may call it too, to stand in for a reply that never arrived. A repeat
		/// during the warm-up is accepted and changes nothing.
		#[pallet::call_index(2)]
		#[pallet::weight(T::DbWeight::get().reads_writes(3, 1))]
		pub fn ct_ready(origin: OriginFor<T>) -> DispatchResultWithPostInfo {
			Self::free_for_manager(origin, |origin| {
				if T::CtOrigin::ensure_origin(origin.clone()).is_err() {
					Self::ensure_admin_or_manager(origin)?;
				}

				match RcMigrationStage::<T>::get() {
					MigrationStage::WaitingForCt => {
						let end_at = frame_system::Pallet::<T>::block_number()
							.saturating_add(WarmUpPeriod::<T>::get());
						Self::transition(MigrationStage::WarmUp { end_at });
					},
					// A repeated confirmation during the warm-up is accepted and changes nothing;
					// one at any other stage is an error.
					MigrationStage::WarmUp { .. } => (),
					_ => return Err(Error::<T>::NotWaitingForCt.into()),
				}
				Ok(())
			})
		}

		/// Cancel the migration.
		///
		/// Migration can only be cancelled if it is in the [`MigrationStage::Scheduled`] state, so
		/// the Coretime chain has not been told anything yet.
		#[pallet::call_index(3)]
		#[pallet::weight(T::DbWeight::get().reads_writes(2, 1))]
		pub fn cancel_migration(origin: OriginFor<T>) -> DispatchResultWithPostInfo {
			Self::free_for_manager(origin, |origin| {
				Self::ensure_admin_or_manager(origin)?;
				ensure!(
					matches!(RcMigrationStage::<T>::get(), MigrationStage::Scheduled { .. }),
					Error::<T>::NotScheduled
				);

				Self::transition(MigrationStage::Pending);
				Ok(())
			})
		}

		/// Set the manager account id.
		///
		/// The manager has the similar to [`Config::AdminOrigin`] privileges except that it
		/// can not set the manager account id via `set_manager` call.
		///
		/// The account must have no consumers references, so that the migration can reap it at
		/// the end.
		#[pallet::call_index(4)]
		#[pallet::weight(T::DbWeight::get().reads_writes(1, 1))]
		pub fn set_manager(
			origin: OriginFor<T>,
			new: Option<T::AccountId>,
		) -> DispatchResultWithPostInfo {
			Self::free_for_manager(origin, |origin| {
				Self::ensure_root_or_admin(origin)?;
				if let Some(ref who) = new {
					ensure!(
						frame_system::Pallet::<T>::consumers(who) == 0,
						Error::<T>::AccountReferenced
					);
				}
				let old = Manager::<T>::get();
				Manager::<T>::set(new.clone());
				Self::deposit_event(Event::ManagerSet { old, new });
				Ok(())
			})
		}

		/// Pause the migration.
		///
		/// The stage machine stands still until [`Pallet::resume_migration`], and may be
		/// repositioned with `force_set_stage` in between. Only an ongoing migration can be
		/// paused; a scheduled one is cancelled instead.
		#[pallet::call_index(5)]
		#[pallet::weight(T::DbWeight::get().reads_writes(2, 1))]
		pub fn pause_migration(origin: OriginFor<T>) -> DispatchResultWithPostInfo {
			Self::free_for_manager(origin, |origin| {
				Self::ensure_admin_or_manager(origin)?;
				let stage = RcMigrationStage::<T>::get();
				ensure!(stage.is_ongoing(), Error::<T>::NotRunning);
				ensure!(!Paused::<T>::get(), Error::<T>::AlreadyPaused);

				Paused::<T>::put(true);
				Self::deposit_event(Event::MigrationPaused { stage });
				Ok(())
			})
		}

		/// Resume a paused migration from its current stage.
		#[pallet::call_index(6)]
		#[pallet::weight(T::DbWeight::get().reads_writes(2, 1))]
		pub fn resume_migration(origin: OriginFor<T>) -> DispatchResultWithPostInfo {
			Self::free_for_manager(origin, |origin| {
				Self::ensure_admin_or_manager(origin)?;
				ensure!(Paused::<T>::get(), Error::<T>::NotPaused);

				Paused::<T>::kill();
				Self::deposit_event(Event::MigrationResumed {
					stage: RcMigrationStage::<T>::get(),
				});
				Ok(())
			})
		}

		/// Set the per-block limits of the data stages.
		#[pallet::call_index(7)]
		// the active configuration, for the message size, and the limits
		#[pallet::weight(T::DbWeight::get().reads_writes(2, 1))]
		pub fn set_limits(origin: OriginFor<T>, limits: BlockLimits) -> DispatchResultWithPostInfo {
			Self::free_for_manager(origin, |origin| {
				Self::ensure_admin_or_manager(origin)?;
				ensure!(limits.validate(Self::max_items_per_xcm()), Error::<T>::BadLimits);
				Limits::<T>::put(limits);
				Ok(())
			})
		}

		/// Set the most TI Correction may burn, first given to [`Pallet::schedule_migration`].
		#[pallet::call_index(8)]
		#[pallet::weight(T::DbWeight::get().reads_writes(2, 1))]
		pub fn set_max_ti_correction(
			origin: OriginFor<T>,
			max: u128,
		) -> DispatchResultWithPostInfo {
			Self::free_for_manager(origin, |origin| {
				Self::ensure_admin_or_manager(origin)?;
				let old = MaxTiCorrection::<T>::get();
				MaxTiCorrection::<T>::put(max);
				Self::deposit_event(Event::MaxTiCorrectionSet { old, new: max });
				Ok(())
			})
		}
	}

	impl<T: Config> Pallet<T> {
		/// Ensure that the origin is root or [`Config::AdminOrigin`].
		fn ensure_root_or_admin(origin: OriginFor<T>) -> DispatchResult {
			if ensure_root(origin.clone()).is_err() {
				T::AdminOrigin::ensure_origin(origin)?;
			}
			Ok(())
		}

		/// Ensure that the origin is one accepted by [`Self::ensure_root_or_admin`] or signed by
		/// the [`Manager`] account id.
		pub(crate) fn ensure_admin_or_manager(origin: OriginFor<T>) -> DispatchResult {
			// TODO(ahm-v2): allow hardcoded local multisig to act as manager as well.
			if Self::is_manager(&origin) {
				return Ok(());
			}
			Self::ensure_root_or_admin(origin)
		}

		/// Whether `origin` is signed by the [`Manager`] account id.
		fn is_manager(origin: &OriginFor<T>) -> bool {
			ensure_signed(origin.clone()).is_ok_and(|who| Manager::<T>::get() == Some(who))
		}

		/// Run `call`, free of fees if the [`Manager`] sent it, whether it succeeds or fails. A
		/// tip is still paid.
		///
		/// Once the migration starts, the manager's calls to this pallet are the only signed
		/// transactions [`crate::DenySignedOnceMigrationStarts`] lets in, and a fee would credit
		/// accounts the accounts stage may already have passed.
		///
		/// `call` is a closure so that its failures pass through here too. A `?` or `ensure!` in a
		/// call body returns from the call at once, with the default `Pays::Yes`, and would skip a
		/// conversion made after it. The manager is read before `call` runs, which may change it.
		fn free_for_manager(
			origin: OriginFor<T>,
			call: impl FnOnce(OriginFor<T>) -> DispatchResult,
		) -> DispatchResultWithPostInfo {
			let pays = if Self::is_manager(&origin) { Pays::No } else { Pays::Yes };
			call(origin)
				.map(|()| pays.into())
				.map_err(|error| DispatchErrorWithPostInfo { post_info: pays.into(), error })
		}

		/// Execute one block of the stage machine.
		// TODO(ahm-v2): proper benchmark
		fn progress_migration(now: BlockNumberFor<T>) -> Weight {
			if Paused::<T>::get() {
				return T::DbWeight::get().reads(1);
			}
			let stage = RcMigrationStage::<T>::get();
			// `AccountsInit` sets `kept`, so the check starts after it. A rewind to the warm-up
			// lets XCM change the issuance until `AccountsInit` runs again. The check waits out a
			// pause, so a long one does not repeat its event every block; the first block after
			// the pause reports any change made during it.
			if stage.phase() == MigrationPhase::DataMigration &&
				!matches!(stage, MigrationStage::AccountsInit)
			{
				Self::check_kept_equals_issuance();
			}
			match stage {
				// The scheduled start is compared against the clock, which at `on_initialize` still
				// holds the previous block's timestamp -- so the migration begins on the first
				// block after the one whose timestamp passed `start`.
				// TODO(ahm-v2): give the Coretime chain's queue priority.
				MigrationStage::Scheduled { start } if T::TimeProvider::now() >= start => {
					if Self::send_to_ct(CtMigratorCall::StartMigration).is_ok() {
						Self::transition(MigrationStage::WaitingForCt);
					}
					T::DbWeight::get().reads_writes(3, 3)
				},
				MigrationStage::WarmUp { end_at } if now >= end_at => {
					Self::transition(MigrationStage::AccountsInit);
					T::DbWeight::get().reads_writes(1, 1)
				},
				// Explicit invariant, from here until `MigrationDone`: only this pallet transfers
				// balance between accounts or changes the total issuance.
				// TODO(ahm-v2): transaction fees break the invariant: they go to the treasury pot
				// and the block author. To fix it, refuse signed transactions during the migration,
				// except the manager's, and make the manager's calls free.
				MigrationStage::AccountsInit => {
					// Clear the on-demand revenue record before `kept` is set. Otherwise a later
					// claim could withdraw from the on-demand pot without this pallet recording it.
					// Nothing can add revenue once the migration has started.
					Self::clear_on_demand_revenue(now);
					// Stop the treasury from spending, for the same reason. The treasury's hook
					// runs before this pallet's, so a spend in this block already happened
					// before `kept` is set.
					Self::stop_treasury_spending();
					// `kept` is the issuance still here, so read it on every run, in case a rewind
					// went through the warm-up. What was booked as migrated stays.
					RcMigratedBalance::<T>::mutate(|migrated| {
						migrated.kept = pallet_balances::TotalIssuance::<T>::get();
					});
					AccountsNotWithdrawn::<T>::kill();
					let records = accounts::AccountsMigrator::<T>::init();
					Self::transition(MigrationStage::AccountsOngoing { last_key: None });
					T::DbWeight::get().reads_writes(4, 5).saturating_add(
						T::DbWeight::get().reads_writes(records.into(), records.into()),
					)
				},
				MigrationStage::AccountsOngoing { last_key } => {
					// Withdrawals and sends commit or roll back together.
					match with_storage_layer(|| Self::migrate_accounts_block(last_key)) {
						Ok(None) => Self::transition(MigrationStage::AccountsDone),
						Ok(last_key) =>
							Self::transition(MigrationStage::AccountsOngoing { last_key }),
						Err(e) => {
							log::error!(target: LOG_TARGET, "Accounts block failed, retrying: {e:?}");
						},
					}
					T::DbWeight::get()
						.reads_writes(4, 4)
						.saturating_mul(Limits::<T>::get().items_per_block().into())
				},
				// The `*Done` stages are one-block checkpoints rather than direct `*Init`
				// transitions: each boundary is a visible `StageTransition` event the migration
				// monitor keys on, and a clean force-set target for rewinding a single stage.
				MigrationStage::AccountsDone => {
					// A retry of an account reads the proxy records, which the next stage
					// removes: stand still until the operator rewinds or resumes.
					let not_withdrawn = AccountsNotWithdrawn::<T>::take();
					if !not_withdrawn.is_zero() {
						log::error!(
							target: LOG_TARGET,
							"Paused at AccountsDone: {not_withdrawn} account(s) not withdrawn"
						);
						Paused::<T>::put(true);
						Self::deposit_event(Event::MigrationPaused {
							stage: MigrationStage::AccountsDone,
						});
						return T::DbWeight::get().reads_writes(3, 2);
					}
					// What is left are records with nothing reserved behind them.
					let _ = ExpectedReserves::<T>::clear(u32::MAX, None);
					Self::transition(MigrationStage::ProxyInit);
					T::DbWeight::get().reads_writes(3, 2)
				},
				MigrationStage::ProxyInit => {
					Self::transition(MigrationStage::ProxyOngoing);
					T::DbWeight::get().reads_writes(1, 1)
				},
				MigrationStage::ProxyOngoing => {
					// Removals and sends commit or roll back together.
					match with_storage_layer(Self::migrate_proxies_block) {
						Ok(true) => Self::transition(MigrationStage::ProxyDone),
						Ok(false) => {},
						Err(e) => {
							log::error!(target: LOG_TARGET, "Proxies block failed, retrying: {e:?}");
						},
					}
					// Drain the entry and record delegators with an `Any` proxy.
					T::DbWeight::get()
						.reads_writes(1, 2)
						.saturating_mul(Limits::<T>::get().items_per_block().into())
						.saturating_add(T::DbWeight::get().reads_writes(1, 1))
				},
				MigrationStage::ProxyDone => {
					Self::transition(MigrationStage::RegistrarInit);
					T::DbWeight::get().reads_writes(1, 1)
				},
				MigrationStage::RegistrarInit => {
					Self::transition(MigrationStage::RegistrarOngoing { last_key: None });
					T::DbWeight::get().reads_writes(1, 1)
				},
				MigrationStage::RegistrarOngoing { .. } => {
					Self::transition(MigrationStage::RegistrarDone);
					T::DbWeight::get().reads_writes(1, 1)
				},
				MigrationStage::RegistrarDone => {
					Self::transition(MigrationStage::HrmpInit);
					T::DbWeight::get().reads_writes(1, 1)
				},
				MigrationStage::HrmpInit => {
					Self::transition(MigrationStage::HrmpOngoing { last_key: None });
					T::DbWeight::get().reads_writes(1, 1)
				},
				MigrationStage::HrmpOngoing { .. } => {
					Self::transition(MigrationStage::HrmpDone);
					T::DbWeight::get().reads_writes(1, 1)
				},
				MigrationStage::HrmpDone => {
					Self::transition(MigrationStage::PayAssetTraps { next: 0 });
					T::DbWeight::get().reads_writes(1, 1)
				},
				MigrationStage::PayAssetTraps { next } => {
					// Payouts, burns and sends commit or roll back together.
					match with_storage_layer(|| Self::pay_asset_traps_block(next)) {
						Ok(Some(next)) => Self::transition(MigrationStage::PayAssetTraps { next }),
						Ok(None) => Self::transition(MigrationStage::Sweep),
						Err(e) => {
							log::error!(target: LOG_TARGET, "Asset trap block failed, retrying: {e:?}");
						},
					}
					// each trap in `pallet-xcm`, and for a held one the trap account
					T::DbWeight::get()
						.reads_writes(2, 2)
						.saturating_mul(Limits::<T>::get().items_per_block().into())
						.saturating_add(T::DbWeight::get().reads_writes(3, 3))
				},
				MigrationStage::Sweep => {
					// Burns and the send commit or roll back together.
					if let Err(error) = with_storage_layer(Self::sweep_pots) {
						log::error!(target: LOG_TARGET, "Sweep failed: {error:?}");
						Self::deposit_event(Event::SweepFailed { error });
					}
					Self::transition(MigrationStage::SweepDust { last_key: None });
					let pots = T::SweptAccounts::get().len() as u64;
					// A failure records both the error and the stage transition.
					T::DbWeight::get()
						.reads_writes(5, 5)
						.saturating_add(T::DbWeight::get().reads_writes(6 * pots, 6 * pots))
				},
				MigrationStage::SweepDust { last_key } => {
					// Burns and sends commit or roll back together.
					match with_storage_layer(|| Self::sweep_dust_block(last_key)) {
						Ok(next_stage) => Self::transition(next_stage),
						Err(e) => {
							log::error!(target: LOG_TARGET, "Sweep Dust block failed, retrying: {e:?}");
						},
					}
					T::DbWeight::get()
						.reads_writes(7, 6)
						.saturating_mul(Limits::<T>::get().items_per_block().into())
				},
				MigrationStage::TiCorrection => {
					Self::correct_issuance();
					Self::transition(MigrationStage::CoolOff {
						end_at: now.saturating_add(CoolOffPeriod::<T>::get()),
					});
					T::DbWeight::get().reads_writes(5, 5)
				},
				MigrationStage::CoolOff { end_at } if now >= end_at => {
					Self::transition(MigrationStage::ReapManager { retries: 0 });
					T::DbWeight::get().reads_writes(1, 1)
				},
				MigrationStage::ReapManager { retries } => {
					match with_storage_layer(Self::reap_manager) {
						Ok(()) => Self::transition(MigrationStage::SendEndLockdown),
						Err(error) => {
							log::error!(target: LOG_TARGET, "Reaping the manager failed: {error:?}");
							if retries < T::MaxManagerReapRetries::get() {
								let retry = retries + 1;
								RcMigrationStage::<T>::put(MigrationStage::ReapManager {
									retries: retry,
								});
								Self::deposit_event(Event::ManagerReapRetryScheduled {
									retry,
									error,
								});
							} else {
								Manager::<T>::kill();
								Self::deposit_event(Event::ManagerReapRetriesExhausted {
									retries,
									error,
								});
								Self::transition(MigrationStage::SendEndLockdown);
							}
						},
					}
					T::DbWeight::get().reads_writes(9, 9)
				},
				MigrationStage::SendEndLockdown => {
					if Self::send_to_ct(CtMigratorCall::EndLockdown).is_ok() {
						Self::transition(MigrationStage::MigrationDone);
					}
					T::DbWeight::get().reads_writes(3, 3)
				},
				// Waiting on the clock, a block height or the Coretime chain.
				MigrationStage::Scheduled { .. } |
				MigrationStage::WaitingForCt |
				MigrationStage::WarmUp { .. } |
				MigrationStage::CoolOff { .. } => T::DbWeight::get().reads(1),
				// Nothing runs before the schedule or after the end.
				MigrationStage::Pending | MigrationStage::MigrationDone =>
					T::DbWeight::get().reads(1),
			}
		}

		/// Execute a stage transition and log it.
		pub(crate) fn transition(new: MigrationStageOf<T>) {
			let old = RcMigrationStage::<T>::mutate(|stage| core::mem::replace(stage, new.clone()));
			log::info!(target: LOG_TARGET, "Stage transition: {old:?} -> {new:?}");
			Self::deposit_event(Event::StageTransition { old, new });
		}

		/// One block of the accounts stage. Returns the cursor to continue from, or `None` once
		/// every account has been visited.
		///
		/// The caller runs it in a storage transaction, so an `Err` rolls the whole block back.
		fn migrate_accounts_block(
			last_key: Option<T::AccountId>,
		) -> Result<Option<T::AccountId>, DispatchError> {
			// a walk from the first account starts the audit afresh, so a rewind counts nothing
			// twice
			if last_key.is_none() {
				RcIssuanceAudit::<T>::put(IssuanceAudit {
					starting_issuance: pallet_balances::TotalIssuance::<T>::get(),
					..Default::default()
				});
			}

			// withdraw
			let manager = Manager::<T>::get();
			let accounts::BlockWithdrawals { to_ct, to_ah, balances, last_key } =
				accounts::AccountsMigrator::<T>::migrate_many(last_key, manager.as_ref());
			RcIssuanceAudit::<T>::mutate(|audit| {
				audit.counted = audit.counted.saturating_add(balances);
				audit.finished = last_key.is_none();
			});

			// book what left
			let ct_reserved: u128 = to_ct.iter().flat_map(|a| &a.holds).map(|h| h.amount).sum();
			let ct_free: u128 = to_ct.iter().map(|a| a.free).sum();
			let ah_free: u128 = to_ah.iter().map(|(_, amount)| amount).sum();
			let burned = ct_reserved.saturating_add(ct_free).saturating_add(ah_free);
			RcMigratedBalance::<T>::mutate(|migrated| {
				defensive_assert!(migrated.kept >= burned, "burned more than is kept");
				migrated.kept = migrated.kept.saturating_sub(burned);
				migrated.ct_reserved = migrated.ct_reserved.saturating_add(ct_reserved);
				migrated.ct_free = migrated.ct_free.saturating_add(ct_free);
				migrated.ah_free = migrated.ah_free.saturating_add(ah_free);
			});

			// send
			Self::send_in_batches(&to_ct, Self::send_accounts)?;
			Self::send_in_batches(&to_ah, Self::send_teleport)?;
			Ok(last_key)
		}

		/// One block of the asset trap stage: the legacy traps of [`Config::LegacyAssetTraps`] from
		/// index `next` on, then the held traps, as many in all as the block's [`Limits`] allow.
		/// Returns the index to continue from, or `None` once `pallet-xcm` holds no listed legacy
		/// trap and no held trap.
		///
		/// The caller runs it in a storage transaction, so an `Err` rolls the whole block back.
		fn pay_asset_traps_block(next: u32) -> Result<Option<u32>, DispatchError> {
			let limits = Limits::<T>::get();
			let budget = limits.items_per_block() as usize;
			let ah_para_id = T::AhParaId::get();
			let ah_ed = T::AhExistentialDeposit::get();
			let dust_beneficiary = Location::new(
				0,
				[Junction::AccountId32 {
					network: None,
					id: T::AssetTrapDustBeneficiary::get().into(),
				}],
			);

			// The legacy traps: paid to their claimers. Their assets are in no account, so
			// nothing is burned here.
			let legacy = T::LegacyAssetTraps::get();
			let listed = legacy.len();
			let next = (next as usize).min(listed);
			let end = next.saturating_add(budget).min(listed);
			let mut payouts = Vec::new();
			let mut fallback_total = 0u128;
			let mut legacy_paid = 0u128;
			for trap in legacy.into_iter().take(end).skip(next) {
				// the runtime lists only traps with all three, which its tests check
				let (Some(hash), Some(claimer), Some(amount)) =
					(trap.hash(), trap.ah_beneficiary(ah_para_id), trap.native_amount())
				else {
					defensive!("a listed asset trap has a key, a beneficiary and a native amount");
					continue;
				};
				// zero if it was claimed since the list was made
				let count = AssetTraps::take(hash);
				if count == 0 {
					continue;
				}
				let amount = amount.saturating_mul(count.into());
				legacy_paid = legacy_paid.saturating_add(amount);
				// Asset Hub has no account for `Here`. A sub-ED payout cannot open an account.
				let beneficiary = if claimer.is_here() || amount < ah_ed {
					fallback_total = fallback_total.saturating_add(amount);
					dust_beneficiary.clone()
				} else {
					payouts.push((claimer.clone(), amount));
					claimer
				};
				Self::deposit_event(Event::AssetTrapPaid { trap, count, beneficiary, amount });
			}
			let mut messages = payouts.chunks(limits.items_per_xcm as usize).len();
			for chunk in payouts.chunks(limits.items_per_xcm as usize) {
				Self::teleport_to_ah(chunk.to_vec())?;
			}
			// in a message of its own, so it cannot fail any other payout
			if fallback_total > 0 {
				messages = messages.saturating_add(1);
				Self::teleport_to_ah(vec![(dust_beneficiary, fallback_total)])?;
			}

			// The held traps: moved to Asset Hub's `pallet-xcm`, one message each. Their assets
			// are in the trap account, and are burned out of it.
			let trap_account = T::AssetTrapAccount::get();
			let held_budget = budget
				.saturating_sub(end - next)
				.min((limits.xcm_per_block as usize).saturating_sub(messages));
			let mut held_moved = 0u128;
			for (claimer, asset, amount) in HeldAssetTraps::drain().take(held_budget) {
				// The existential deposit stays, so that an asset trapped later still finds the
				// account. Sweep takes it.
				let native = Self::is_native(&asset);
				let ah_claimer = ah_claimer(&claimer, ah_para_id).filter(|_| {
					native &&
						<pallet_balances::Pallet<T> as Mutate<T::AccountId>>::burn_from(
							&trap_account,
							amount,
							Preservation::Preserve,
							Precision::Exact,
							Fortitude::Force,
						)
						.is_ok()
				});
				let Some(ah_claimer) = ah_claimer else {
					log::error!(
						target: LOG_TARGET,
						"Held asset trap of {claimer:?} not moved: {amount} of {asset:?}"
					);
					Self::deposit_event(Event::HeldAssetTrapNotMoved { claimer, native, amount });
					continue;
				};
				held_moved = held_moved.saturating_add(amount);
				Self::trap_on_ah(ah_claimer.clone(), amount)?;
				Self::deposit_event(Event::HeldAssetTrapMoved { claimer, ah_claimer, amount });
			}

			RcMigratedBalance::<T>::mutate(|migrated| {
				defensive_assert!(migrated.kept >= held_moved, "burned more than is kept");
				migrated.kept = migrated.kept.saturating_sub(held_moved);
				migrated.ah_free = migrated.ah_free.saturating_add(held_moved);
				migrated.ah_asset_traps = migrated.ah_asset_traps.saturating_add(legacy_paid);
			});

			let more = end < listed || HeldAssetTraps::iter_keys().next().is_some();
			Ok(more.then_some(end as u32))
		}

		/// Whether `asset` is this chain's native token, the only one an account here holds.
		fn is_native(asset: &VersionedAssetId) -> bool {
			AssetId::try_from(asset.clone()).is_ok_and(|AssetId(id)| id == Location::here())
		}

		/// Hand `items` to `send` in batches of at most [`BlockLimits::items_per_xcm`], one
		/// message each.
		fn send_in_batches<I: Clone>(
			items: &[I],
			send: impl Fn(Vec<I>) -> Result<(), Error<T>>,
		) -> Result<(), Error<T>> {
			let per_xcm = Limits::<T>::get().items_per_xcm as usize;
			for batch in items.chunks(per_xcm) {
				send(batch.to_vec())?;
			}
			Ok(())
		}

		/// Burn the issuance no account held when the accounts stage read every balance, up to
		/// [`MaxTiCorrection`].
		///
		/// The stage machine runs this only after the accounts walk has read every account. Only
		/// [`Pallet::force_set_stage`] can skip part of the walk, and the manager must not.
		fn correct_issuance() {
			let audit = RcIssuanceAudit::<T>::take();
			defensive_assert!(audit.finished, "TI Correction runs after the accounts walk ends");
			let Some(unheld) = audit.starting_issuance.checked_sub(audit.counted) else {
				log::warn!(
					target: LOG_TARGET,
					"Accounts held {} more than the total issuance, no issuance burned",
					audit.counted - audit.starting_issuance
				);
				Self::deposit_event(Event::IssuanceCorrectionSkipped {
					starting_issuance: audit.starting_issuance,
					counted: audit.counted,
				});
				return;
			};
			// a ceiling, so a bug in the audit cannot burn more than was measured off-chain
			let max = MaxTiCorrection::<T>::get();
			if unheld > max {
				log::warn!(
					target: LOG_TARGET,
					"{unheld} of issuance no account held is above the maximum, burning {max}"
				);
				Self::deposit_event(Event::IssuanceCorrectionCapped { unheld, max });
			}
			let burned = unheld.min(max);

			pallet_balances::TotalIssuance::<T>::mutate(|ti| *ti = ti.saturating_sub(burned));
			RcMigratedBalance::<T>::mutate(|migrated| {
				defensive_assert!(migrated.kept >= burned, "burned more than is kept");
				migrated.kept = migrated.kept.saturating_sub(burned);
				migrated.ti_corrected = migrated.ti_corrected.saturating_add(burned);
			});
			Self::deposit_event(Event::IssuanceCorrected { burned });
		}

		/// Clear unclaimed on-demand revenue from the record before `RcMigratedBalance` is set up.
		///
		/// Orders close when the migration starts, and the warm-up gives the Coretime chain a
		/// timeslice to claim the revenue earned before that. Anything still unclaimed stays in the
		/// pot, and Sweep sends it to the sweep beneficiary.
		fn clear_on_demand_revenue(now: BlockNumberFor<T>) {
			let amount = runtime_parachains::on_demand::Pallet::<T>::claim_revenue_until(
				now.saturating_add(1u32.into()),
			);
			if amount != 0 {
				log::warn!(target: LOG_TARGET, "Cleared {amount} of unclaimed on-demand revenue");
				Self::deposit_event(Event::OnDemandRevenueCleared { amount });
			}
		}

		/// Check that `RcMigratedBalance::kept` equals total issuance, as required by the invariant
		/// at the `AccountsInit` arm of `progress_migration`. A mismatch emits
		/// [`Event::IssuanceMismatch`], is logged and triggers a debug assertion. On-chain builds
		/// drop the log and the assertion, so there only the event reports it. The check cannot
		/// identify or fix its cause.
		fn check_kept_equals_issuance() {
			let Ok(migrated) = RcMigratedBalance::<T>::try_get() else { return };
			let issuance = pallet_balances::TotalIssuance::<T>::get();
			if migrated.kept != issuance {
				Self::deposit_event(Event::IssuanceMismatch {
					kept: migrated.kept,
					total_issuance: issuance,
				});
				log::error!(
					target: LOG_TARGET,
					"Total issuance changed without this pallet recording it: kept {}, total \
					 issuance {issuance}",
					migrated.kept
				);
				frame_support::defensive!(
					"total issuance changed without this pallet recording it"
				);
			}
		}

		/// Stop the treasury's spend periods, which burn or pay out of its pot without this pallet
		/// recording it. Removing `LastSpendPeriod` would not work: the hook sets it again.
		///
		/// Not restored after the migration: since AHM v1 the treasury has nothing to pay out here,
		/// and a spend period would only burn whatever reaches the pot.
		fn stop_treasury_spending() {
			pallet_treasury::LastSpendPeriod::<T>::put(
				<pallet_treasury::BlockNumberFor<T> as Bounded>::max_value(),
			);
		}

		/// Burn the pots, record the total as moved to Asset Hub, and send it to the sweep
		/// beneficiary there.
		///
		/// The caller runs it in a storage transaction, so an `Err` rolls the burns back too.
		fn sweep_pots() -> Result<(), DispatchError> {
			let total = sweep::SweepMigrator::<T>::burn_pots()?;
			if total == 0 {
				return Ok(());
			}
			RcMigratedBalance::<T>::mutate(|migrated| {
				defensive_assert!(migrated.kept >= total, "burned more than is kept");
				migrated.kept = migrated.kept.saturating_sub(total);
				migrated.ah_free = migrated.ah_free.saturating_add(total);
			});
			Self::send_teleport(vec![(T::SweepBeneficiary::get(), total)])?;
			Ok(())
		}

		/// Sweep one block of dust, record it as moved to Asset Hub, and send it there. Return
		/// where the next block continues from.
		///
		/// The caller runs it in a storage transaction, so an `Err` rolls the burns back too.
		fn sweep_dust_block(
			last_key: Option<T::AccountId>,
		) -> Result<MigrationStageOf<T>, DispatchError> {
			let manager = Manager::<T>::get();
			let sweep::BlockDust { to_ah, last_key, finished } =
				sweep::SweepMigrator::<T>::sweep_dust(last_key, manager.as_ref());

			let total: u128 = to_ah.iter().map(|(_, amount)| amount).sum();
			RcMigratedBalance::<T>::mutate(|migrated| {
				defensive_assert!(migrated.kept >= total, "burned more than is kept");
				migrated.kept = migrated.kept.saturating_sub(total);
				migrated.ah_free = migrated.ah_free.saturating_add(total);
			});

			Self::send_in_batches(&to_ah, Self::send_teleport)?;
			Ok(if finished {
				MigrationStage::TiCorrection
			} else {
				MigrationStage::SweepDust { last_key }
			})
		}

		/// Burn the manager's free balance, record it as moved to Asset Hub, send it to the
		/// manager's account there, and clear [`Manager`]. Does nothing without a manager.
		///
		/// The manager is expected to hold only free balance. If anything else references the
		/// account, the burn fails.
		///
		/// The caller runs it in a storage transaction, so an `Err` rolls the burn back too.
		fn reap_manager() -> Result<(), DispatchError> {
			let Some(manager) = Manager::<T>::take() else { return Ok(()) };
			let amount = <pallet_balances::Pallet<T> as Inspect<T::AccountId>>::balance(&manager);
			if amount != 0 {
				<pallet_balances::Pallet<T> as Mutate<T::AccountId>>::burn_from(
					&manager,
					amount,
					Preservation::Expendable,
					Precision::Exact,
					Fortitude::Force,
				)?;
				RcMigratedBalance::<T>::mutate(|migrated| {
					defensive_assert!(migrated.kept >= amount, "burned more than is kept");
					migrated.kept = migrated.kept.saturating_sub(amount);
					migrated.ah_free = migrated.ah_free.saturating_add(amount);
				});
				let to = accounts::AccountsMigrator::<T>::ah_destination(&manager);
				Self::send_teleport(vec![(to, amount)])?;
			}
			Self::deposit_event(Event::ManagerReaped { who: manager, amount });
			Ok(())
		}

		/// Send withdrawn accounts to the Coretime chain, which mints them with their holds.
		pub(crate) fn send_accounts(
			accounts: Vec<PortableAccount<AccountId32, u128>>,
		) -> Result<(), Error<T>> {
			let count = accounts.len() as u32;
			Self::send_to_ct(CtMigratorCall::ReceiveAccounts { accounts })?;
			Self::deposit_event(Event::AccountsBatchSent { count });
			Ok(())
		}

		/// One block of the proxy stage. Returns whether both maps are empty.
		///
		/// The caller runs it in a storage transaction, so an `Err` rolls the whole block back,
		/// removals included.
		fn migrate_proxies_block() -> Result<bool, DispatchError> {
			let limit = Limits::<T>::get().items_per_block();
			let proxy::BlockProxies { proxies, proxies_removed, announcements_removed } =
				proxy::ProxyMigrator::<T>::migrate_many(limit);
			Self::send_in_batches(&proxies, Self::send_proxies)?;
			// A block with budget to spare has emptied both maps.
			Ok(proxies_removed.saturating_add(announcements_removed) < limit)
		}

		/// Send proxy sets to the Coretime chain, which writes them into its proxy pallet.
		pub(crate) fn send_proxies(
			proxies: Vec<PortableProxy<AccountId32>>,
		) -> Result<(), Error<T>> {
			let count = proxies.len() as u32;
			Self::send_to_ct(CtMigratorCall::ReceiveProxies { proxies })?;
			Self::deposit_event(Event::ProxiesBatchSent { count });
			Ok(())
		}

		/// Teleport balances to Asset Hub, with one deposit per beneficiary.
		pub(crate) fn send_teleport(
			beneficiaries: Vec<(T::AccountId, u128)>,
		) -> Result<(), Error<T>> {
			let count = beneficiaries.len() as u32;
			let deposits = beneficiaries
				.into_iter()
				.map(|(who, amount)| {
					let who =
						Location::new(0, [Junction::AccountId32 { network: None, id: who.into() }]);
					(who, amount)
				})
				.collect();
			let amount = Self::teleport_to_ah(deposits)?;
			Self::deposit_event(Event::AccountsTeleported { count, amount });
			Ok(())
		}

		/// Teleport the sum of `deposits` to Asset Hub in one message, and deposit each amount
		/// with its beneficiary, as Asset Hub names it. Returns the sum.
		///
		/// A deposit that fails on Asset Hub fails the rest of the message. So each beneficiary
		/// must be one Asset Hub has an account for, and each amount at least Asset Hub's
		/// existential deposit unless that account already exists.
		fn teleport_to_ah(deposits: Vec<(Location, u128)>) -> Result<u128, Error<T>> {
			// the native token, as Asset Hub names it
			let native = |amount: u128| Asset {
				id: AssetId(Location::parent()),
				fun: Fungibility::Fungible(amount),
			};

			// teleport the total in, then split it
			let total =
				deposits.iter().fold(0u128, |total, (_, amount)| total.saturating_add(*amount));
			let mut message = vec![
				UnpaidExecution { weight_limit: WeightLimit::Unlimited, check_origin: None },
				ReceiveTeleportedAsset(native(total).into()),
			];
			message.extend(deposits.into_iter().map(|(beneficiary, amount)| DepositAsset {
				assets: AssetFilter::Definite(native(amount).into()),
				beneficiary,
			}));

			let dest = Location::new(0, [Parachain(T::AhParaId::get())]);
			send_xcm::<T::SendXcm>(dest, Xcm(message)).map_err(|e| {
				log::error!(target: LOG_TARGET, "Teleport to AH failed: {e:?}");
				Error::<T>::XcmSendFailed
			})?;
			Ok(total)
		}

		/// Teleport `amount` to Asset Hub and leave it in the holding register, so that Asset
		/// Hub's `pallet-xcm` traps it for `claimer`, a location as Asset Hub names it: it puts
		/// the amount in its trap account, and on record for the claimer to claim.
		///
		/// Unlike a deposit, this needs no account for the claimer on Asset Hub, and no minimum
		/// amount. A message has one claimer, so each trap takes a message.
		fn trap_on_ah(claimer: Location, amount: u128) -> Result<(), Error<T>> {
			// the native token, as Asset Hub names it
			let assets: Assets = (Location::parent(), amount).into();
			let message = Xcm(vec![
				UnpaidExecution { weight_limit: WeightLimit::Unlimited, check_origin: None },
				SetHints {
					hints: BoundedVec::truncate_from(vec![AssetClaimer { location: claimer }]),
				},
				ReceiveTeleportedAsset(assets),
			]);
			let dest = Location::new(0, [Parachain(T::AhParaId::get())]);
			send_xcm::<T::SendXcm>(dest, message).map_err(|e| {
				log::error!(target: LOG_TARGET, "Moving an asset trap to AH failed: {e:?}");
				Error::<T>::XcmSendFailed
			})?;
			Ok(())
		}

		/// The most items one message may carry: as many of the largest item any stage sends to
		/// the Coretime chain as fit the soft limit on a message and the Relay Chain's downward
		/// message size, and never more than a teleport can hold.
		pub fn max_items_per_xcm() -> u32 {
			let room = configuration::ActiveConfig::<T>::get()
				.max_downward_message_size
				.min(BlockLimits::MAX_XCM_SIZE)
				.saturating_sub(Self::xcm_envelope());
			room.checked_div(CtMigratorCall::max_item_len())
				.unwrap_or_default()
				.min(BlockLimits::MAX_TELEPORTS_PER_XCM)
		}

		/// What a message to the Coretime chain wraps around its items, as the router encodes
		/// it: an empty call, with its two length prefixes at their widest.
		/// [`Self::max_items_per_xcm`] takes it off the room a message has, so that a full batch
		/// still fits.
		pub(crate) fn xcm_envelope() -> u32 {
			let empty = Self::ct_message(CtMigratorCall::ReceiveProxies { proxies: vec![] });
			let prefix_growth =
				Compact::<u32>::max_encoded_len().saturating_sub(1).saturating_mul(2);
			VersionedXcm::from(empty).encoded_size().saturating_add(prefix_growth) as u32
		}

		/// The message that carries `call` to the Coretime chain, as a single XCM `Transact`.
		fn ct_message(call: CtMigratorCall) -> Xcm<()> {
			let call = CtRuntimeCall::CtMigrator(call);
			// `Superuser` converts to Root on the Coretime chain; the receiving calls check for
			// Root.
			Xcm(vec![
				UnpaidExecution { weight_limit: WeightLimit::Unlimited, check_origin: None },
				Transact {
					origin_kind: OriginKind::Superuser,
					fallback_max_weight: None,
					call: call.encode().into(),
				},
				// A call that fails inside `Transact` does not fail the XCM by itself; this makes
				// it fail, so the Coretime chain reports it instead of a success.
				ExpectTransactStatus(MaybeErrorCode::Success),
			])
		}

		/// Send a `pallet-ct-migrator` call to the Coretime chain.
		pub(crate) fn send_to_ct(call: CtMigratorCall) -> Result<(), Error<T>> {
			let dest = Location::new(0, [Parachain(T::CtParaId::get())]);
			send_xcm::<T::SendXcm>(dest, Self::ct_message(call)).map_err(|e| {
				log::error!(target: LOG_TARGET, "Sending to CT failed: {e:?}");
				Error::<T>::XcmSendFailed
			})?;
			Ok(())
		}
	}
}

/// The call filter for the current migration stage. Meant to be part of the runtime's
/// `BaseCallFilter`.
impl<T: Config> Contains<<T as frame_system::Config>::RuntimeCall> for Pallet<T>
where
	<T as frame_system::Config>::RuntimeCall: GetCallMetadata,
{
	fn contains(call: &<T as frame_system::Config>::RuntimeCall) -> bool {
		let stage = RcMigrationStage::<T>::get();
		let allowed = if stage.is_finished() {
			T::PostMigrationCalls::contains(call)
		} else if stage.is_ongoing() {
			T::IntraMigrationCalls::contains(call)
		} else {
			T::PreMigrationCalls::contains(call)
		};
		if !allowed {
			let call = call.get_call_metadata();
			log::debug!(
				target: LOG_TARGET,
				"Call filtered at {stage:?}: {}::{}",
				call.pallet_name,
				call.function_name,
			);
		}
		allowed
	}
}
