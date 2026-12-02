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

//! The migration stage of `pallet_multi_asset_bounties`.

#[cfg(feature = "try-runtime")]
use super::{count_entries, is_latest};
use super::{old_entries, UpgradeToLatest, Upgraded, LOG_TARGET};
#[cfg(feature = "try-runtime")]
use alloc::vec::Vec;
use codec::Decode;
use core::marker::PhantomData;
use frame_support::{
	storage::{PrefixIterator, StoragePrefixedMap},
	traits::{Get, OnRuntimeUpgrade},
	weights::Weight,
};
use pallet_multi_asset_bounties::{
	Bounties, Bounty, BountyIndex, BountyStatus, ChildBounties, ChildBounty, Config, PaymentIdOf,
};
use sp_runtime::Saturating;

/// The type `Upgrade` reads values of `T` as, before the upgrade.
type Stored<Upgrade, T> = <Upgrade as UpgradeToLatest<T>>::Stored;

/// `pallet_multi_asset_bounties::BountyStatus` as stored before the upgrade.
type OldBountyStatus<T, I, BeneficiaryUpgrade> = BountyStatus<
	<T as frame_system::Config>::AccountId,
	PaymentIdOf<T, I>,
	Stored<BeneficiaryUpgrade, <T as Config<I>>::Beneficiary>,
>;

/// `pallet_multi_asset_bounties::Bounty` as stored before the upgrade.
type OldBounty<T, I, AssetKindUpgrade, BeneficiaryUpgrade> = Bounty<
	<T as frame_system::Config>::AccountId,
	<T as Config<I>>::Balance,
	Stored<AssetKindUpgrade, <T as Config<I>>::AssetKind>,
	<T as frame_system::Config>::Hash,
	PaymentIdOf<T, I>,
	Stored<BeneficiaryUpgrade, <T as Config<I>>::Beneficiary>,
>;

/// `pallet_multi_asset_bounties::ChildBounty` as stored before the upgrade.
type OldChildBounty<T, I, BeneficiaryUpgrade> = ChildBounty<
	<T as frame_system::Config>::AccountId,
	<T as Config<I>>::Balance,
	<T as frame_system::Config>::Hash,
	PaymentIdOf<T, I>,
	Stored<BeneficiaryUpgrade, <T as Config<I>>::Beneficiary>,
>;

/// Upgrades the asset kind of every bounty in `pallet_multi_asset_bounties::Bounties`, and the
/// beneficiary of every bounty and child bounty (in `ChildBounties`) being paid out, with
/// `AssetKindUpgrade` and `BeneficiaryUpgrade`.
///
/// Child bounties take their asset kind from their parent bounty. Bounties and child bounties that
/// can't be upgraded are logged and left as they are: removing them would strand their funds.
pub struct MultiAssetBountiesStage<T, I, AssetKindUpgrade, BeneficiaryUpgrade>(
	PhantomData<(T, I, AssetKindUpgrade, BeneficiaryUpgrade)>,
);

impl<T, I, AssetKindUpgrade, BeneficiaryUpgrade>
	MultiAssetBountiesStage<T, I, AssetKindUpgrade, BeneficiaryUpgrade>
where
	T: Config<I>,
	I: 'static,
	AssetKindUpgrade: UpgradeToLatest<T::AssetKind>,
	BeneficiaryUpgrade: UpgradeToLatest<T::Beneficiary>,
{
	/// Returns `status` with its beneficiary, if any, in the latest XCM version, or `status`
	/// itself if the beneficiary can't be upgraded.
	#[allow(clippy::type_complexity)]
	fn upgrade_status(
		status: OldBountyStatus<T, I, BeneficiaryUpgrade>,
	) -> Result<
		Upgraded<BountyStatus<T::AccountId, PaymentIdOf<T, I>, T::Beneficiary>>,
		OldBountyStatus<T, I, BeneficiaryUpgrade>,
	> {
		use BountyStatus::*;

		let unchanged = match status {
			FundingAttempted { curator, payment_status } =>
				FundingAttempted { curator, payment_status },
			Funded { curator } => Funded { curator },
			CuratorUnassigned => CuratorUnassigned,
			Active { curator } => Active { curator },
			RefundAttempted { curator, payment_status } =>
				RefundAttempted { curator, payment_status },
			PayoutAttempted { curator, beneficiary, payment_status } =>
				return match BeneficiaryUpgrade::upgrade(beneficiary) {
					Ok(Upgraded::Unchanged(beneficiary)) =>
						Ok(Upgraded::Unchanged(PayoutAttempted {
							curator,
							beneficiary,
							payment_status,
						})),
					Ok(Upgraded::Changed(beneficiary)) => Ok(Upgraded::Changed(PayoutAttempted {
						curator,
						beneficiary,
						payment_status,
					})),
					Err(beneficiary) =>
						Err(PayoutAttempted { curator, beneficiary, payment_status }),
				},
		};
		Ok(Upgraded::Unchanged(unchanged))
	}

	/// The child bounties as stored before the upgrade, with their parent and child bounty indices.
	fn old_child_bounties(
	) -> PrefixIterator<((BountyIndex, BountyIndex), OldChildBounty<T, I, BeneficiaryUpgrade>)> {
		let prefix = ChildBounties::<T, I>::final_prefix().to_vec();
		// Both keys are hashed with `Twox64Concat`: 8 bytes of hash, then the index.
		PrefixIterator::new(prefix.clone(), prefix, |raw_key, mut value| {
			let mut key = raw_key.get(8..).ok_or("child bounty key too short")?;
			let parent = BountyIndex::decode(&mut key)?;
			let mut key = key.get(8..).ok_or("child bounty key too short")?;
			let child = BountyIndex::decode(&mut key)?;
			Ok(((parent, child), Decode::decode(&mut value)?))
		})
	}

	/// Whether `status` has no beneficiary, or one in the latest XCM version.
	#[cfg(feature = "try-runtime")]
	fn is_latest_status(
		status: &BountyStatus<T::AccountId, PaymentIdOf<T, I>, T::Beneficiary>,
	) -> bool {
		match status {
			BountyStatus::PayoutAttempted { beneficiary, .. } =>
				is_latest::<BeneficiaryUpgrade, _>(beneficiary),
			_ => true,
		}
	}

	/// The number of bounties and child bounties, and how many of them can't be upgraded.
	#[cfg(feature = "try-runtime")]
	fn count() -> (u64, u64, u64) {
		let bounties = count_entries::<Bounties<T, I>, _>();
		let child_bounties = count_entries::<ChildBounties<T, I>, _>();
		let stuck_bounties = old_entries::<
			Bounties<T, I>,
			_,
			_,
			BountyIndex,
			OldBounty<T, I, AssetKindUpgrade, BeneficiaryUpgrade>,
		>()
		.filter(|(_, bounty)| {
			AssetKindUpgrade::upgrade(bounty.asset_kind.clone()).is_err() ||
				Self::upgrade_status(bounty.status.clone()).is_err()
		})
		.count() as u64;
		let stuck_child_bounties = Self::old_child_bounties()
			.filter(|(_, child_bounty)| Self::upgrade_status(child_bounty.status.clone()).is_err())
			.count() as u64;
		(bounties, child_bounties, stuck_bounties.saturating_add(stuck_child_bounties))
	}
}

impl<T, I, AssetKindUpgrade, BeneficiaryUpgrade> OnRuntimeUpgrade
	for MultiAssetBountiesStage<T, I, AssetKindUpgrade, BeneficiaryUpgrade>
where
	T: Config<I>,
	I: 'static,
	AssetKindUpgrade: UpgradeToLatest<T::AssetKind>,
	BeneficiaryUpgrade: UpgradeToLatest<T::Beneficiary>,
{
	fn on_runtime_upgrade() -> Weight {
		let (mut reads, mut writes) = (0u64, 0u64);
		// The final read past the last entry, of each map.
		reads.saturating_accrue(2);

		// Values are overwritten in place, so no key is added to the maps being iterated.
		for (index, bounty) in old_entries::<
			Bounties<T, I>,
			_,
			_,
			BountyIndex,
			OldBounty<T, I, AssetKindUpgrade, BeneficiaryUpgrade>,
		>() {
			reads.saturating_inc();
			let Bounty { asset_kind, value, metadata, status } = bounty;
			match (AssetKindUpgrade::upgrade(asset_kind), Self::upgrade_status(status)) {
				(Ok(asset_kind), Ok(status)) =>
					if asset_kind.is_changed() || status.is_changed() {
						writes.saturating_inc();
						Bounties::<T, I>::insert(
							index,
							Bounty {
								asset_kind: asset_kind.into_inner(),
								value,
								metadata,
								status: status.into_inner(),
							},
						);
					},
				(asset_kind, status) => log::error!(
					target: LOG_TARGET,
					"Cannot upgrade bounty {}, leaving it as it is. Asset kind: {:?}, status: {:?}",
					index,
					asset_kind,
					status,
				),
			}
		}

		for ((parent, child), child_bounty) in Self::old_child_bounties() {
			reads.saturating_inc();
			let ChildBounty { parent_bounty, value, metadata, status } = child_bounty;
			match Self::upgrade_status(status) {
				Ok(Upgraded::Unchanged(_)) => {},
				Ok(Upgraded::Changed(status)) => {
					writes.saturating_inc();
					ChildBounties::<T, I>::insert(
						parent,
						child,
						ChildBounty { parent_bounty, value, metadata, status },
					);
				},
				Err(status) => log::error!(
					target: LOG_TARGET,
					"Cannot upgrade child bounty {}/{}, leaving it as it is. Status: {:?}",
					parent,
					child,
					status,
				),
			}
		}
		T::DbWeight::get().reads_writes(reads, writes)
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<Vec<u8>, sp_runtime::TryRuntimeError> {
		use codec::Encode;
		Ok(Self::count().encode())
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
		use frame_support::ensure;

		let (bounties, child_bounties, stuck) =
			<(u64, u64, u64)>::decode(&mut &state[..]).map_err(|_| "invalid state")?;
		ensure!(count_entries::<Bounties<T, I>, _>() == bounties, "Bounties changed size");
		ensure!(
			count_entries::<ChildBounties<T, I>, _>() == child_bounties,
			"ChildBounties changed size"
		);

		let mut decoded = 0u64;
		let mut outdated = 0u64;
		for (_, bounty) in Bounties::<T, I>::iter() {
			decoded.saturating_inc();
			if !is_latest::<AssetKindUpgrade, _>(&bounty.asset_kind) ||
				!Self::is_latest_status(&bounty.status)
			{
				outdated.saturating_inc();
			}
		}
		for (_, _, child_bounty) in ChildBounties::<T, I>::iter() {
			decoded.saturating_inc();
			if !Self::is_latest_status(&child_bounty.status) {
				outdated.saturating_inc();
			}
		}
		ensure!(
			decoded == bounties.saturating_add(child_bounties),
			"a bounty or child bounty cannot be decoded"
		);
		if outdated != stuck {
			log::error!(
				target: LOG_TARGET,
				"{} bounties and child bounties still need upgrading, {} couldn't be upgraded",
				outdated,
				stuck,
			);
			return Err("a bounty or child bounty still needs upgrading".into());
		}
		Ok(())
	}
}
