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

//! Types as they were encoded in storage before the upgrade, used only to decode the data the
//! stages upgrade.

use alloc::vec::Vec;
use codec::{Decode, Encode};
use sp_core::H256;
use sp_runtime::traits::{BlakeTwo256, Hash};

/// [`polkadot_runtime_common::impls::VersionedLocatableAsset`] with its XCM v3 variant.
///
/// Decodes every encoding of the current type, to the variant of the same version.
#[derive(Encode, Decode, Eq, PartialEq, Clone, Debug)]
pub enum VersionedLocatableAsset {
	#[codec(index = 3)]
	V3 { location: xcm::v3::Location, asset_id: xcm::v3::AssetId },
	#[codec(index = 4)]
	V4 { location: xcm::v4::Location, asset_id: xcm::v4::AssetId },
	#[codec(index = 5)]
	V5 { location: xcm::v5::Location, asset_id: xcm::v5::AssetId },
}

impl From<polkadot_runtime_common::impls::VersionedLocatableAsset> for VersionedLocatableAsset {
	fn from(asset: polkadot_runtime_common::impls::VersionedLocatableAsset) -> Self {
		use polkadot_runtime_common::impls::VersionedLocatableAsset as Current;
		match asset {
			Current::V3 { location, asset_id } => Self::V3 { location, asset_id },
			Current::V4 { location, asset_id } => Self::V4 { location, asset_id },
			Current::V5 { location, asset_id } => Self::V5 { location, asset_id },
		}
	}
}

/// `xcm::VersionedAssets` as it was encoded by XCM v1, v2 and v3, used to find the asset traps that
/// [`super::AssetTrapsStage`] upgrades.
///
/// The types of XCM v1 and v2 no longer exist, so every variant holds XCM v3 assets. This only
/// works for concrete, fungible assets whose junctions encode the same in every version. Traps of
/// other assets aren't found and are left as they are.
#[derive(Encode, Decode, Eq, PartialEq, Clone, Debug)]
pub enum VersionedAssets {
	#[codec(index = 1)]
	V1(xcm::v3::MultiAssets),
	#[codec(index = 2)]
	V2(xcm::v3::MultiAssets),
	#[codec(index = 3)]
	V3(xcm::v3::MultiAssets),
}

impl VersionedAssets {
	/// The assets, in XCM v3.
	pub fn as_v3(&self) -> &xcm::v3::MultiAssets {
		match self {
			Self::V1(assets) | Self::V2(assets) | Self::V3(assets) => assets,
		}
	}
}

/// An asset trap of `pallet_xcm::AssetTraps` created before XCM v4, given by its preimage.
///
/// `pallet_xcm` keys asset traps by the hash of the claimer and assets in the XCM version they were
/// trapped with. [`super::AssetTrapsStage`] moves the trap to its key in the latest XCM version, so
/// `claim_assets` finds it. The claimer is given in XCM v3, see [`encode_v1_location`] for XCM v1
/// and v2 traps.
#[derive(Encode, Decode, Eq, PartialEq, Clone, Debug)]
pub struct LegacyTrap {
	/// The origin that trapped the assets, and that can claim them.
	pub claimer: xcm::v3::Location,
	/// The trapped assets.
	pub assets: VersionedAssets,
}

impl LegacyTrap {
	/// A trap of `assets` by `claimer`, in XCM `version` 1, 2 or 3.
	pub fn new(
		version: u8,
		claimer: xcm::v3::Location,
		assets: Vec<(xcm::v3::Location, u128)>,
	) -> Self {
		let assets = assets.into_iter().map(xcm::v3::MultiAsset::from).collect::<Vec<_>>().into();
		let assets = match version {
			1 => VersionedAssets::V1(assets),
			2 => VersionedAssets::V2(assets),
			_ => VersionedAssets::V3(assets),
		};
		Self { claimer, assets }
	}

	/// The preimage of the trap's key: the claimer and the assets, encoded as in the XCM version of
	/// the assets.
	///
	/// `None` if the claimer can't be encoded in that version.
	pub fn preimage(&self) -> Option<Vec<u8>> {
		let mut preimage = match self.assets {
			VersionedAssets::V1(_) | VersionedAssets::V2(_) => encode_v1_location(&self.claimer)?,
			VersionedAssets::V3(_) => self.claimer.encode(),
		};
		self.assets.encode_to(&mut preimage);
		Some(preimage)
	}

	/// The key of the trap in `pallet_xcm::AssetTraps`.
	///
	/// `None` if the claimer can't be encoded in the XCM version of the assets.
	pub fn hash(&self) -> Option<H256> {
		self.preimage().map(|preimage| BlakeTwo256::hash(&preimage))
	}

	/// The key of the same trap in the latest XCM version, the one that
	/// `pallet_xcm::Pallet::claim_assets` looks up.
	///
	/// `None` if the claimer or the assets can't be represented in the latest XCM version.
	pub fn latest_hash(&self) -> Option<H256> {
		let claimer =
			xcm::latest::Location::try_from(xcm::VersionedLocation::V3(self.claimer)).ok()?;
		let assets =
			xcm::latest::Assets::try_from(xcm::VersionedAssets::V3(self.assets.as_v3().clone()))
				.ok()?;
		// As hashed by `pallet_xcm`, which versions the assets but not the origin.
		Some(BlakeTwo256::hash_of(&(&claimer, &xcm::VersionedAssets::from(assets))))
	}
}

/// Encodes an XCM v3 location as the XCM v1 location it was converted from.
///
/// Only the network of account junctions differs: a `NetworkId` in XCM v1 (`Any` became `None`), an
/// `Option<NetworkId>` in XCM v3. Returns `None` for networks and junctions not known to encode
/// alike.
pub fn encode_v1_location(location: &xcm::v3::Location) -> Option<Vec<u8>> {
	use codec::Compact;
	use xcm::v3::{Junction::*, NetworkId};

	/// The encoding of `network` as an XCM v1 `NetworkId`.
	fn v1_network(network: &Option<NetworkId>) -> Option<u8> {
		match network {
			None => Some(0),
			Some(NetworkId::Polkadot) => Some(2),
			Some(NetworkId::Kusama) => Some(3),
			Some(_) => None,
		}
	}

	let mut encoded = alloc::vec![location.parents, location.interior.len() as u8];
	for junction in location.interior.iter() {
		match junction {
			Parachain(_) | PalletInstance(_) | GeneralIndex(_) | OnlyChild =>
				junction.encode_to(&mut encoded),
			AccountId32 { network, id } => {
				encoded.extend([1, v1_network(network)?]);
				encoded.extend(id);
			},
			AccountIndex64 { network, index } => {
				encoded.extend([2, v1_network(network)?]);
				Compact(*index).encode_to(&mut encoded);
			},
			AccountKey20 { network, key } => {
				encoded.extend([3, v1_network(network)?]);
				encoded.extend(key);
			},
			_ => return None,
		}
	}
	Some(encoded)
}
