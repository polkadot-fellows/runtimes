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

//! Tests of the migration stages.

use super::*;
use codec::Encode;
use frame_support::{
	derive_impl, parameter_types,
	storage::unhashed,
	traits::{
		tokens::{Pay, PayWithSource, PaymentStatus, UnityAssetBalanceConversion},
		ConstU32, ConstU64, NeverEnsureOrigin, OnRuntimeUpgrade,
	},
	weights::constants::RocksDbWeight,
	PalletId,
};
use pallet_asset_rate::ConversionRateToNative;
use pallet_treasury::{PaymentState, SpendStatus, Spends};
use parachains_common::pay::VersionedLocatableAccount;
#[cfg(feature = "runtime-benchmarks")]
use polkadot_runtime_common::impls::benchmarks::{AssetRateArguments, TreasuryArguments};
use sp_runtime::{
	traits::{IdentityLookup, TryConvert},
	BuildStorage, FixedU128,
};
use xcm::{latest::prelude::*, v3::Junctions as V3Junctions};

type Block = frame_system::mocking::MockBlock<Test>;
type AccountId = u64;
type Balance = u64;

frame_support::construct_runtime!(
	pub enum Test {
		System: frame_system,
		Balances: pallet_balances,
		AssetRate: pallet_asset_rate,
		Treasury: pallet_treasury,
		Preimage: pallet_preimage,
		MultiAssetBounties: pallet_multi_asset_bounties,
	}
);

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
	type Block = Block;
	type DbWeight = RocksDbWeight;
	type AccountData = pallet_balances::AccountData<Balance>;
}

#[derive_impl(pallet_balances::config_preludes::TestDefaultConfig)]
impl pallet_balances::Config for Test {
	type AccountStore = System;
}

impl pallet_asset_rate::Config for Test {
	type WeightInfo = ();
	type RuntimeEvent = RuntimeEvent;
	type CreateOrigin = frame_system::EnsureRoot<AccountId>;
	type RemoveOrigin = frame_system::EnsureRoot<AccountId>;
	type UpdateOrigin = frame_system::EnsureRoot<AccountId>;
	type Currency = Balances;
	type AssetKind = VersionedLocatableAsset;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = AssetRateArguments;
}

/// A paymaster that is never meant to be called.
pub struct NoPay;
impl Pay for NoPay {
	type Balance = Balance;
	type Beneficiary = VersionedLocation;
	type AssetKind = VersionedLocatableAsset;
	type Id = u64;
	type Error = ();
	fn pay(_: &VersionedLocation, _: VersionedLocatableAsset, _: Balance) -> Result<u64, ()> {
		Err(())
	}
	fn check_payment(_: u64) -> PaymentStatus {
		PaymentStatus::Unknown
	}
	#[cfg(feature = "runtime-benchmarks")]
	fn ensure_successful(_: &VersionedLocation, _: VersionedLocatableAsset, _: Balance) {}
	#[cfg(feature = "runtime-benchmarks")]
	fn ensure_concluded(_: u64) {}
}

parameter_types! {
	pub const TreasuryPalletId: PalletId = PalletId(*b"py/trsry");
}

impl pallet_treasury::Config for Test {
	type Currency = Balances;
	type RejectOrigin = frame_system::EnsureRoot<AccountId>;
	type RuntimeEvent = RuntimeEvent;
	type SpendPeriod = ();
	type Burn = ();
	type BurnDestination = ();
	type PalletId = TreasuryPalletId;
	type SpendFunds = ();
	type MaxApprovals = ConstU32<100>;
	type WeightInfo = ();
	type SpendOrigin = NeverEnsureOrigin<Balance>;
	type AssetKind = VersionedLocatableAsset;
	type Beneficiary = VersionedLocation;
	type BeneficiaryLookup = IdentityLookup<Self::Beneficiary>;
	type Paymaster = NoPay;
	type BalanceConverter = UnityAssetBalanceConversion;
	type PayoutPeriod = ();
	type BlockNumberProvider = System;
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = TreasuryArguments;
}

impl pallet_preimage::Config for Test {
	type WeightInfo = ();
	type RuntimeEvent = RuntimeEvent;
	type Currency = Balances;
	type ManagerOrigin = frame_system::EnsureRoot<AccountId>;
	type Consideration = ();
}

/// A paymaster with a source that is never meant to be called.
pub struct NoPayWithSource;
impl PayWithSource for NoPayWithSource {
	type Balance = Balance;
	type Source = VersionedLocatableAccount;
	type Beneficiary = VersionedLocatableAccount;
	type AssetKind = VersionedLocatableAsset;
	type Id = u64;
	type Error = ();
	fn pay(
		_: &VersionedLocatableAccount,
		_: &VersionedLocatableAccount,
		_: VersionedLocatableAsset,
		_: Balance,
	) -> Result<u64, ()> {
		Err(())
	}
	fn check_payment(_: u64) -> PaymentStatus {
		PaymentStatus::Unknown
	}
	#[cfg(feature = "runtime-benchmarks")]
	fn ensure_successful(
		_: &VersionedLocatableAccount,
		_: &VersionedLocatableAccount,
		_: VersionedLocatableAsset,
		_: Balance,
	) {
	}
	#[cfg(feature = "runtime-benchmarks")]
	fn ensure_concluded(_: u64) {}
}

/// A payment source that is never meant to be looked up.
pub struct NoSource;
impl<A> TryConvert<A, VersionedLocatableAccount> for NoSource {
	fn try_convert(value: A) -> Result<VersionedLocatableAccount, A> {
		Err(value)
	}
}

impl pallet_multi_asset_bounties::Config for Test {
	type Balance = Balance;
	type RejectOrigin = frame_system::EnsureRoot<AccountId>;
	type SpendOrigin = NeverEnsureOrigin<Balance>;
	type AssetKind = VersionedLocatableAsset;
	type Beneficiary = VersionedLocatableAccount;
	type BeneficiaryLookup = IdentityLookup<Self::Beneficiary>;
	type BountyValueMinimum = ConstU64<1>;
	type ChildBountyValueMinimum = ConstU64<1>;
	type MaxActiveChildBountyCount = ConstU32<10>;
	type WeightInfo = ();
	type FundingSource = NoSource;
	type BountySource = NoSource;
	type ChildBountySource = NoSource;
	type Paymaster = NoPayWithSource;
	type BalanceConverter = UnityAssetBalanceConversion;
	type Preimages = Preimage;
	type Consideration = ();
	#[cfg(feature = "runtime-benchmarks")]
	type BenchmarkHelper = parachains_common::pay::benchmarks::LocalPayWithSourceArguments;
}

type AssetRateMigration = AssetRateStage<Test, VersionedLocatableAssetToLatest>;
type TreasuryMigration =
	TreasurySpendsStage<Test, (), VersionedLocatableAssetToLatest, VersionedLocationToLatest>;
type Migration = (AssetRateMigration, TreasuryMigration);

pub fn new_test_ext() -> sp_io::TestExternalities {
	let storage = frame_system::GenesisConfig::<Test>::default().build_storage().unwrap();
	let mut ext = sp_io::TestExternalities::new(storage);
	ext.execute_with(|| System::set_block_number(1));
	ext
}

fn v3_asset(para_id: u32, general_index: u128) -> legacy::VersionedLocatableAsset {
	use xcm::v3::Junction::*;
	legacy::VersionedLocatableAsset::V3 {
		location: xcm::v3::Location::new(0, V3Junctions::X1(Parachain(para_id))),
		asset_id: xcm::v3::AssetId::Concrete(xcm::v3::Location::new(
			0,
			V3Junctions::X2(PalletInstance(50), GeneralIndex(general_index)),
		)),
	}
}

fn v4_asset(para_id: u32, general_index: u128) -> legacy::VersionedLocatableAsset {
	use xcm::v4::{AssetId, Junction::*, Location};
	legacy::VersionedLocatableAsset::V4 {
		location: Location::new(0, [Parachain(para_id)]),
		asset_id: AssetId(Location::new(0, [PalletInstance(50), GeneralIndex(general_index)])),
	}
}

fn latest_asset(para_id: u32, general_index: u128) -> VersionedLocatableAsset {
	(
		Location::new(0, [Parachain(para_id)]),
		AssetId(Location::new(0, [PalletInstance(50), GeneralIndex(general_index)])),
	)
		.into()
}

/// Can't be upgraded, as abstract asset ids don't exist after XCM v3.
fn abstract_asset() -> legacy::VersionedLocatableAsset {
	legacy::VersionedLocatableAsset::V3 {
		location: xcm::v3::Location::here(),
		asset_id: xcm::v3::AssetId::Abstract([1; 32]),
	}
}

fn v3_beneficiary(account: u8) -> VersionedLocation {
	VersionedLocation::V3(xcm::v3::Location::new(
		0,
		V3Junctions::X1(xcm::v3::Junction::AccountId32 { network: None, id: [account; 32] }),
	))
}

fn latest_beneficiary(account: u8) -> VersionedLocation {
	Location::new(0, [AccountId32 { network: None, id: [account; 32] }]).into()
}

fn spend<AssetKind>(
	asset_kind: AssetKind,
	beneficiary: VersionedLocation,
) -> SpendStatus<AssetKind, Balance, VersionedLocation, u64, u64> {
	SpendStatus {
		asset_kind,
		amount: 10,
		beneficiary,
		valid_from: 1,
		expire_at: 10,
		status: PaymentState::Pending,
	}
}

/// Inserts a conversion rate, with an asset kind of any version, as it was stored before the
/// migration.
fn insert_rate(asset_kind: impl Encode, rate: FixedU128) {
	unhashed::put(&old_key::<ConversionRateToNative<Test>, _, _>(&asset_kind), &rate);
}

/// Inserts a spend, with an asset kind of any version, as it was stored before the migration.
fn insert_spend(index: u32, spend: impl Encode) {
	unhashed::put(&Spends::<Test>::hashed_key_for(index), &spend);
}

/// Fills storage with entries covering every case, returning a check of the expected result.
fn setup() -> impl Fn() {
	let rate = FixedU128::from_u32;
	// Moved to a new key.
	insert_rate(v3_asset(1000, 1), rate(1));
	// Collides with an entry already at the new key, which is kept.
	insert_rate(v3_asset(1000, 2), rate(2));
	insert_rate(latest_asset(1000, 2), rate(20));
	// Can't be upgraded, so it's removed.
	insert_rate(abstract_asset(), rate(3));
	// Already up to date.
	insert_rate(latest_asset(1000, 4), rate(4));
	// Moved from XCM v4.
	insert_rate(v4_asset(1000, 5), rate(5));

	insert_spend(0, spend(v3_asset(1000, 1), v3_beneficiary(1)));
	// Only the beneficiary needs upgrading.
	insert_spend(1, spend(latest_asset(1000, 1), v3_beneficiary(2)));
	// The asset kind can't be upgraded, so the whole spend is removed.
	insert_spend(2, spend(abstract_asset(), v3_beneficiary(3)));
	// Already up to date.
	insert_spend(3, spend(latest_asset(1000, 4), latest_beneficiary(4)));

	move || {
		let mut rates: Vec<_> = ConversionRateToNative::<Test>::iter().collect();
		rates.sort_by_key(|(asset_kind, _)| asset_kind.encode());
		let mut expected = vec![
			(latest_asset(1000, 1), rate(1)),
			(latest_asset(1000, 2), rate(20)),
			(latest_asset(1000, 4), rate(4)),
			(latest_asset(1000, 5), rate(5)),
		];
		expected.sort_by_key(|(asset_kind, _)| asset_kind.encode());
		assert_eq!(rates, expected);
		// No entry is left that can't be decoded.
		assert_eq!(count_entries::<ConversionRateToNative<Test>, _>(), 4);

		assert_eq!(
			Spends::<Test>::get(0),
			Some(spend(latest_asset(1000, 1), latest_beneficiary(1)))
		);
		assert_eq!(
			Spends::<Test>::get(1),
			Some(spend(latest_asset(1000, 1), latest_beneficiary(2)))
		);
		assert_eq!(unhashed::get_raw(&Spends::<Test>::hashed_key_for(2)), None);
		assert_eq!(
			Spends::<Test>::get(3),
			Some(spend(latest_asset(1000, 4), latest_beneficiary(4)))
		);
		assert_eq!(Spends::<Test>::iter().count(), 3);
	}
}

#[test]
fn upgrades_all_stages() {
	new_test_ext().execute_with(|| {
		let check = setup();
		let weight = Migration::on_runtime_upgrade();
		check();
		// At least one read for each of the 10 entries.
		let db_weight = <Test as frame_system::Config>::DbWeight::get();
		assert!(weight.all_gte(db_weight.reads(10)));

		// Running it again changes nothing.
		Migration::on_runtime_upgrade();
		check();
	});
}

#[test]
fn empty_storage_does_nothing() {
	new_test_ext().execute_with(|| {
		let state_root = sp_io::storage::root(sp_runtime::StateVersion::V1);
		Migration::on_runtime_upgrade();
		assert_eq!(sp_io::storage::root(sp_runtime::StateVersion::V1), state_root);
	});
}

#[test]
fn identity_leaves_values_as_they_are() {
	assert_eq!(
		<sp_runtime::traits::Identity as UpgradeToLatest<_>>::upgrade(v3_beneficiary(1)),
		Ok(Upgraded::Unchanged(v3_beneficiary(1)))
	);
}

#[test]
fn converters_upgrade_older_values() {
	type Converter = VersionedLocatableAssetToLatest;
	let latest = latest_asset(1000, 1);
	assert_eq!(Converter::upgrade(v3_asset(1000, 1)), Ok(Upgraded::Changed(latest.clone())));
	assert_eq!(Converter::upgrade(v4_asset(1000, 1)), Ok(Upgraded::Changed(latest.clone())));
	assert_eq!(Converter::upgrade(latest.clone().into()), Ok(Upgraded::Unchanged(latest)));
	assert_eq!(Converter::upgrade(abstract_asset()), Err(abstract_asset()));

	assert_eq!(
		VersionedLocationToLatest::upgrade(v3_beneficiary(1)),
		Ok(Upgraded::Changed(latest_beneficiary(1)))
	);
	assert_eq!(
		VersionedLocationToLatest::upgrade(latest_beneficiary(1)),
		Ok(Upgraded::Unchanged(latest_beneficiary(1)))
	);
}

#[test]
fn legacy_asset_decodes_the_current_one() {
	let v3 = VersionedLocatableAsset::V3 {
		location: xcm::v3::Location::new(0, V3Junctions::X1(xcm::v3::Junction::Parachain(1000))),
		asset_id: xcm::v3::AssetId::Concrete(xcm::v3::Location::here()),
	};
	let v4 = VersionedLocatableAsset::V4 {
		location: xcm::v4::Location::new(0, [xcm::v4::Junction::Parachain(1000)]),
		asset_id: xcm::v4::AssetId(xcm::v4::Location::here()),
	};
	for (current, version) in [(v3, 3), (v4, 4), (latest_asset(1000, 1), 5)] {
		let legacy = legacy::VersionedLocatableAsset::decode(&mut &current.encode()[..]).unwrap();
		assert_eq!(legacy, current.clone().into());
		let legacy_version = match legacy {
			legacy::VersionedLocatableAsset::V3 { .. } => 3,
			legacy::VersionedLocatableAsset::V4 { .. } => 4,
			legacy::VersionedLocatableAsset::V5 { .. } => 5,
		};
		assert_eq!(legacy_version, version);
		assert_eq!(legacy.encode(), current.encode());
	}
}

#[cfg(feature = "try-runtime")]
#[test]
fn try_runtime_checks_pass() {
	new_test_ext().execute_with(|| {
		let _ = setup();
		Migration::try_on_runtime_upgrade(true).unwrap();
	});
}

#[cfg(feature = "try-runtime")]
#[test]
fn try_runtime_post_upgrade_fails_on_leftovers() {
	new_test_ext().execute_with(|| {
		let _ = setup();
		let state = AssetRateMigration::pre_upgrade().unwrap();
		assert!(AssetRateMigration::post_upgrade(state).is_err());
		let state = TreasuryMigration::pre_upgrade().unwrap();
		assert!(TreasuryMigration::post_upgrade(state).is_err());
	});
}

/// Tests of [`MultiAssetBountiesStage`] and [`VersionedLocatableAccountToLatest`].
mod multi_asset_bounties {
	use super::*;
	use pallet_multi_asset_bounties::{
		Bounties, Bounty, BountyStatus, ChildBounties, ChildBounty, PaymentState,
	};

	type BountiesMigration = MultiAssetBountiesStage<
		Test,
		(),
		VersionedLocatableAssetToLatest,
		VersionedLocatableAccountToLatest,
	>;
	type Status = BountyStatus<AccountId, u64, VersionedLocatableAccount>;

	fn v4_account(account: u8) -> VersionedLocatableAccount {
		use xcm::v4::{Junction::AccountId32, Location};
		VersionedLocatableAccount::V4 {
			location: Location::here(),
			account_id: Location::new(0, [AccountId32 { network: None, id: [account; 32] }]),
		}
	}

	fn latest_account(account: u8) -> VersionedLocatableAccount {
		VersionedLocatableAccount::V5 {
			location: Location::here(),
			account_id: Location::new(0, [AccountId32 { network: None, id: [account; 32] }]),
		}
	}

	fn payout(beneficiary: VersionedLocatableAccount) -> Status {
		BountyStatus::PayoutAttempted {
			curator: 1,
			beneficiary,
			payment_status: PaymentState::Attempted { id: 7 },
		}
	}

	fn bounty<AssetKind>(
		asset_kind: AssetKind,
		status: Status,
	) -> Bounty<AccountId, Balance, AssetKind, sp_core::H256, u64, VersionedLocatableAccount> {
		Bounty { asset_kind, value: 100, metadata: [1; 32].into(), status }
	}

	fn child_bounty(
		parent_bounty: u32,
		status: Status,
	) -> ChildBounty<AccountId, Balance, sp_core::H256, u64, VersionedLocatableAccount> {
		ChildBounty { parent_bounty, value: 10, metadata: [2; 32].into(), status }
	}

	/// Inserts a bounty, with an asset kind of any version, as it was stored before the migration.
	fn insert_bounty(index: u32, bounty: impl Encode) {
		unhashed::put(&Bounties::<Test>::hashed_key_for(index), &bounty);
	}

	/// Fills storage with bounties covering every case, returning a check of the expected result.
	fn setup() -> impl Fn() {
		// Both the asset kind and the beneficiary need upgrading.
		insert_bounty(0, bounty(v3_asset(1000, 1), payout(v4_account(1))));
		// Only the asset kind needs upgrading.
		insert_bounty(1, bounty(v4_asset(1000, 1), BountyStatus::Active { curator: 1 }));
		// Only the beneficiary needs upgrading.
		insert_bounty(2, bounty(latest_asset(1000, 1), payout(v4_account(2))));
		// The asset kind can't be upgraded, so the bounty is left as it is.
		insert_bounty(3, bounty(abstract_asset(), payout(v4_account(3))));
		// Already up to date.
		insert_bounty(4, bounty(latest_asset(1000, 1), payout(latest_account(4))));

		ChildBounties::<Test>::insert(2, 0, child_bounty(2, payout(v4_account(5))));
		ChildBounties::<Test>::insert(2, 1, child_bounty(2, BountyStatus::Funded { curator: 1 }));
		ChildBounties::<Test>::insert(4, 0, child_bounty(4, payout(latest_account(6))));

		move || {
			assert_eq!(
				Bounties::<Test>::get(0),
				Some(bounty(latest_asset(1000, 1), payout(latest_account(1))))
			);
			assert_eq!(
				Bounties::<Test>::get(1),
				Some(bounty(latest_asset(1000, 1), BountyStatus::Active { curator: 1 }))
			);
			assert_eq!(
				Bounties::<Test>::get(2),
				Some(bounty(latest_asset(1000, 1), payout(latest_account(2))))
			);
			assert_eq!(
				unhashed::get_raw(&Bounties::<Test>::hashed_key_for(3)),
				Some(bounty(abstract_asset(), payout(v4_account(3))).encode())
			);
			assert_eq!(
				Bounties::<Test>::get(4),
				Some(bounty(latest_asset(1000, 1), payout(latest_account(4))))
			);
			assert_eq!(count_entries::<Bounties<Test>, _>(), 5);

			assert_eq!(
				ChildBounties::<Test>::get(2, 0),
				Some(child_bounty(2, payout(latest_account(5))))
			);
			assert_eq!(
				ChildBounties::<Test>::get(2, 1),
				Some(child_bounty(2, BountyStatus::Funded { curator: 1 }))
			);
			assert_eq!(
				ChildBounties::<Test>::get(4, 0),
				Some(child_bounty(4, payout(latest_account(6))))
			);
			assert_eq!(ChildBounties::<Test>::iter().count(), 3);
		}
	}

	#[test]
	fn upgrades_bounties_and_child_bounties() {
		new_test_ext().execute_with(|| {
			let check = setup();
			let weight = BountiesMigration::on_runtime_upgrade();
			check();
			// At least one read for each of the 8 entries, and one write for each of the 4 changed.
			let db_weight = <Test as frame_system::Config>::DbWeight::get();
			assert!(weight.all_gte(db_weight.reads_writes(8, 4)));

			// Running it again changes nothing.
			BountiesMigration::on_runtime_upgrade();
			check();
		});
	}

	#[test]
	fn empty_storage_does_nothing() {
		new_test_ext().execute_with(|| {
			let state_root = sp_io::storage::root(sp_runtime::StateVersion::V1);
			BountiesMigration::on_runtime_upgrade();
			assert_eq!(sp_io::storage::root(sp_runtime::StateVersion::V1), state_root);
		});
	}

	#[test]
	fn upgrades_locatable_accounts() {
		assert_eq!(
			VersionedLocatableAccountToLatest::upgrade(v4_account(1)),
			Ok(Upgraded::Changed(latest_account(1)))
		);
		assert_eq!(
			VersionedLocatableAccountToLatest::upgrade(latest_account(1)),
			Ok(Upgraded::Unchanged(latest_account(1)))
		);
	}

	#[cfg(feature = "try-runtime")]
	#[test]
	fn try_runtime_checks_pass() {
		new_test_ext().execute_with(|| {
			let _ = setup();
			BountiesMigration::try_on_runtime_upgrade(true).unwrap();
		});
	}

	#[cfg(feature = "try-runtime")]
	#[test]
	fn try_runtime_post_upgrade_fails_on_leftovers() {
		new_test_ext().execute_with(|| {
			let _ = setup();
			let state = BountiesMigration::pre_upgrade().unwrap();
			assert!(BountiesMigration::post_upgrade(state).is_err());
		});
	}
}

/// Tests of [`AssetTrapsStage`], with asset traps taken from Polkadot.
mod asset_traps {
	use super::*;
	use frame_support::traits::{CrateVersion, PalletInfoAccess};
	use hex_literal::hex;
	use sp_core::H256;
	use sp_runtime::traits::{BlakeTwo256, Hash};
	use stages::AssetTraps;
	use xcm::v3::{
		AssetId as V3AssetId, BodyId as V3BodyId, BodyPart as V3BodyPart,
		Fungibility as V3Fungibility, Junction as V3Junction, Location as V3Location,
		MultiAsset as V3Asset, NetworkId as V3NetworkId,
	};

	/// Stands in for the `pallet_xcm` instance holding the asset traps.
	pub struct XcmPallet;
	impl PalletInfoAccess for XcmPallet {
		fn index() -> usize {
			99
		}
		fn name() -> &'static str {
			"XcmPallet"
		}
		fn name_hash() -> [u8; 16] {
			sp_io::hashing::twox_128(Self::name().as_bytes())
		}
		fn module_name() -> &'static str {
			"pallet_xcm"
		}
		fn crate_version() -> CrateVersion {
			CrateVersion::new(1, 0, 0)
		}
	}

	const RELAY_ACCOUNT: [u8; 32] =
		hex!("b6a4eea9cde6e8ece0a6da0f19a467b7451d9a8951c95c9dc7c9c40f16339556");
	const KUSAMA_ACCOUNT: [u8; 32] =
		hex!("b8e39e87c0fec96f7d012d31a4c27b44bfb504ab359662112e4270e380c84341");

	fn v3_native_assets(amount: u128) -> xcm::v3::MultiAssets {
		vec![V3Asset::from((V3Location::here(), amount))].into()
	}

	/// An XCM v1 trap of a parachain, Polkadot trap
	/// `0xc48a34abfb48775d99e53666b3911dad9e72e8c2ed71e51dae40a3aed10b3efe`.
	fn v1_parachain_trap() -> LegacyTrap {
		LegacyTrap {
			claimer: V3Location::new(0, V3Junction::Parachain(2030)),
			assets: legacy::VersionedAssets::V1(v3_native_assets(999_612_730_602)),
		}
	}

	/// An XCM v3 trap of a parachain, Polkadot trap
	/// `0xe07e3efa2a79bbe5060c5919af00cb6e94c50c808595912d2868c5d464dbd52e`.
	fn v3_parachain_trap() -> LegacyTrap {
		LegacyTrap {
			claimer: V3Location::new(0, V3Junction::Parachain(2037)),
			assets: legacy::VersionedAssets::V3(v3_native_assets(99_988_406_760)),
		}
	}

	/// An XCM v3 trap of a relay chain account, Polkadot trap
	/// `0x4f809373513e43e8b923c21bc417e03ef7f6a2597f69a1135d036f04753c49e6`.
	fn v3_account_trap() -> LegacyTrap {
		LegacyTrap {
			claimer: V3Location::new(
				0,
				V3Junction::AccountId32 { network: Some(V3NetworkId::Polkadot), id: RELAY_ACCOUNT },
			),
			assets: legacy::VersionedAssets::V3(v3_native_assets(1_270_000_000_000)),
		}
	}

	/// An XCM v3 trap of a plurality, Kusama Asset Hub trap
	/// `0x06730dee9049e72a9ff60673e5c58f8890a51a366518b2b334d4b39d648eac00`.
	fn v3_plurality_trap() -> LegacyTrap {
		LegacyTrap {
			claimer: V3Location::new(
				1,
				(
					V3Junction::Parachain(2125),
					V3Junction::Plurality { id: V3BodyId::Index(20), part: V3BodyPart::Voice },
				),
			),
			assets: legacy::VersionedAssets::V3(
				vec![V3Asset::from((V3Location::parent(), 63_658_984u128))].into(),
			),
		}
	}

	/// An XCM v1 trap of a Kusama relay chain account, whose network encodes differently in XCM v1,
	/// Kusama trap `0x67af16f05be49fce97e2b43719f0b46473d88fdd4ff4e45de690961b96238495`.
	fn v1_account_trap() -> LegacyTrap {
		LegacyTrap {
			claimer: V3Location::new(
				0,
				V3Junction::AccountId32 { network: Some(V3NetworkId::Kusama), id: KUSAMA_ACCOUNT },
			),
			assets: legacy::VersionedAssets::V1(v3_native_assets(5_000_000_000)),
		}
	}

	/// An XCM v1 trap of a claimer that XCM v1 can't represent, so it can't be found.
	fn unencodable_v1_trap() -> LegacyTrap {
		LegacyTrap {
			claimer: V3Location::new(
				0,
				V3Junction::AccountId32 { network: Some(V3NetworkId::Westend), id: [1; 32] },
			),
			assets: legacy::VersionedAssets::V1(v3_native_assets(1)),
		}
	}

	/// A trap of an abstract asset, which the latest XCM version can't represent.
	fn abstract_trap() -> LegacyTrap {
		LegacyTrap {
			claimer: V3Location::new(0, V3Junction::Parachain(2000)),
			assets: legacy::VersionedAssets::V3(
				vec![V3Asset { id: V3AssetId::Abstract([1; 32]), fun: V3Fungibility::Fungible(1) }]
					.into(),
			),
		}
	}

	parameter_types! {
		pub TestTraps: Vec<LegacyTrap> = vec![
			v1_parachain_trap(),
			v3_parachain_trap(),
			v3_account_trap(),
			v1_account_trap(),
			unencodable_v1_trap(),
			abstract_trap(),
		];
	}

	type TrapsMigration = AssetTrapsStage<Test, XcmPallet, TestTraps>;

	fn count(hash: H256) -> u32 {
		AssetTraps::<XcmPallet>::get(hash)
	}

	fn old_hash(trap: &LegacyTrap) -> H256 {
		trap.hash().unwrap()
	}

	fn latest_hash(trap: &LegacyTrap) -> H256 {
		trap.latest_hash().unwrap()
	}

	/// Traps 2 v1 parachain traps, 1 v3 parachain trap on top of 3 existing ones in the latest
	/// version, 1 v1 account trap and 1 abstract trap. The v3 account trap isn't in storage.
	fn setup() -> impl Fn() {
		AssetTraps::<XcmPallet>::insert(old_hash(&v1_parachain_trap()), 2);
		AssetTraps::<XcmPallet>::insert(old_hash(&v3_parachain_trap()), 1);
		AssetTraps::<XcmPallet>::insert(latest_hash(&v3_parachain_trap()), 3);
		AssetTraps::<XcmPallet>::insert(old_hash(&v1_account_trap()), 1);
		AssetTraps::<XcmPallet>::insert(old_hash(&abstract_trap()), 1);

		|| {
			assert_eq!(count(old_hash(&v1_parachain_trap())), 0);
			assert_eq!(count(latest_hash(&v1_parachain_trap())), 2);
			assert_eq!(count(old_hash(&v3_parachain_trap())), 0);
			assert_eq!(count(latest_hash(&v3_parachain_trap())), 4);
			assert_eq!(count(old_hash(&v3_account_trap())), 0);
			assert_eq!(count(latest_hash(&v3_account_trap())), 0);
			assert_eq!(count(old_hash(&v1_account_trap())), 0);
			assert_eq!(count(latest_hash(&v1_account_trap())), 1);
			// Left as it is, as it can't be upgraded.
			assert_eq!(count(old_hash(&abstract_trap())), 1);
			assert_eq!(AssetTraps::<XcmPallet>::iter().count(), 4);
		}
	}

	#[test]
	fn legacy_traps_have_the_keys_on_chain() {
		let cases = [
			(
				v1_parachain_trap(),
				&hex!("000100b91f01040000000007eacc8fbde8")[..],
				hex!("c48a34abfb48775d99e53666b3911dad9e72e8c2ed71e51dae40a3aed10b3efe"),
			),
			(
				v3_parachain_trap(),
				&hex!("000100d51f03040000000007e801c64717")[..],
				hex!("e07e3efa2a79bbe5060c5919af00cb6e94c50c808595912d2868c5d464dbd52e"),
			),
			(
				v3_account_trap(),
				&hex!(
					"0001010102b6a4eea9cde6e8ece0a6da0f19a467b7451d9a8951c95c9dc7c9c40f163395560304"
					"000000000b001ce6b12701"
				)[..],
				hex!("4f809373513e43e8b923c21bc417e03ef7f6a2597f69a1135d036f04753c49e6"),
			),
			(
				v3_plurality_trap(),
				&hex!("010200352108025000030400010000a26f2d0f")[..],
				hex!("06730dee9049e72a9ff60673e5c58f8890a51a366518b2b334d4b39d648eac00"),
			),
			(
				v1_account_trap(),
				&hex!(
					"00010103b8e39e87c0fec96f7d012d31a4c27b44bfb504ab359662112e4270e380c84341010400"
					"0000000700f2052a01"
				)[..],
				hex!("67af16f05be49fce97e2b43719f0b46473d88fdd4ff4e45de690961b96238495"),
			),
		];
		for (trap, preimage, hash) in cases {
			assert_eq!(trap.preimage().unwrap(), preimage);
			assert_eq!(trap.hash(), Some(H256(hash)));
		}
		assert_eq!(unencodable_v1_trap().hash(), None);
	}

	#[test]
	fn latest_hash_is_the_key_pallet_xcm_claims_from() {
		// As `pallet_xcm::Pallet::claim_assets` hashes a claim of these assets by this origin.
		let claim_hash = |origin: Location, asset: Location, amount: u128| {
			let assets: Assets = vec![Asset::from((asset, amount))].into();
			BlakeTwo256::hash_of(&(origin, xcm::VersionedAssets::from(assets)))
		};
		assert_eq!(
			v1_parachain_trap().latest_hash(),
			Some(claim_hash(
				Location::new(0, [Parachain(2030)]),
				Location::here(),
				999_612_730_602
			))
		);
		assert_eq!(
			v3_parachain_trap().latest_hash(),
			Some(claim_hash(Location::new(0, [Parachain(2037)]), Location::here(), 99_988_406_760))
		);
		let account = AccountId32 { network: Some(NetworkId::Polkadot), id: RELAY_ACCOUNT };
		assert_eq!(
			v3_account_trap().latest_hash(),
			Some(claim_hash(Location::new(0, [account]), Location::here(), 1_270_000_000_000))
		);
		let plurality = Plurality { id: BodyId::Index(20), part: BodyPart::Voice };
		assert_eq!(
			v3_plurality_trap().latest_hash(),
			Some(claim_hash(
				Location::new(1, [Parachain(2125), plurality]),
				Location::parent(),
				63_658_984
			))
		);
		// Accounts of the Kusama relay chain are claimed with their network, as converted from a
		// signed origin by `SignedToAccountId32<_, _, ThisNetwork>`.
		let account = AccountId32 { network: Some(NetworkId::Kusama), id: KUSAMA_ACCOUNT };
		assert_eq!(
			v1_account_trap().latest_hash(),
			Some(claim_hash(Location::new(0, [account]), Location::here(), 5_000_000_000))
		);
		assert_eq!(abstract_trap().latest_hash(), None);
	}

	#[test]
	fn moves_traps_to_their_latest_keys() {
		new_test_ext().execute_with(|| {
			let check = setup();
			let weight = TrapsMigration::on_runtime_upgrade();
			check();
			// One read per listed trap, and one read and two writes per trap moved.
			let db_weight = <Test as frame_system::Config>::DbWeight::get();
			assert_eq!(weight, db_weight.reads_writes(6 + 3, 3 * 2));

			// Running it again changes nothing.
			TrapsMigration::on_runtime_upgrade();
			check();
		});
	}

	#[cfg(feature = "try-runtime")]
	#[test]
	fn try_runtime_checks_pass() {
		new_test_ext().execute_with(|| {
			let _ = setup();
			let state = TrapsMigration::pre_upgrade().unwrap();
			TrapsMigration::on_runtime_upgrade();
			TrapsMigration::post_upgrade(state).unwrap();
		});
	}

	#[cfg(feature = "try-runtime")]
	#[test]
	fn try_runtime_post_upgrade_fails_on_leftovers() {
		new_test_ext().execute_with(|| {
			let _ = setup();
			let state = TrapsMigration::pre_upgrade().unwrap();
			assert!(TrapsMigration::post_upgrade(state).is_err());
		});
	}
}
