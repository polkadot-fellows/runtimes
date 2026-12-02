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

//! Single-block migrations that upgrade the XCM data stored by pallets to the latest XCM version,
//! one per storage item:
//! - [`AssetRateStage`] re-keys `pallet_asset_rate::ConversionRateToNative`.
//! - [`TreasurySpendsStage`] upgrades the asset kind and beneficiary of `pallet_treasury::Spends`.
//! - [`AssetTrapsStage`] moves the asset traps of `pallet_xcm::AssetTraps` created before XCM v4,
//!   listed by the runtime as [`LegacyTrap`]s, to their key in the latest XCM version.
//! - `MultiAssetBountiesStage` upgrades the asset kind and beneficiary of
//!   `pallet_multi_asset_bounties::Bounties` and `ChildBounties`.
//!
//! `MultiAssetBountiesStage` and `VersionedLocatableAccountToLatest`, for the types of Asset Hub,
//! need the `asset-hub` feature.
//!
//! A runtime adds the stages for the pallets it has to its single-block migrations:
//!
//! ```ignore
//! pub type Unreleased = (
//! 	AssetRateStage<Runtime, VersionedLocatableAssetToLatest>,
//! 	TreasurySpendsStage<Runtime, (), VersionedLocatableAssetToLatest, VersionedLocationToLatest>,
//! 	AssetTrapsStage<Runtime, XcmPallet, LegacyAssetTraps>,
//! );
//! ```
//!
//! The data is small and can only grow through governance, so a single block is enough: the asset
//! traps stage only reads the traps it's given.
//!
//! Stages are idempotent and read storage with its types from before the upgrade (see [`legacy`]).
//! Entries that can't be upgraded (e.g. XCM v3 abstract asset ids) are logged and removed, except
//! asset traps, which are left as they are.
//!
//! Adapted from `polkadot_runtime_common::xcm_migration` (polkadot-sdk PR #13818), without its
//! multi-block machinery. This crate can be removed once the migration has run on every chain.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

#[cfg(feature = "try-runtime")]
use alloc::vec::Vec;
use codec::{Decode, FullCodec, FullEncode};
use core::fmt::Debug;
use frame_support::{
	storage::{generator, migration::storage_key_iter, PrefixIterator},
	ReversibleStorageHasher,
};
use polkadot_runtime_common::impls::VersionedLocatableAsset;
use xcm::{IdentifyVersion, IntoVersion, VersionedAssetId, VersionedLocation};

#[cfg(any(feature = "asset-hub", test))]
mod bounties;
pub mod legacy;
mod stages;
#[cfg(test)]
mod tests;

#[cfg(any(feature = "asset-hub", test))]
pub use bounties::MultiAssetBountiesStage;
pub use legacy::LegacyTrap;
pub use stages::{AssetRateStage, AssetTrapsStage, TreasurySpendsStage};

/// The log target of this migration.
const LOG_TARGET: &str = "runtime::xcm-storage-migration";

/// The result of [`UpgradeToLatest::upgrade`].
#[derive(Debug, PartialEq)]
pub enum Upgraded<T> {
	/// The value was already in the latest XCM version.
	Unchanged(T),
	/// The value was upgraded.
	Changed(T),
}

impl<T> Upgraded<T> {
	/// Whether the value was upgraded.
	pub fn is_changed(&self) -> bool {
		matches!(self, Upgraded::Changed(_))
	}

	/// The value in the latest XCM version.
	pub fn into_inner(self) -> T {
		match self {
			Upgraded::Unchanged(value) | Upgraded::Changed(value) => value,
		}
	}
}

/// Upgrades a stored value to the latest XCM version.
pub trait UpgradeToLatest<T> {
	/// The type values were stored as before the upgrade.
	///
	/// It must decode every encoding of `T`, as storage can hold values in either type.
	type Stored: FullCodec + Clone + Debug + From<T>;

	/// Returns `value` in the latest XCM version, or `value` itself if it can't be represented
	/// in it.
	fn upgrade(value: Self::Stored) -> Result<Upgraded<T>, Self::Stored>;
}

/// Leaves values as they are, for stored values that hold no outdated XCM data.
impl<T: FullCodec + Clone + Debug> UpgradeToLatest<T> for sp_runtime::traits::Identity {
	type Stored = T;

	fn upgrade(value: T) -> Result<Upgraded<T>, T> {
		Ok(Upgraded::Unchanged(value))
	}
}

/// Upgrades a [`VersionedLocatableAsset`] to the latest XCM version, including the values of its
/// XCM v3 variant.
pub struct VersionedLocatableAssetToLatest;
impl UpgradeToLatest<VersionedLocatableAsset> for VersionedLocatableAssetToLatest {
	type Stored = legacy::VersionedLocatableAsset;

	fn upgrade(
		asset: legacy::VersionedLocatableAsset,
	) -> Result<Upgraded<VersionedLocatableAsset>, legacy::VersionedLocatableAsset> {
		use legacy::VersionedLocatableAsset::*;

		let (location, asset_id) = match &asset {
			V3 { location, asset_id } =>
				(VersionedLocation::V3(*location), VersionedAssetId::V3(*asset_id)),
			V4 { location, asset_id } =>
				(VersionedLocation::V4(location.clone()), VersionedAssetId::V4(asset_id.clone())),
			V5 { location, asset_id } =>
				return Ok(Upgraded::Unchanged((location.clone(), asset_id.clone()).into())),
		};
		match (xcm::v5::Location::try_from(location), xcm::v5::AssetId::try_from(asset_id)) {
			(Ok(location), Ok(asset_id)) => Ok(Upgraded::Changed((location, asset_id).into())),
			_ => Err(asset),
		}
	}
}

/// Upgrades a [`VersionedLocation`] to the latest XCM version.
pub struct VersionedLocationToLatest;
impl UpgradeToLatest<VersionedLocation> for VersionedLocationToLatest {
	type Stored = VersionedLocation;

	fn upgrade(
		location: VersionedLocation,
	) -> Result<Upgraded<VersionedLocation>, VersionedLocation> {
		if location.identify_version() == xcm::latest::VERSION {
			return Ok(Upgraded::Unchanged(location));
		}
		location.clone().into_latest().map(Upgraded::Changed).map_err(|()| location)
	}
}

/// Upgrades a [`parachains_common::pay::VersionedLocatableAccount`] to the latest XCM version.
#[cfg(any(feature = "asset-hub", test))]
pub struct VersionedLocatableAccountToLatest;
#[cfg(any(feature = "asset-hub", test))]
impl UpgradeToLatest<parachains_common::pay::VersionedLocatableAccount>
	for VersionedLocatableAccountToLatest
{
	type Stored = parachains_common::pay::VersionedLocatableAccount;

	fn upgrade(
		account: Self::Stored,
	) -> Result<Upgraded<parachains_common::pay::VersionedLocatableAccount>, Self::Stored> {
		use parachains_common::pay::VersionedLocatableAccount::*;

		let (location, account_id) = match &account {
			V4 { location, account_id } => (location, account_id),
			V5 { .. } => return Ok(Upgraded::Unchanged(account)),
		};
		match (
			xcm::v5::Location::try_from(location.clone()),
			xcm::v5::Location::try_from(account_id.clone()),
		) {
			(Ok(location), Ok(account_id)) => Ok(Upgraded::Changed(V5 { location, account_id })),
			_ => Err(account),
		}
	}
}

/// Whether `value` is in the latest XCM version, i.e. `Upgrade` leaves it as it is.
#[cfg(feature = "try-runtime")]
pub(crate) fn is_latest<Upgrade: UpgradeToLatest<T>, T: Clone>(value: &T) -> bool {
	matches!(Upgrade::upgrade(value.clone().into()), Ok(Upgraded::Unchanged(_)))
}

/// Iterates over the entries of the storage map `Map`.
///
/// Keys are decoded as `K` and values as `V`: the types the map held before the upgrade. Entries
/// that can't be decoded are skipped. Entries inserted or removed while iterating are seen.
pub(crate) fn old_entries<Map, MapKey, MapValue, K, V>() -> PrefixIterator<(K, V)>
where
	Map: generator::StorageMap<MapKey, MapValue>,
	Map::Hasher: ReversibleStorageHasher,
	MapKey: FullEncode,
	MapValue: FullCodec,
	K: Decode,
	V: Decode,
{
	storage_key_iter::<K, V, Map::Hasher>(Map::pallet_prefix(), Map::storage_prefix())
}

/// Returns the raw key of `key` in the storage map `Map`, for a key of the type the map held
/// before the upgrade.
#[cfg(test)]
pub(crate) fn old_key<Map, MapKey, MapValue>(key: &impl codec::Encode) -> Vec<u8>
where
	Map: generator::StorageMap<MapKey, MapValue>,
	MapKey: FullEncode,
	MapValue: FullCodec,
{
	use frame_support::StorageHasher;

	let mut raw_key = Map::prefix_hash().to_vec();
	raw_key.extend(Map::Hasher::hash(&key.encode()).as_ref());
	raw_key
}

/// Returns the state for `post_upgrade`: the number of entries of `Map` that
/// `upgradable` accepts, decoded with the types the map held before the upgrade.
#[cfg(feature = "try-runtime")]
pub(crate) fn count_upgradable<Map, MapKey, MapValue, K, V>(
	upgradable: impl Fn(&K, &V) -> bool,
) -> Vec<u8>
where
	Map: generator::StorageMap<MapKey, MapValue>,
	Map::Hasher: ReversibleStorageHasher,
	MapKey: FullEncode,
	MapValue: FullCodec,
	K: Decode,
	V: Decode,
{
	use codec::Encode;
	let count = old_entries::<Map, MapKey, MapValue, K, V>()
		.filter(|(key, value)| upgradable(key, value))
		.count() as u64;
	count.encode()
}

/// Checks that every entry of `Map` can be decoded and is in the latest XCM version.
///
/// Returns the number of upgradable entries before the upgrade (from `state`, the result of
/// [`count_upgradable`]) and the number of entries after.
#[cfg(feature = "try-runtime")]
pub(crate) fn check_upgraded<Map, K, V>(
	state: Vec<u8>,
	name: &str,
	is_latest: impl Fn(&K, &V) -> bool,
) -> Result<(u64, u64), sp_runtime::TryRuntimeError>
where
	Map: frame_support::IterableStorageMap<K, V> + frame_support::storage::StoragePrefixedMap<V>,
	K: FullCodec + Debug,
	V: FullCodec,
{
	let upgradable = u64::decode(&mut &state[..]).map_err(|_| "invalid state")?;
	let raw_count = count_entries::<Map, V>();
	let mut decoded_count = 0u64;
	for (key, value) in Map::iter() {
		decoded_count += 1;
		if !is_latest(&key, &value) {
			log::error!(target: LOG_TARGET, "{name} entry {key:?} still needs upgrading");
			return Err("an entry still needs upgrading".into());
		}
	}
	if raw_count != decoded_count {
		log::error!(target: LOG_TARGET, "{name} holds entries that cannot be decoded");
		return Err("an entry cannot be decoded".into());
	}
	Ok((upgradable, raw_count))
}

/// Counts the raw entries of `Map`, including those whose key or value can't be decoded.
#[cfg(any(feature = "try-runtime", test))]
pub(crate) fn count_entries<Map, V>() -> u64
where
	Map: frame_support::storage::StoragePrefixedMap<V>,
	V: FullCodec,
{
	let prefix = Map::final_prefix();
	frame_support::storage::KeyPrefixIterator::new(prefix.to_vec(), prefix.to_vec(), |_| Ok(()))
		.count() as u64
}
