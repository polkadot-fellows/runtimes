// Copyright (C) Polkadot Fellows.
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
//! The legacy XCM asset traps of this chain, for `pallet_rc2_migrator::Config::LegacyAssetTraps`:
//! the 295 keys `XcmPallet::AssetTraps` held on 2026-12-21. Each holds only the native token.
//!
//! `pallet-xcm` keeps only the hash of each of these traps, so this list is what lets the
//! migrator pay them on Asset Hub without anybody handing them over. The traps `pallet-xcm` made
//! since it holds trapped assets in an account need no list: it keeps their claimer and amount.
//!
//! Each entry is what the `AssetsTrapped` event of a trap reported: the claimer and the assets
//! that the key is the hash of. They come from the per-trap list attached to
//! <https://github.com/paritytech/polkadot-sdk/issues/13796#issuecomment-6836158310>.
//!
//! TODO(ahm-v2): bring it up to date once the upgrade to polkadot-sdk stable2612 is enacted.
//! Until then `pallet-xcm` still adds to `AssetTraps`, and a trap made after this list was is
//! not paid. From then on it adds nothing, so the list is complete for good. The snapshot tests
//! log the traps a snapshot holds that are missing here.

use alloc::vec::Vec;
use hex_literal::hex;
use pallet_rc2_migrator::AssetTrap;
use xcm::latest::prelude::*;

/// Every trap of the tables below.
pub fn legacy() -> Vec<AssetTrap> {
	let parachains = PARACHAIN_TRAPS
		.iter()
		.map(|(id, version, amount)| (Location::new(0, [Parachain(*id)]), *version, *amount));
	let accounts = ACCOUNT_TRAPS.iter().map(|(id, version, amount)| {
		let account = AccountId32 { network: Some(NetworkId::Kusama), id: *id };
		(Location::new(0, [account]), *version, *amount)
	});
	parachains
		.chain(accounts)
		.chain(other_traps())
		// every version in the tables is one this can write, which a test checks
		.filter_map(|(claimer, version, amount)| AssetTrap::native(claimer, version, amount))
		.collect()
}

/// The traps a parachain claims: its ID, the XCM version the assets were trapped under, and the
/// amount one trap holds.
#[rustfmt::skip]
const PARACHAIN_TRAPS: &[(u32, u32, u128)] = &[
	(1000, 1, 99_955_165_280),
	(1000, 1, 999_893_333_340),
	(1000, 4, 1_000_000),
	(2000, 1, 1),
	(2000, 1, 500),
	(2000, 1, 500_000),
	(2000, 1, 5_000_000),
	(2000, 1, 28_020_452),
	(2000, 1, 28_287_412),
	(2000, 1, 28_386_718),
	(2000, 1, 28_445_385),
	(2000, 1, 28_498_958),
	(2000, 1, 28_588_318),
	(2000, 1, 40_000_000),
	(2000, 1, 40_588_002),
	(2000, 1, 43_591_246),
	(2000, 1, 82_500_000),
	(2000, 1, 256_666_667),
	(2000, 1, 9_893_333_340),
	(2000, 1, 999_955_165_280),
	(2000, 3, 1),
	(2000, 4, 1),
	(2000, 4, 3_333_330),
	(2000, 4, 100_229_171),
	(2000, 4, 117_060_927),
	(2000, 4, 821_227_260),
	(2000, 4, 825_634_960),
	(2000, 5, 3_333_330),
	(2001, 1, 1_386_666_705),
	(2001, 1, 5_786_666_805),
	(2001, 1, 6_075_769_623),
	(2001, 1, 99_893_333_340),
	(2001, 1, 999_786_666_680),
	(2001, 1, 999_920_000_005),
	(2001, 3, 1_076_709_199),
	(2001, 3, 6_801_764_435),
	(2001, 3, 6_802_061_535),
	(2001, 3, 6_945_970_864),
	(2001, 3, 10_443_399_969),
	(2001, 3, 13_806_313_599),
	(2001, 3, 13_806_313_600),
	(2001, 3, 13_940_829_074),
	(2001, 3, 16_801_764_435),
	(2001, 4, 132_837_325),
	(2004, 1, 99_593_132_020),
	(2004, 1, 99_893_333_340),
	(2007, 1, 99_955_165_280),
	(2007, 1, 999_974_475_741),
	(2007, 3, 50_000_000),
	(2007, 5, 3_333_330),
	(2011, 4, 50_000),
	(2011, 4, 3_333_330),
	(2011, 4, 998_847_222_001),
	(2011, 4, 998_848_078_682),
	(2015, 1, 99_955_165_280),
	(2016, 1, 99_989_924_110),
	(2023, 1, 36),
	(2023, 1, 40),
	(2023, 1, 41),
	(2023, 1, 42),
	(2023, 1, 72_060),
	(2023, 1, 74_632),
	(2023, 1, 77_204),
	(2023, 1, 79_776),
	(2023, 1, 1_314_897),
	(2023, 1, 1_452_729),
	(2023, 1, 1_453_098),
	(2023, 1, 1_473_274),
	(2023, 1, 1_486_431),
	(2023, 1, 1_493_131),
	(2023, 1, 1_521_971),
	(2023, 1, 1_527_981),
	(2023, 1, 1_536_914),
	(2023, 1, 1_542_328),
	(2023, 1, 1_543_981),
	(2023, 1, 1_545_634),
	(2023, 1, 3_834_079),
	(2023, 1, 3_834_080),
	(2023, 1, 5_018_429),
	(2023, 1, 5_018_430),
	(2023, 1, 5_194_964),
	(2023, 1, 5_194_965),
	(2023, 1, 5_308_025),
	(2023, 1, 5_308_026),
	(2023, 1, 5_399_511),
	(2023, 1, 5_400_437),
	(2023, 1, 5_401_364),
	(2023, 1, 5_402_291),
	(2023, 1, 5_403_218),
	(2023, 1, 5_404_145),
	(2023, 1, 5_405_072),
	(2023, 1, 5_422_682),
	(2023, 1, 5_424_536),
	(2023, 1, 5_425_580),
	(2023, 1, 5_426_390),
	(2023, 1, 5_427_549),
	(2023, 1, 5_428_244),
	(2023, 1, 5_429_519),
	(2023, 1, 5_430_097),
	(2023, 1, 5_431_489),
	(2023, 1, 5_431_951),
	(2023, 1, 5_433_111),
	(2023, 1, 5_433_458),
	(2023, 1, 5_433_805),
	(2023, 1, 5_435_003),
	(2023, 1, 5_435_428),
	(2023, 1, 5_435_776),
	(2023, 1, 5_437_398),
	(2023, 1, 5_437_976),
	(2023, 1, 5_437_977),
	(2023, 1, 5_440_177),
	(2023, 1, 5_440_178),
	(2023, 1, 5_442_379),
	(2023, 1, 5_442_380),
	(2023, 1, 5_443_538),
	(2023, 1, 5_444_580),
	(2023, 1, 5_444_581),
	(2023, 1, 5_445_856),
	(2023, 1, 5_448_173),
	(2023, 1, 5_450_909),
	(2023, 1, 5_613_405),
	(2023, 1, 5_613_406),
	(2023, 1, 7_974_854),
	(2023, 1, 10_707_898),
	(2023, 1, 11_115_277),
	(2023, 1, 11_376_180),
	(2023, 1, 11_584_208),
	(2023, 1, 11_585_946),
	(2023, 1, 11_587_684),
	(2023, 1, 12_080_887),
	(2023, 1, 29_647_725),
	(2023, 1, 29_914_152),
	(2023, 1, 47_082_619),
	(2023, 1, 47_088_721),
	(2023, 1, 47_145_185),
	(2023, 1, 47_145_186),
	(2023, 1, 47_231_504),
	(2023, 1, 47_259_774),
	(2023, 1, 47_428_200),
	(2023, 1, 50_184_275),
	(2023, 1, 51_038_021),
	(2023, 1, 56_134_045),
	(2023, 1, 80_109_498),
	(2023, 1, 103_232_169),
	(2023, 1, 103_854_076),
	(2023, 1, 107_149_881),
	(2023, 1, 107_772_000),
	(2023, 1, 109_658_948),
	(2023, 1, 110_115_437),
	(2023, 1, 110_191_190),
	(2023, 1, 110_761_381),
	(2023, 1, 111_145_480),
	(2023, 1, 112_263_293),
	(2023, 1, 112_273_967),
	(2023, 1, 112_305_990),
	(2023, 1, 112_316_664),
	(2023, 1, 112_327_338),
	(2023, 1, 112_338_012),
	(2023, 1, 112_348_686),
	(2023, 1, 112_359_361),
	(2023, 1, 114_227_076),
	(2023, 1, 114_285_796),
	(2023, 1, 116_436_029),
	(2023, 1, 117_876_633),
	(2023, 1, 117_899_297),
	(2023, 1, 119_308_042),
	(2023, 1, 119_324_427),
	(2023, 1, 122_131_864),
	(2023, 1, 122_308_400),
	(2023, 1, 122_421_460),
	(2023, 1, 122_545_387),
	(2023, 1, 122_547_241),
	(2023, 1, 122_726_841),
	(2023, 1, 124_196_808),
	(2023, 1, 145_955_635),
	(2023, 1, 164_196_054),
	(2023, 1, 509_004_325),
	(2023, 1, 552_676_867),
	(2023, 1, 557_303_805),
	(2023, 1, 557_426_441),
	(2023, 1, 2_123_967_112),
	(2023, 1, 2_132_664_530),
	(2023, 1, 100_000_000_000),
	(2023, 3, 164_463_168),
	(2023, 3, 184_225_512),
	(2023, 3, 190_168_117),
	(2023, 3, 191_695_868),
	(2023, 3, 193_525_992),
	(2023, 3, 250_091_202),
	(2023, 3, 261_632_711),
	(2023, 3, 601_314_389),
	(2023, 3, 602_842_667),
	(2023, 3, 644_785_246),
	(2023, 3, 2_212_034_652),
	(2023, 3, 2_223_129_936),
	(2023, 5, 999_904_874_665),
	(2023, 5, 999_924_346_864),
	(2024, 1, 154_417_424),
	(2024, 1, 999_802_965_570),
	(2024, 3, 1_000_000_000),
	(2048, 1, 999_221_367_743),
	(2048, 1, 999_296_878_247),
	(2048, 1, 999_593_132_020),
	(2048, 1, 999_955_165_279),
	(2084, 1, 998_892_174_513),
	(2084, 1, 999_834_059_328),
	(2085, 1, 8_741_976_723),
	(2085, 3, 3_786_182_271),
	(2085, 3, 3_805_565_237),
	(2085, 3, 46_936_414_521),
	(2087, 1, 50_000_000),
	(2087, 1, 150_000_000),
	(2087, 1, 200_000_000),
	(2087, 1, 999_858_306_863),
	(2087, 1, 999_928_057_919),
	(2087, 1, 5_299_800_681_587),
	(2087, 1, 5_999_800_681_587),
	(2087, 1, 5_999_955_165_279),
	(2087, 3, 1),
	(2087, 3, 25_000_000),
	(2087, 3, 8_832_399_136),
	(2087, 4, 25_000_000),
	(2090, 1, 202_044_380),
	(2090, 1, 99_834_059_328),
	(2090, 1, 99_893_333_340),
	(2090, 1, 999_893_333_340),
	(2090, 3, 50_000_000),
	(2090, 4, 3_333_330),
	(2090, 4, 37_060_927),
	(2090, 4, 87_060_927),
	(2090, 4, 97_060_927),
	(2090, 4, 117_060_927),
	(2090, 4, 184_473_508),
	(2090, 4, 829_975_837),
	(2090, 5, 1_000_000),
	(2090, 5, 823_430_308),
	(2090, 5, 923_430_308),
	(2092, 1, 1),
	(2092, 1, 250_000_000),
	(2092, 3, 999_943_465_220),
	(2092, 3, 999_949_664_010),
	(2096, 1, 999_993_786_201),
	(2105, 1, 99_955_165_280),
	(2105, 1, 99_993_786_203),
	(2105, 1, 998_393_025_063),
	(2105, 1, 999_955_165_280),
	(2121, 1, 999_800_681_587),
	(2222, 1, 999_993_691_296),
	(2225, 1, 499_955_165_280),
	(2229, 1, 998_393_025_063),
	(2258, 1, 499_593_132_020),
	(2281, 4, 39_224_255),
	(3339, 5, 3_333_330),
	(3339, 5, 300_000_000),
	(3339, 5, 823_430_308),
	(3375, 4, 999_687_301_868),
];

/// The traps an account of this chain claims: its ID, the XCM version the assets were trapped
/// under, and the amount one trap holds.
#[rustfmt::skip]
const ACCOUNT_TRAPS: &[([u8; 32], u32, u128)] = &[
	(hex!("02435f9f2e5ba1342b54d8a6e43e0a479b6a95b0e2dc5b1637aea3f6fe088e6f"), 3, 97_561_394_710),
	(hex!("02435f9f2e5ba1342b54d8a6e43e0a479b6a95b0e2dc5b1637aea3f6fe088e6f"), 3, 1_287_470_232_408),
	(hex!("1aff3f49ef9f6f72b375a7b1a299100741de133e297ccc958fe0d2fe44691e2b"), 3, 9_238_000_000),
	(hex!("1aff3f49ef9f6f72b375a7b1a299100741de133e297ccc958fe0d2fe44691e2b"), 3, 38_211_000_000),
	(hex!("1aff3f49ef9f6f72b375a7b1a299100741de133e297ccc958fe0d2fe44691e2b"), 3, 167_365_709_440),
	(hex!("220d370f92ff76b8c7d22bdd83ff4cc479a7e0b031ce3e6ce7034c51b70f4c1b"), 3, 116_000_000_000),
	(hex!("323e44b3a95539502e1fadddf996495c2a76959c97ec1e107e92d72514354d28"), 3, 147_018_000_000),
	(hex!("40555da243fd503afad1083c49c18e8557dc20cdce5dff66869c53152da53153"), 3, 122_750_000_000),
	(hex!("5442cc8de7c8ae04be5cafaef89a2d5efa1bbc4ce4f1143cdaf0cf3d2cc28018"), 3, 100_000_000_000),
	(hex!("805a23a90ecc14841b004f890f111fc08a9c8d5d86263ca33613dfbfaaf61e11"), 3, 628_000_000),
	(hex!("805a23a90ecc14841b004f890f111fc08a9c8d5d86263ca33613dfbfaaf61e11"), 3, 1_082_874_000_000),
	(hex!("962ce1f52c8b4e0cd11d5a08b05941b0bb55d3e9587ac834d38b37dfebc77a7d"), 5, 3_333_330),
	(hex!("98e883d34a9de9f1692351c02c390eea41260042fac9e489f2a2f1584796ad04"), 3, 8_365_709_440),
	(hex!("9ed5799895827bc6fee6f54aad19e565eaa9f2ea8b4875f9d7bd6251dc9b367e"), 3, 9_211_000_000),
	(hex!("a496411be17687fb5fa9f6de5ac150f7c4ba241ecf3f37c32498135012fec247"), 3, 458_365_709_440),
	(hex!("a85c3ffd2a6ee23ef3262ea491d924404aba5b534c3ab961c76598079222cd67"), 3, 670_000_000_000),
	(hex!("a85c3ffd2a6ee23ef3262ea491d924404aba5b534c3ab961c76598079222cd67"), 3, 1_090_000_000_000),
	(hex!("a8f2eeee9bc6f55ff5978749e8f656b0c2390736f31899b942cf51304b17cd09"), 3, 186_727_784_710),
	(hex!("ae40ba3b478701d60b8e5cbe2c86d1fe2791bca9643a889a4c315bd68db2ea01"), 3, 1_100_000_000),
	(hex!("ae40ba3b478701d60b8e5cbe2c86d1fe2791bca9643a889a4c315bd68db2ea01"), 3, 1_600_000_000),
	(hex!("b8e39e87c0fec96f7d012d31a4c27b44bfb504ab359662112e4270e380c84341"), 1, 123_456_789),
	(hex!("b8e39e87c0fec96f7d012d31a4c27b44bfb504ab359662112e4270e380c84341"), 1, 1_000_000_001),
	(hex!("b8e39e87c0fec96f7d012d31a4c27b44bfb504ab359662112e4270e380c84341"), 1, 5_000_000_000),
	(hex!("c677a0a585895aea9726f7c390a14b4dd148cd168a1f967d1dcec8c7c0d48c5c"), 3, 430_119_766_667),
	(hex!("cace42531af9f52edfc06bb216706a094cbad3c393fac3d905c37d4b792f3b4c"), 3, 17_620_612_636),
	(hex!("dced24aa1a84ca93bd1c3d4c5c3f35a32db88a86f5eedb87507c9c601b9a2a05"), 3, 139_409_043_197),
	(hex!("de3b9cdbd080304ae773c3a15643238988fba980fe607a00f6ccbea0af2c7c2d"), 3, 467_686_864_752),
	(hex!("de865451e7012f13f3e2dcb4b67a36993ee76922cbf97303795174c8f7347742"), 3, 319_766_667),
	(hex!("de865451e7012f13f3e2dcb4b67a36993ee76922cbf97303795174c8f7347742"), 3, 8_119_766_667),
	(hex!("e01ae25d93bf2be3421f0048cdf569150224a7108d664723eee41199419df64e"), 3, 1_121_955_683_580),
	(hex!("f27ef30064e9156ed8875c8063c3aad33be57c8c3350aa1989eeb4c8943d1538"), 3, 1_184_119_766_667),
];

/// The traps a location inside a parachain claims: the claimer, the XCM version the assets were
/// trapped under, and the amount one trap holds.
fn other_traps() -> Vec<(Location, u32, u128)> {
	alloc::vec![
		(
			Location::new(
				0,
				[Parachain(2281), Plurality { id: BodyId::Index(1), part: BodyPart::Voice }]
			),
			4,
			452_798
		),
		(
			Location::new(
				0,
				[Parachain(2281), Plurality { id: BodyId::Index(1), part: BodyPart::Voice }]
			),
			4,
			1_371_156
		),
		(
			Location::new(
				0,
				[Parachain(2281), Plurality { id: BodyId::Index(1), part: BodyPart::Voice }]
			),
			4,
			999_849_325_480
		),
		(
			Location::new(
				0,
				[Parachain(2281), Plurality { id: BodyId::Index(3), part: BodyPart::Voice }]
			),
			4,
			717_635
		),
		(
			Location::new(
				0,
				[Parachain(2281), Plurality { id: BodyId::Index(3), part: BodyPart::Voice }]
			),
			4,
			166_452_831
		),
		(
			Location::new(
				0,
				[Parachain(2281), Plurality { id: BodyId::Index(3), part: BodyPart::Voice }]
			),
			4,
			205_498_533
		),
		(
			Location::new(
				0,
				[Parachain(2281), Plurality { id: BodyId::Index(3), part: BodyPart::Voice }]
			),
			4,
			206_180_136
		),
		(
			Location::new(
				0,
				[Parachain(2281), Plurality { id: BodyId::Index(3), part: BodyPart::Voice }]
			),
			4,
			374_844_835
		),
	]
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::{ahm_v2::AhParaId, Rc2Migrator, Runtime, RuntimeOrigin, XcmPallet};
	use codec::Decode;
	use frame_support::{assert_ok, traits::OnInitialize};
	use pallet_rc2_migrator::{AssetTraps, MigrationStage, RcMigratedBalance, RcMigrationStage};
	use polkadot_primitives::Id as ParaId;
	use runtime_parachains::{configuration, dmp};
	use sp_io::hashing::blake2_256;
	use xcm::VersionedXcm;

	/// The migrator pays a trap only if it has a key, holds the native token alone, and its
	/// claimer has a location on Asset Hub.
	#[test]
	fn every_listed_trap_can_be_paid() {
		let listed = legacy();
		assert_eq!(
			listed.len(),
			PARACHAIN_TRAPS.len() + ACCOUNT_TRAPS.len() + other_traps().len(),
			"a trap is in a version that cannot be written"
		);
		for trap in listed {
			assert!(trap.hash().is_some(), "{trap:?}");
			assert!(trap.native_amount().is_some(), "{trap:?}");
			assert!(trap.ah_beneficiary(AhParaId::get()).is_some(), "{trap:?}");
		}
	}

	/// The keys worked out here are the ones the chain held the traps under.
	#[test]
	fn the_listed_traps_have_the_keys_the_chain_holds_them_under() {
		let mut keys: Vec<_> = legacy()
			.iter()
			.map(|trap| trap.hash().expect("every listed trap has a key"))
			.collect();
		keys.sort();
		keys.dedup();
		assert_eq!(keys.len(), 295, "no trap is listed twice");

		// the hash of the keys `XcmPallet::AssetTraps` held, in order
		let keys: Vec<u8> = keys.iter().flat_map(|key| key.0).collect();
		assert_eq!(
			blake2_256(&keys),
			hex!("541a9f9d05df77110a90028524b3cc201e031544b67adc4eaa9f88846840de38")
		);
	}

	/// The migrator pays every listed trap `pallet-xcm` holds, with nobody handing anything
	/// over.
	#[test]
	fn the_migrator_pays_every_listed_trap_on_its_own() {
		sp_io::TestExternalities::default().execute_with(|| {
			// GIVEN a relay chain that can send to Asset Hub.
			assert_ok!(XcmPallet::force_default_xcm_version(
				RuntimeOrigin::root(),
				Some(XCM_VERSION)
			));
			configuration::ActiveConfig::<Runtime>::mutate(|config| {
				config.max_downward_message_size = 51_200;
			});
			dmp::Pallet::<Runtime>::make_parachain_reachable(AhParaId::get());

			// GIVEN `pallet-xcm` holds every listed trap, once, and nothing else.
			let listed = legacy();
			let mut owed = 0u128;
			for trap in &listed {
				AssetTraps::insert(trap.hash().expect("every listed trap has a key"), 1);
				owed += trap.native_amount().expect("every listed trap holds the native token");
			}

			// WHEN the payout stage runs to its end.
			RcMigrationStage::<Runtime>::put(MigrationStage::PayAssetTraps { next: 0 });
			let mut block = 0;
			while let MigrationStage::PayAssetTraps { .. } = RcMigrationStage::<Runtime>::get() {
				block += 1;
				assert!(block < 20, "the stage does not end");
				Rc2Migrator::on_initialize(block);
			}

			// THEN `pallet-xcm` holds none, and the machine went on without the manager.
			assert_eq!(AssetTraps::iter().count(), 0);
			assert_eq!(RcMigrationStage::<Runtime>::get(), MigrationStage::Sweep);

			// THEN what the traps held is booked as paid, and is what Asset Hub is sent.
			assert_eq!(RcMigratedBalance::<Runtime>::get().ah_asset_traps, owed);
			let mut sent = 0u128;
			let messages = dmp::Pallet::<Runtime>::dmq_contents_do_not_call_in_consensus(
				ParaId::from(AhParaId::get()),
			);
			for message in messages {
				let message = VersionedXcm::<()>::decode(&mut &message.msg[..]).expect("an XCM");
				let Xcm(instructions) = message.try_into().expect("in a version this chain reads");
				for instruction in instructions {
					if let ReceiveTeleportedAsset(assets) = instruction {
						let [Asset { fun: Fungible(amount), .. }] = assets.inner().as_slice()
						else {
							panic!("a teleport of one fungible asset");
						};
						sent += amount;
					}
				}
			}
			assert_eq!(sent, owed);
		});
	}
}
