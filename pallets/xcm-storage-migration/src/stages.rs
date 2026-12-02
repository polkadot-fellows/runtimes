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

//! The migration stages, one per storage item holding versioned XCM data.

#[cfg(feature = "try-runtime")]
use super::{check_upgraded, count_upgradable, is_latest};
use super::{legacy::LegacyTrap, old_entries, UpgradeToLatest, Upgraded, LOG_TARGET};
use alloc::vec::Vec;
#[cfg(feature = "try-runtime")]
use codec::{Decode, Encode};
use core::marker::PhantomData;
use frame_support::{
	storage::{types::ValueQuery, unhashed},
	traits::{tokens::Pay, Get, OnRuntimeUpgrade, PalletInfoAccess},
	weights::Weight,
	Identity,
};
use sp_core::H256;
use sp_runtime::{FixedU128, Saturating};

/// `pallet_treasury::SpendStatus` as stored before the upgrade.
type OldSpendStatus<T, I, AssetKindUpgrade, BeneficiaryUpgrade> = pallet_treasury::SpendStatus<
	<AssetKindUpgrade as UpgradeToLatest<<T as pallet_treasury::Config<I>>::AssetKind>>::Stored,
	pallet_treasury::AssetBalanceOf<T, I>,
	<BeneficiaryUpgrade as UpgradeToLatest<<T as pallet_treasury::Config<I>>::Beneficiary>>::Stored,
	pallet_treasury::BlockNumberFor<T, I>,
	<<T as pallet_treasury::Config<I>>::Paymaster as Pay>::Id,
>;

/// Re-keys `pallet_asset_rate::ConversionRateToNative`, upgrading every asset kind with
/// `Upgrade`.
///
/// On a collision with an existing conversion rate, the existing one is kept. Conversion rates of
/// asset kinds that can't be upgraded are removed.
pub struct AssetRateStage<T, Upgrade>(PhantomData<(T, Upgrade)>);

impl<T, Upgrade> OnRuntimeUpgrade for AssetRateStage<T, Upgrade>
where
	T: pallet_asset_rate::Config,
	Upgrade: UpgradeToLatest<T::AssetKind>,
{
	fn on_runtime_upgrade() -> Weight {
		use pallet_asset_rate::ConversionRateToNative as Rates;

		let (mut reads, mut writes) = (0u64, 0u64);
		// The final read past the last entry.
		reads.saturating_inc();
		// Upgraded entries are inserted into the map being iterated, so they may be read again:
		// they're in the latest version by then and left as they are.
		let mut entries = old_entries::<Rates<T>, _, _, Upgrade::Stored, FixedU128>();
		while let Some((old_asset_kind, rate)) = entries.next() {
			reads.saturating_inc();
			match Upgrade::upgrade(old_asset_kind) {
				Ok(Upgraded::Unchanged(_)) => {},
				Ok(Upgraded::Changed(new_asset_kind)) => {
					unhashed::kill(entries.last_raw_key());
					reads.saturating_inc();
					writes.saturating_inc();
					if Rates::<T>::contains_key(&new_asset_kind) {
						log::warn!(
							target: LOG_TARGET,
							"Conversion rate for {:?} already exists, dropping the old one",
							new_asset_kind,
						);
					} else {
						Rates::<T>::insert(&new_asset_kind, rate);
						writes.saturating_inc();
					}
				},
				Err(old_asset_kind) => {
					unhashed::kill(entries.last_raw_key());
					writes.saturating_inc();
					log::error!(
						target: LOG_TARGET,
						"Cannot upgrade asset kind {:?}, removing its conversion rate",
						old_asset_kind,
					);
				},
			}
		}
		T::DbWeight::get().reads_writes(reads, writes)
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<Vec<u8>, sp_runtime::TryRuntimeError> {
		use pallet_asset_rate::ConversionRateToNative as Rates;

		Ok(count_upgradable::<Rates<T>, _, _, Upgrade::Stored, FixedU128>(|asset_kind, _| {
			Upgrade::upgrade(asset_kind.clone()).is_ok()
		}))
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
		let (upgradable, after) =
			check_upgraded::<pallet_asset_rate::ConversionRateToNative<T>, _, _>(
				state,
				"ConversionRateToNative",
				|asset_kind, _| is_latest::<Upgrade, _>(asset_kind),
			)?;
		// Entries can only be dropped when two asset kinds upgrade to the same one.
		frame_support::ensure!(after <= upgradable, "ConversionRateToNative gained entries");
		Ok(())
	}
}

/// Upgrades the asset kind and beneficiary of every spend in `pallet_treasury::Spends`, with
/// `AssetKindUpgrade` and `BeneficiaryUpgrade`.
///
/// Use [`sp_runtime::traits::Identity`] for a part that holds no outdated XCM data. A spend is
/// removed if either part can't be upgraded.
pub struct TreasurySpendsStage<T, I, AssetKindUpgrade, BeneficiaryUpgrade>(
	PhantomData<(T, I, AssetKindUpgrade, BeneficiaryUpgrade)>,
);

impl<T, I, AssetKindUpgrade, BeneficiaryUpgrade> OnRuntimeUpgrade
	for TreasurySpendsStage<T, I, AssetKindUpgrade, BeneficiaryUpgrade>
where
	T: pallet_treasury::Config<I>,
	I: 'static,
	AssetKindUpgrade: UpgradeToLatest<T::AssetKind>,
	BeneficiaryUpgrade: UpgradeToLatest<T::Beneficiary>,
{
	fn on_runtime_upgrade() -> Weight {
		use pallet_treasury::{SpendIndex, SpendStatus, Spends};

		let (mut reads, mut writes) = (0u64, 0u64);
		// The final read past the last entry.
		reads.saturating_inc();
		// Spends are overwritten in place, so no key is added to the map being iterated.
		for (index, spend) in old_entries::<
			Spends<T, I>,
			_,
			_,
			SpendIndex,
			OldSpendStatus<T, I, AssetKindUpgrade, BeneficiaryUpgrade>,
		>() {
			reads.saturating_inc();
			let SpendStatus { asset_kind, amount, beneficiary, valid_from, expire_at, status } =
				spend;
			match (AssetKindUpgrade::upgrade(asset_kind), BeneficiaryUpgrade::upgrade(beneficiary))
			{
				(Ok(asset_kind), Ok(beneficiary)) =>
					if asset_kind.is_changed() || beneficiary.is_changed() {
						writes.saturating_inc();
						Spends::<T, I>::insert(
							index,
							SpendStatus {
								asset_kind: asset_kind.into_inner(),
								amount,
								beneficiary: beneficiary.into_inner(),
								valid_from,
								expire_at,
								status,
							},
						);
					},
				(asset_kind, beneficiary) => {
					log::error!(
						target: LOG_TARGET,
						"Cannot upgrade treasury spend {}, removing it. Asset kind: {:?}, \
						beneficiary: {:?}",
						index,
						asset_kind,
						beneficiary,
					);
					writes.saturating_inc();
					Spends::<T, I>::remove(index);
				},
			}
		}
		T::DbWeight::get().reads_writes(reads, writes)
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<Vec<u8>, sp_runtime::TryRuntimeError> {
		use pallet_treasury::{SpendIndex, Spends};

		Ok(count_upgradable::<
			Spends<T, I>,
			_,
			_,
			SpendIndex,
			OldSpendStatus<T, I, AssetKindUpgrade, BeneficiaryUpgrade>,
		>(|_, spend| {
			AssetKindUpgrade::upgrade(spend.asset_kind.clone()).is_ok() &&
				BeneficiaryUpgrade::upgrade(spend.beneficiary.clone()).is_ok()
		}))
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
		let (upgradable, after) =
			check_upgraded::<pallet_treasury::Spends<T, I>, _, _>(state, "Spends", |_, spend| {
				is_latest::<AssetKindUpgrade, _>(&spend.asset_kind) &&
					is_latest::<BeneficiaryUpgrade, _>(&spend.beneficiary)
			})?;
		frame_support::ensure!(after == upgradable, "Spends lost entries that could be upgraded");
		Ok(())
	}
}

/// `pallet_xcm::AssetTraps`, of the `pallet_xcm` instance `XcmPallet`.
#[frame_support::storage_alias]
pub(crate) type AssetTraps<XcmPallet: PalletInfoAccess> =
	StorageMap<XcmPallet, Identity, H256, u32, ValueQuery>;

/// Moves the asset traps listed by `Traps` in `pallet_xcm::AssetTraps` of the pallet `XcmPallet` to
/// their key in the latest XCM version, adding to any count already there.
///
/// Asset traps are keyed by a hash, so `Traps` gives their preimages. Listed traps that aren't in
/// storage (e.g. already claimed) are skipped, and only listed traps are read. `pallet_xcm` hashes
/// new traps in the latest XCM version, so no other trap needs moving.
///
/// `T` is only used for its database weights.
pub struct AssetTrapsStage<T, XcmPallet, Traps>(PhantomData<(T, XcmPallet, Traps)>);

impl<T, XcmPallet, Traps> AssetTrapsStage<T, XcmPallet, Traps>
where
	XcmPallet: PalletInfoAccess,
{
	/// Moves the asset trap `trap`, if it's in storage. Returns whether it was moved.
	fn move_trap(trap: &LegacyTrap) -> bool {
		let Some(old_hash) = trap.hash() else {
			log::error!(target: LOG_TARGET, "Cannot encode asset trap {:?}, skipping it", trap);
			return false;
		};
		let count = AssetTraps::<XcmPallet>::get(old_hash);
		if count == 0 {
			log::debug!(target: LOG_TARGET, "Asset trap {:?} not found, skipping it", old_hash);
			return false;
		}
		let Some(new_hash) = trap.latest_hash() else {
			log::error!(
				target: LOG_TARGET,
				"Cannot upgrade asset trap {:?}, leaving it as it is: {:?}",
				old_hash,
				trap,
			);
			return false;
		};
		AssetTraps::<XcmPallet>::remove(old_hash);
		AssetTraps::<XcmPallet>::mutate(new_hash, |existing| {
			*existing = existing.saturating_add(count)
		});
		log::debug!(target: LOG_TARGET, "Moved asset trap {:?} to {:?}", old_hash, new_hash);
		true
	}
}

impl<T, XcmPallet, Traps> OnRuntimeUpgrade for AssetTrapsStage<T, XcmPallet, Traps>
where
	T: frame_system::Config,
	XcmPallet: PalletInfoAccess,
	Traps: Get<Vec<LegacyTrap>>,
{
	fn on_runtime_upgrade() -> Weight {
		let traps = Traps::get();
		let mut moved = 0u64;
		for trap in &traps {
			if Self::move_trap(trap) {
				moved.saturating_inc();
			}
		}
		log::info!(
			target: LOG_TARGET,
			"Moved {} of {} legacy asset traps of {}",
			moved,
			traps.len(),
			XcmPallet::name(),
		);
		// One read per listed trap, and for every trap moved: one write to remove it, and one read
		// and one write to add it to the new key.
		let listed = traps.len() as u64;
		T::DbWeight::get().reads_writes(listed.saturating_add(moved), moved.saturating_mul(2))
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<Vec<u8>, sp_runtime::TryRuntimeError> {
		use alloc::collections::{BTreeMap, BTreeSet};

		// The count of every new key after the upgrade, and the old keys that must be gone.
		let mut expected = BTreeMap::<H256, u32>::new();
		let mut moved = BTreeSet::<H256>::new();
		for trap in Traps::get() {
			let (Some(old_hash), Some(new_hash)) = (trap.hash(), trap.latest_hash()) else {
				continue
			};
			let count = AssetTraps::<XcmPallet>::get(old_hash);
			if count == 0 || !moved.insert(old_hash) {
				continue;
			}
			let new_count = expected
				.entry(new_hash)
				.or_insert_with(|| AssetTraps::<XcmPallet>::get(new_hash));
			*new_count = new_count.saturating_add(count);
		}
		log::info!(
			target: LOG_TARGET,
			"{} of the listed asset traps of {} are in storage and will be moved",
			moved.len(),
			XcmPallet::name(),
		);
		let expected: Vec<(H256, u32)> = expected.into_iter().collect();
		let moved: Vec<H256> = moved.into_iter().collect();
		Ok((expected, moved).encode())
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
		let (expected, moved) = <(Vec<(H256, u32)>, Vec<H256>)>::decode(&mut &state[..])
			.map_err(|_| "invalid state")?;
		for old_hash in moved {
			if AssetTraps::<XcmPallet>::contains_key(old_hash) {
				log::error!(target: LOG_TARGET, "Asset trap {:?} wasn't moved", old_hash);
				return Err("an asset trap wasn't moved".into());
			}
		}
		for (new_hash, count) in expected {
			let actual = AssetTraps::<XcmPallet>::get(new_hash);
			if actual != count {
				log::error!(
					target: LOG_TARGET,
					"Asset trap {:?} has count {}, expected {}",
					new_hash,
					actual,
					count,
				);
				return Err("an asset trap has the wrong count".into());
			}
		}
		Ok(())
	}
}
