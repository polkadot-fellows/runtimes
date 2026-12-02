// Generated from the asset traps and `AssetsTrapped` events on chain. Do not edit.

//! The asset traps created before XCM v4, for `xcm_storage_migration::AssetTrapsStage`.

use alloc::{vec, vec::Vec};
use hex_literal::hex;
use xcm::v3::{Junction::*, Junctions::*, Location, NetworkId};
use xcm_storage_migration::LegacyTrap;

/// The 254 asset traps created before XCM v4 (11205 times assets were trapped).
pub struct LegacyAssetTraps;
impl frame_support::traits::Get<Vec<LegacyTrap>> for LegacyAssetTraps {
	fn get() -> Vec<LegacyTrap> {
		legacy_asset_traps()
	}
}

fn legacy_asset_traps() -> Vec<LegacyTrap> {
	vec![
		// 0x0094fbc66020a22b69c461d0fef5414cc9bfe5ee6576a5548272f15ae8bbd875, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2087))),
			vec![(Location::new(0, Here), 8832399136)],
		),
		// 0x02322a695bbb46fc8ba288f02cebaef829e61c3c4ee3483e302ec10390f5dc80, trapped 8 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 11585946)],
		),
		// 0x04cbedcbf9e300ad686703e448b78d125fdb37faa201f3a237e277b5b7c39dd1, trapped 77 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 28020452)],
		),
		// 0x058580e06ba7496818706031f0ba3a3ec91752a92dc46c4cd8010459d4f258f8, trapped 14 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 119308042)],
		),
		// 0x059ad0c4321afe33a0cbd76be03e1e803c0a51662716a7924587d095e611110c, trapped 8 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 11584208)],
		),
		// 0x05f690c6a0822b2d077dc5419ca00cbe0e9f9b2b996ff7eae47226d11cca833c, trapped 3 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 119324427)],
		),
		// 0x06f8858574b12eb50f784f6eb3f7e65b2df742b7524a98088cafc21b55570178, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2105))),
			vec![(Location::new(0, Here), 998393025063)],
		),
		// 0x09791c2d86fa1091dd9b78d2fec47970c9c03e707a646424fde94f46662db445, trapped 10 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 164463168)],
		),
		// 0x09dc867df6357e39e423ea48c8893e45953ad6a579bf80548ae0bf1498ca0301, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 110761381)],
		),
		// 0x09e05e7a9b5830354b0a95c9a2a5d8e20206b36eb5d0d5f5a846540d735c1600, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 9893333340)],
		),
		// 0x0aa22ae9fdc1941d33ae298000bd992393c5ad3e60badd9558679de7a9f433e8, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2087))),
			vec![(Location::new(0, Here), 5999955165279)],
		),
		// 0x0b09de081b134d6cba40e7fd5d104b4442730dc647375b690ffa93189b14d2da, trapped 4 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 112316664)],
		),
		// 0x0b206bdf206785228643ac670c4c1f788408583e24918f47f94bfa47a57968ee, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5422682)],
		),
		// 0x0b3052a0c2d9e4a8d1a6d19e61506e67d2f6294ea0da2805da7af747cc2bdb79, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5424536)],
		),
		// 0x0cdd6061525145a2a1e491bd860c1f843a3e61146569d65ad30ecc9eb2466ff9, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 500)],
		),
		// 0x0db96c205558d664dd0d74d7681a8b38f839e0d51f96d3fedd4a18dddec83f2a, trapped 3 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5425580)],
		),
		// 0x1153e43fbe63a197e103276e9973fd0f4a430871b8954fced9c5926ec57e16eb, trapped 67 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 112348686)],
		),
		// 0x1181261a99886a781ec94d36caae25562c21b60f3b8660e1442cda843f44890d, trapped 20 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 1473274)],
		),
		// 0x12bd63c3aa802b1f96ec834b153297b78156276d25029c075e1aceaab1cf441b, trapped 76 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5435428)],
		),
		// 0x14ec0e6910105f3ec80efc23a7627c97ad07f00fc7263126a7c91fdbeed2baa7, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 999955165280)],
		),
		// 0x14f734c75f09d2360d0a162928900fad64e30323995f1251f648063242f2739a, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2048))),
			vec![(Location::new(0, Here), 999955165279)],
		),
		// 0x16f3f24bdd9b054e7824db72f1ce42e5f5f6ff90faa5e696cb558bf525d12187, trapped 8 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5442379)],
		),
		// 0x170a679fe88ef01b0402d5a9deb68a579d743ca418fe3585b90af7c803de64ce, trapped 22 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5435003)],
		),
		// 0x182816e40e388bf3311e068964aff0bc205dd6a6cbd19e1350c87879f3f9eb10, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2092))),
			vec![(Location::new(0, Here), 999949664010)],
		),
		// 0x18665377ac7c8cf392c351766f9901e96c0f2a6fa4439083c2a585b277f7d569, trapped 78 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5404145)],
		),
		// 0x194e60a96560aa953e9f3ead7e864a907056f18afb540e51ea5381f364e159e4, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2225))),
			vec![(Location::new(0, Here), 499955165280)],
		),
		// 0x19d6eee233619bb1168fcebee1d51d03a33a84d72ee3377909526e37465f62f5, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5431951)],
		),
		// 0x19de155c6c82bc4c51cd562c07bc9fb0ce1d595cb2edee4d97519ac1087c84ca, trapped 83 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5308025)],
		),
		// 0x1c9cc9fb2231e3839172bde5796cd3572b5cba75e596a80d5aeedbdf6be607f1, trapped 395 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 1452729)],
		),
		// 0x1cb705562173bf841a3bcf96d95582aa5286e86557723514f1b9e670c8570ad2, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2001))),
			vec![(Location::new(0, Here), 999786666680)],
		),
		// 0x1d2a2461a71fe5e8c944f6806d322651ecd7ed1cb6d3f3d0ebce2f30c337cfea, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2001))),
			vec![(Location::new(0, Here), 1076709199)],
		),
		// 0x1d4e9dea1199dd7db3ffcd9272cb71b7260317f9dfa585950b0b67c3c1ef7b66, trapped 10 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 40588002)],
		),
		// 0x1d9fb5d728e4c5a04b990fd811c805801d2a9432256e3e5ce7f6968df8b5646d, trapped 8 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5450909)],
		),
		// 0x1fc78a3484d6266ec08247bae856f89cef696a60540e0d81db489183e13582fc, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 1)],
		),
		// 0x20ab1fe2ba91c6744a9fb3c3ace1abe9c6d88953c470fa3381e62a2b55eb3047, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2007))),
			vec![(Location::new(0, Here), 99955165280)],
		),
		// 0x249588a939e9da4e733ee296e55b0f5a45dd35d52f3b0efc69b8c30eeba0cc97, trapped 4 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2090))),
			vec![(Location::new(0, Here), 99834059328)],
		),
		// 0x24cbd68aecddd149b7130505744d02fbaddfb4e27b6ce310701966909ffc5a61, trapped 27 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5433458)],
		),
		// 0x25a42ec0ca01eb00dbeb53492eafe4dcdbe9c7ce1dc0c7537bc691f12b4edacf, trapped 1071
		// time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 2123967112)],
		),
		// 0x26a63f6f94a1e17f7984b3c0ede466b8a426dc091936c8754e02e94a1ca8bf5b, trapped 48 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 43591246)],
		),
		// 0x26c0130e440b85c63e5826a930ac9d7d71c0b32ea42a05c2536cba4aeff5faa4, trapped 22 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2085))),
			vec![(Location::new(0, Here), 3805565237)],
		),
		// 0x27b637a45e925ba4c2bc2bdb193da0748153b65cf83e719b7a38d676c5a28a02, trapped 17 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 103232169)],
		),
		// 0x28ec9ed96d9adde42aacbdefde0309665defbb091d500cbf070e1031957f5478, trapped 79 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 191695868)],
		),
		// 0x29af957feae0172e27f7ca4973d76c5837339dbfea55e2460fe21ebe244e1eb6, trapped 70 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 184225512)],
		),
		// 0x2a57d40bdd6ddaf86441813edd6aebde5f2b0dc0779c92c7fd9b9569fcc6c77d, trapped 19 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5448173)],
		),
		// 0x2c82be175d9634f9f7b89e08796da1aed67691f59e0fb9ec9f9e457a8df99026, trapped 12 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5443538)],
		),
		// 0x2e7ac557e06615da39664eedbd5aca9d6a5d6b411ac8be9330f096e4c73563af, trapped 32 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 41)],
		),
		// 0x3004196d8bee5f2617d8cc178f1842f51185619557501cabf28c173f11e57f61, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 500000)],
		),
		// 0x301ea9a9047b7fe37863536267f50516ee59e1d1dc9d935625f284b9a0207cd6, trapped 9 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 47259774)],
		),
		// 0x3380567581092551db6107a8a33405181c2260c209838bc0b13796e2d93c85d0, trapped 4 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5427549)],
		),
		// 0x340d3c783ffdaac18208daa9fb63399fde510659436ff3467d812ea3e21ca9c0, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("1aff3f49ef9f6f72b375a7b1a299100741de133e297ccc958fe0d2fe44691e2b"),
				}),
			),
			vec![(Location::new(0, Here), 38211000000)],
		),
		// 0x3468633938aa8d0fdbb8e327282045004fad3e81f70215554b54219cc8e3499a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("de865451e7012f13f3e2dcb4b67a36993ee76922cbf97303795174c8f7347742"),
				}),
			),
			vec![(Location::new(0, Here), 319766667)],
		),
		// 0x35259859c6caa2de76c640051703552142ef3580aefd0aba928e3e1085855a3d, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2007))),
			vec![(Location::new(0, Here), 999974475741)],
		),
		// 0x36da9a388e59b956c10279089e690534f890e2d7fe1780d490381017b972239a, trapped 294 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5437398)],
		),
		// 0x37ab5703142a8c2b0e26d67b971ac622254aadabca2d7f6ca59a26e940157e86, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2092))),
			vec![(Location::new(0, Here), 999943465220)],
		),
		// 0x38ff9215e89405fd187b60e0f170ce4a7f634a9199a6dd7b07816d513290aa95, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2001))),
			vec![(Location::new(0, Here), 6802061535)],
		),
		// 0x390e1a6f75b59a54d185925efa0c4cdf602aff772d0716f2fe8e84ac1aaec804, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2001))),
			vec![(Location::new(0, Here), 99893333340)],
		),
		// 0x39df4a09294744c20106b03ab051b2fb9570015f8d6b01faa52dd1694dd7ea6d, trapped 14 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5401364)],
		),
		// 0x39e01aa6e320124e2e7b1d429d34116717a7e9a6a7b9fcbf4edf30b79b330bbf, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("02435f9f2e5ba1342b54d8a6e43e0a479b6a95b0e2dc5b1637aea3f6fe088e6f"),
				}),
			),
			vec![(Location::new(0, Here), 1287470232408)],
		),
		// 0x3cb69d49c3c0af6dc9a789fefd37e0ae4f99c40fa597d2df1aba24fe8c4aad06, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("805a23a90ecc14841b004f890f111fc08a9c8d5d86263ca33613dfbfaaf61e11"),
				}),
			),
			vec![(Location::new(0, Here), 1082874000000)],
		),
		// 0x3e123b28644744cd126195b2135ac6c3caf680275e4c1954a7958b3589971836, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 40000000)],
		),
		// 0x3e35dcbc683a73cce4bb678a76c9be6726dad8b7596f76d2924cebb925309a9a, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5426390)],
		),
		// 0x3ebe9a73aaf26b75dab1a089125a24f9727c4138f32858f2d3b103ed7c1bbb72, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 256666667)],
		),
		// 0x3f85d9337774b1b6a200410d885fe951fcf686d93860d99d458d08b67b9a1b62, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2024))),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0x430b41baacd5f89bd58bf71b8a68d4084aeac946115e386bb06d987c3f456a8e, trapped 26 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5403218)],
		),
		// 0x4423bc2ca4df522d0c131f8d00b145f1f34e1e5e0ee716b4a4b11a373b31b527, trapped 13 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 1493131)],
		),
		// 0x444cadb727ced8dca7244c0775a27a5c5e43a0360ed31c2c4b1a93f7384e8a02, trapped 19 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5442380)],
		),
		// 0x459aca0c2fe76dfeba1d48be4dee339458168f09cf0da81f1861062fcf76d128, trapped 8 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2085))),
			vec![(Location::new(0, Here), 8741976723)],
		),
		// 0x48aec4f5cbce4810c46c4846612ec954e99a678096236a26d9b40310924a27f7, trapped 5 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 28588318)],
		),
		// 0x49125c508fc4da06c06fc8afc90416a1aaa7cba12822fae05c7f42c96d4913b3, trapped 1323
		// time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5018430)],
		),
		// 0x49c0aeac41ad3922680cb876ed11fdf9677082a7877f884c87a241bf100d600a, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2087))),
			vec![(Location::new(0, Here), 5299800681587)],
		),
		// 0x4d56c01b24149a119bd0a8546605f0e259eb6b588a963f7248098976c64433dd, trapped 7 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5400437)],
		),
		// 0x4ea196cf1f56a520739d778452819cdcb0f42e2b5607dc838de2e2541d98a6d5, trapped 37 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 28386718)],
		),
		// 0x4eaeae9acb2a5ec2b2ee304a86927385ceecc5f963a40304350bee29250ecc7e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("a496411be17687fb5fa9f6de5ac150f7c4ba241ecf3f37c32498135012fec247"),
				}),
			),
			vec![(Location::new(0, Here), 458365709440)],
		),
		// 0x503066a3a1628fffc38cdac8f262a87ef76f078a56679c2b822d00cc2ab144a5, trapped 17 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 11115277)],
		),
		// 0x503c9018ed3141f8b2cb8887cf4688ec95fbefb6b7c0d41f44465d9323ecb822, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("a85c3ffd2a6ee23ef3262ea491d924404aba5b534c3ab961c76598079222cd67"),
				}),
			),
			vec![(Location::new(0, Here), 1090000000000)],
		),
		// 0x50c4d00433e8826baee6321d2a4a94397ff053da78bafc47096f0af941e96648, trapped 63 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 1486431)],
		),
		// 0x5167a2375fb6782c6a89ceeb2206a3b2ebeb5d2d2819bbdba90fe057a9e4985f, trapped 18 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 107149881)],
		),
		// 0x520de2903f5e3d5450de55a283d1351f70682ab2a534f88e80a59716687227ce, trapped 33 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 122547241)],
		),
		// 0x544d9249db7af3897b5d66962268bf66914df44088e46c805f38bbb1145b5c68, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 99593132020)],
		),
		// 0x56c8031491a81d26b20865bb014ab2ff4d188442be909fc9414e923a61d5ca2c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("e01ae25d93bf2be3421f0048cdf569150224a7108d664723eee41199419df64e"),
				}),
			),
			vec![(Location::new(0, Here), 1121955683580)],
		),
		// 0x58d743066ea534f42538eab31b8eddd456804d5007025fab0e2f2f1ec1374a43, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2001))),
			vec![(Location::new(0, Here), 10443399969)],
		),
		// 0x58fd9824e30e9a27e753dc4c2092f1696cab6160c2ca62bebd2fc4c4eec1e8cf, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2087))),
			vec![(Location::new(0, Here), 1)],
		),
		// 0x59c68298155d7365025199db6d62fbf2d32576cb691f33ee18ea929570682137, trapped 105 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2085))),
			vec![(Location::new(0, Here), 3786182271)],
		),
		// 0x5a567ad75381b43f7afb0890b4da9315bf46f0ab58b078cdb497b1bbeafa0527, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2258))),
			vec![(Location::new(0, Here), 499593132020)],
		),
		// 0x5b2a2b8424f6bb1386da23dbf36f0f79392a30cbd40d1e2c9ddc882bda68b336, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5437977)],
		),
		// 0x5b878541e55ee5a6883deac0cdb5b9b301429f557fc605d53a13d95ae964736b, trapped 6 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 1453098)],
		),
		// 0x5c017ea5e05de069474876f2a1066ce4b90ef9895d9042521a5fbb4115214f7d, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(1000))),
			vec![(Location::new(0, Here), 99955165280)],
		),
		// 0x5e5b48a13bca1c3e5ac684239c1c797d42ee1f8df3b3f7d70cc6e5b1f93f2c32, trapped 8 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 11376180)],
		),
		// 0x5e6c527b00cf5f4e185cc695eb68aa8b5052fafe46021e48d28e417a7432b859, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2001))),
			vec![(Location::new(0, Here), 16801764435)],
		),
		// 0x5ea20441d10aeb976a99782544691d9359aee78d923e0dbfc99ba28b8ee66e32, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("220d370f92ff76b8c7d22bdd83ff4cc479a7e0b031ce3e6ce7034c51b70f4c1b"),
				}),
			),
			vec![(Location::new(0, Here), 116000000000)],
		),
		// 0x608bae1d7285dd2e14a0d6f215957a5141c930ae5b2d4b76cde748ae8167aa83, trapped 9 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5444580)],
		),
		// 0x62262f542f5f888047c98895155a61690f4b0729c23397b3952d35a878e2e0bf, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("a85c3ffd2a6ee23ef3262ea491d924404aba5b534c3ab961c76598079222cd67"),
				}),
			),
			vec![(Location::new(0, Here), 670000000000)],
		),
		// 0x627ff9158f61ee759aa7156d8caad9633ed887d5ea63933f3f377a78c96e4b4f, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2121))),
			vec![(Location::new(0, Here), 999800681587)],
		),
		// 0x63a042a0f792e023000e0404e3c13d7dff57f3fae787d600c28d5c94cb1b9da6, trapped 16 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 124196808)],
		),
		// 0x64285bb6d7c2d1ab7b0635c2bfc4e3e1bdae2198cd5e549be0e6790dd4368f83, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2092))),
			vec![(Location::new(0, Here), 250000000)],
		),
		// 0x65b31c014500eaf2c7f4aa1a394937026bb08b3bf17959469d32ced19d59c9ec, trapped 56 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 109658948)],
		),
		// 0x66500d242634aad5a9c62d2e4fee751234df54842505c29d7659b797ce778c53, trapped 5 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 1314897)],
		),
		// 0x67af16f05be49fce97e2b43719f0b46473d88fdd4ff4e45de690961b96238495, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("b8e39e87c0fec96f7d012d31a4c27b44bfb504ab359662112e4270e380c84341"),
				}),
			),
			vec![(Location::new(0, Here), 5000000000)],
		),
		// 0x68186de3862f3c8ffcb549f8c35de50ac1a137e4caf5f325125610b9738c2b4b, trapped 24 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5431489)],
		),
		// 0x6895f153bb99173348abb60c00b751ce38e431165f76b13f7a27422768ef9a36, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 1536914)],
		),
		// 0x69c3df98860cc658bb2c942e646bb677deb94a0d16a9105adb39c7081ee99569, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("a8f2eeee9bc6f55ff5978749e8f656b0c2390736f31899b942cf51304b17cd09"),
				}),
			),
			vec![(Location::new(0, Here), 186727784710)],
		),
		// 0x6a70c07aedd438199ff94781090c8ebd80d84dfb402e55390a11a42052c3f882, trapped 6 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 1527981)],
		),
		// 0x6aa785dedc7d616c24614946d673492772890180effdd78c939798d447279126, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("f27ef30064e9156ed8875c8063c3aad33be57c8c3350aa1989eeb4c8943d1538"),
				}),
			),
			vec![(Location::new(0, Here), 1184119766667)],
		),
		// 0x6b7f114fae2e0ebe791459b34cd9c6eac2aac859b06526c4c3b31d125b8772a3, trapped 360 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 601314389)],
		),
		// 0x6be9d96676b2279cf3af49d85a0cc78ae70b00f80bd05fe5dcffa161710fbc36, trapped 32 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 557303805)],
		),
		// 0x6eca61b16c31d17c11db5e206300b713c70e6ce271f8b0194d0e8a61daa17d0c, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5428244)],
		),
		// 0x70380925ed43297b2ead9197c9277c7b9e84bbdc6991d8c802775244fbb20ea9, trapped 39 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 122421460)],
		),
		// 0x70b2fb7064296cd89feb7a4fbecdfe9b37da007ecf993c6a01f22a716ea5d7aa, trapped 37 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 164196054)],
		),
		// 0x716c5360f6fe0e60a86b695a4b1fb86d41947c41c4e12accecc9a717b0a4a418, trapped 107 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5018429)],
		),
		// 0x71a42738df11e363743b883a3b104305b0ede45388dd2b6f9e780564d7215901, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("323e44b3a95539502e1fadddf996495c2a76959c97ec1e107e92d72514354d28"),
				}),
			),
			vec![(Location::new(0, Here), 147018000000)],
		),
		// 0x72fa2e1ff0187a8dcec7b6f7cb67460f4882f33cc533912a145ab8b17796c6c6, trapped 3 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2024))),
			vec![(Location::new(0, Here), 154417424)],
		),
		// 0x732cfeffea8d91a53c11442887891108cb1a90abb8a51af42327e1f76760b661, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 82500000)],
		),
		// 0x74c4ad820b58db80e590174e6aa17bccd0a57a9aea1823bb476ea1a9e683d96e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("805a23a90ecc14841b004f890f111fc08a9c8d5d86263ca33613dfbfaaf61e11"),
				}),
			),
			vec![(Location::new(0, Here), 628000000)],
		),
		// 0x7510e0045224c4957bdb2d2f3ead5684112f71cfc1fef01aa1c1f3c5c86bb272, trapped 501 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 552676867)],
		),
		// 0x765f2b9120f216356bd090cfdbec60d2e6d29b814719d315004229cc27100a96, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2090))),
			vec![(Location::new(0, Here), 999893333340)],
		),
		// 0x77cb9c1637c941b761360b09c2cbb2726c1b7f23d97e0c61a29e7814f5b3e2a1, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2001))),
			vec![(Location::new(0, Here), 13806313599)],
		),
		// 0x7807d141f6d63f57fbd11a211086f153b2d1c5a90a2d69a3941e887ed1be0356, trapped 5 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 112263293)],
		),
		// 0x78cfd9f45513bf6c3dd8bcf79533e939c0e8e68fc0d3abf0d8bdb2af5b9fa4b9, trapped 398 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5308026)],
		),
		// 0x7b099d953e530d362dd11b24363c1d98bfc49ebeebd6c36d35a845059b65074a, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2105))),
			vec![(Location::new(0, Here), 99955165280)],
		),
		// 0x7e2066fc6aae8d552ba09321748cfe00761eb6a2fd17294efd3a31527287778d, trapped 19 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2001))),
			vec![(Location::new(0, Here), 6075769623)],
		),
		// 0x7effaf1d6afa613c616ffe749ab4fa361d132ff59c72be21a3fb5e6a3ea9a9ee, trapped 69 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 122726841)],
		),
		// 0x81083911960a2d017930a5a092c9f8f7c41e66d6673cc97ac99f558c0364c38f, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("1aff3f49ef9f6f72b375a7b1a299100741de133e297ccc958fe0d2fe44691e2b"),
				}),
			),
			vec![(Location::new(0, Here), 167365709440)],
		),
		// 0x81ce49ff501b86a9187f8bd1eedc996a509796f6727a184a71ab0b8abef7e7e0, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 80109498)],
		),
		// 0x822a3d22a308db066e9bf51c841b868962b7bfa931e477bf6787c58183a6dba4, trapped 77 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 47428200)],
		),
		// 0x8273e94cc96c6e7f588340d6b13f75dffad2febe33f889f9a9932b25122c8d2d, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5429519)],
		),
		// 0x831aa75f45d410197b348d6ad4ed09954a19c46cd2301b427f86f29562bbe6b9, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2001))),
			vec![(Location::new(0, Here), 1386666705)],
		),
		// 0x8402e1d445b5dbf830c3e1bbce5654fcb8035cc87fde133dd1f011db721dcb81, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("9ed5799895827bc6fee6f54aad19e565eaa9f2ea8b4875f9d7bd6251dc9b367e"),
				}),
			),
			vec![(Location::new(0, Here), 9211000000)],
		),
		// 0x864dce63e494351645e1c3403044fd087a7e327ecce47782e8c8f264b2085956, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("ae40ba3b478701d60b8e5cbe2c86d1fe2791bca9643a889a4c315bd68db2ea01"),
				}),
			),
			vec![(Location::new(0, Here), 1600000000)],
		),
		// 0x8676c2a00042480ac849c26533937fc2e9d46662db4e5ad708e9e3b0d7cc85e7, trapped 72 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 116436029)],
		),
		// 0x87cc479b413b5aa3da004223129f26ce4c3455988f494c823d9aa931ae461a1d, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2016))),
			vec![(Location::new(0, Here), 99989924110)],
		),
		// 0x87d57c9ee3825b2f125f9ea566d336a505c51bf04cb962540bfa3aeef85da24c, trapped 35 time(s).
		LegacyTrap::new(
			1,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("b8e39e87c0fec96f7d012d31a4c27b44bfb504ab359662112e4270e380c84341"),
				}),
			),
			vec![(Location::new(0, Here), 123456789)],
		),
		// 0x88044298a71f421c754f182fb8a395eb0eca7662fac99b4902e945c879e7eec3, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2084))),
			vec![(Location::new(0, Here), 999834059328)],
		),
		// 0x89de558cd8adf0926d2a92d992ee18bbd27255c9a68a45e5d06497287fc3656b, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2087))),
			vec![(Location::new(0, Here), 999858306863)],
		),
		// 0x8c985577f33bee392196fce28d67d698d63e331f432d6923cc496abc2b52ed94, trapped 8 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 112305990)],
		),
		// 0x8e5d6109ca1b255fb7edb981e20a92e92aacd94f42e86ae7d2e2b27d13c1c74d, trapped 19 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 114285796)],
		),
		// 0x8ec8635f52ec8ffc77397355bf03e06651139623ae11635648db7ca99b6b436d, trapped 60 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 602842667)],
		),
		// 0x9387f085e660b150138cea29d561772e8e944a8a164e930fc71fae9f8d9d343d, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5433805)],
		),
		// 0x94c683fea0611bf72c676194cdb79b652bf7554a7e5c826ce898e6770fb6dffd, trapped 3 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2001))),
			vec![(Location::new(0, Here), 999920000005)],
		),
		// 0x95b6a0d09a6ceee8a44b9832b875d0546e482fd130c302056f5057fb180c28fe, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 99893333340)],
		),
		// 0x97f0d00224007c9b32410c9521c0304c4a1e7890dbf09f45417bdbf2ef57f8a9, trapped 52 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 117876633)],
		),
		// 0x988b2add26673986e68b8e2fa087038ed1628a133144509698aad9a621b27edc, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("02435f9f2e5ba1342b54d8a6e43e0a479b6a95b0e2dc5b1637aea3f6fe088e6f"),
				}),
			),
			vec![(Location::new(0, Here), 97561394710)],
		),
		// 0x98e5eb72a00ef27833eef6cc77d7a80bed5d4d21622400d3cf40539736a0622e, trapped 5 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 72060)],
		),
		// 0x9b91a837dd6310abe3590eb261709bdb5fd4e420984752cd529c74935b9ac8fe, trapped 91 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 1521971)],
		),
		// 0x9ceed7284eb4271a371850a875f3909250c8f8f42cba3823b2ad0eee7880ef80, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2087))),
			vec![(Location::new(0, Here), 50000000)],
		),
		// 0x9db29e3da4ae5685377f346c614b9fa135ef61c296586cfda318002a01e18fd4, trapped 10 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 47082619)],
		),
		// 0x9e96271d2774acb3709eba2d283cea20c7637a1fb798b24856adf0083f6317a1, trapped 5 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2087))),
			vec![(Location::new(0, Here), 200000000)],
		),
		// 0x9edfd37baa8a51b5a5d0b1e98fb8f51f4b187ef4ef3b890eb04df482ae512a7a, trapped 3 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2001))),
			vec![(Location::new(0, Here), 6801764435)],
		),
		// 0x9f20860303db81c551defdf65d87b7907092600944e7a4977dc7e130f8e31e7a, trapped 131 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5194965)],
		),
		// 0xa076f91b3e9b095cdf98f6729ee044ca8acda7a1cd6dc46e8ee94969bb3d9c40, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("ae40ba3b478701d60b8e5cbe2c86d1fe2791bca9643a889a4c315bd68db2ea01"),
				}),
			),
			vec![(Location::new(0, Here), 1100000000)],
		),
		// 0xa0e61668f6e944fa7c548a156e1472dc6672390e575b2888728dac6cb060aea4, trapped 165 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5405072)],
		),
		// 0xa0e89a14f1afa9da5339883cc5009820395ab34c3bebb99003d415b9cc1a37ae, trapped 6 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 29914152)],
		),
		// 0xa1132d9b8263309d1b0ea68f49b53709506c70627a6bf0e8c3cf49072f8b5440, trapped 4 time(s).
		LegacyTrap::new(
			1,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("b8e39e87c0fec96f7d012d31a4c27b44bfb504ab359662112e4270e380c84341"),
				}),
			),
			vec![(Location::new(0, Here), 1000000001)],
		),
		// 0xa251016fe71073f4fec3d3dd0f54dffbbe4e9141c77b2abab874b5c46d1ae4e2, trapped 8 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 145955635)],
		),
		// 0xa347e0f2f34f18187b70d2db0b9ef191f6ea51484bddc19b662d45bb5dd0401d, trapped 3 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2090))),
			vec![(Location::new(0, Here), 99893333340)],
		),
		// 0xa35c6bd8b53c9ec195c7a225baf8addae4b008a175fccb0bf9c2b79ffe8a3f60, trapped 25 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 110115437)],
		),
		// 0xa37844ad3f47bf98a6c790043cc888e040411f6647d8cb35305974b5a176b54b, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2048))),
			vec![(Location::new(0, Here), 999593132020)],
		),
		// 0xa50f75f251a1f45de76ef7d042c38c287d52bd80028587b12ce59b104e8bcc9b, trapped 80 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 107772000)],
		),
		// 0xa56fb7bf89afca8f356b141f06ff99bd77c614a16a10e51221a4342a9ec496ee, trapped 22 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 250091202)],
		),
		// 0xa722ff8860751aebd999bc59a21bc4beb2f25d4faee85cb9ca5dc7634c91a946, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 36)],
		),
		// 0xa8c5ad643c1e737c8e0d36bf6e74c80988d50574a06f4cf37f8af289d6600bc7, trapped 44 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 47145185)],
		),
		// 0xa97eaabe4482529e65db435d824d88978aa18080181689377330898c11e78c37, trapped 10 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5402291)],
		),
		// 0xa9f4efb6b786a130f2f147e88b7c9377ca8b8d21d67dc372f3fec928fcc7b73b, trapped 22 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5194964)],
		),
		// 0xaaebaa5caaad53c8dfbab3f5a0d1b4d7b7fa601952ad5165f0df69b6b0315b5e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("c677a0a585895aea9726f7c390a14b4dd148cd168a1f967d1dcec8c7c0d48c5c"),
				}),
			),
			vec![(Location::new(0, Here), 430119766667)],
		),
		// 0xaaf6a8fc17200d755ac40bb4192d0be42b0b2cb7d765cdf0c9cfbce16901a396, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2096))),
			vec![(Location::new(0, Here), 999993786201)],
		),
		// 0xab08b134daed236b66f86f13b4dd2133719a54b0f3ae8783e0986189009faa16, trapped 32 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 117899297)],
		),
		// 0xab8aa82d3978f16c79d2760093c759420e56c640f4546735a41a0649afa231af, trapped 36 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 79776)],
		),
		// 0xaba5fa63442abefa939886980665cd2b8b04894134af0c7cc389123d1f59725f, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("5442cc8de7c8ae04be5cafaef89a2d5efa1bbc4ce4f1143cdaf0cf3d2cc28018"),
				}),
			),
			vec![(Location::new(0, Here), 100000000000)],
		),
		// 0xac6dfb3a56e57c80362b4b323a075f96fa5e650a542dac0dcf96cd7f1ff4f768, trapped 36 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 47145186)],
		),
		// 0xac7b589466dd28607c6f48b6ca463a873344ccd6a01e9394df87bbb215be4f44, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2024))),
			vec![(Location::new(0, Here), 999802965570)],
		),
		// 0xad577aaf905a45eacb363202ca73905ca8cc6029ed588b6ba35d247c769dd1bd, trapped 5 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 112273967)],
		),
		// 0xad98242cf014710e2e3a3471cb8663c577c9f1c4fa8a5d06a3af9b34e5035d52, trapped 9 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 122545387)],
		),
		// 0xb057fddf4d5b54f8731ba4aa856da94daa496cf034f617fd5e44f2f1bcb8566e, trapped 58 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 42)],
		),
		// 0xb19944525cccbbf508d59fcc09208e9c9ced2a0f724d1fada54757ae34100515, trapped 15 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 1543981)],
		),
		// 0xb1efbe0091d06a0274a363e1933a9f60855b379af9e8aec98778bedac79fc65f, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2087))),
			vec![(Location::new(0, Here), 5999800681587)],
		),
		// 0xb2316dec978e66a26fc144b65c24358116d1a97f0c31a717c12ca1510519b506, trapped 11 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 112327338)],
		),
		// 0xb2ce7ed7c0402cb38722e1641929c8faa8518636a72b544c2eeec38a0117a407, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 100000000000)],
		),
		// 0xb2f7b46f04c48c6ed2cbb771ecb723d84bc6709cf31d9b7e68fd6f4e2969a00c, trapped 56 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 509004325)],
		),
		// 0xb338d6a6fe94e93ded0cc651f8a7f3594e6e6c395701d2dfb17ff03d7b613c48, trapped 439 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 2212034652)],
		),
		// 0xb4288454a581b295e44b8442e2714547104067dd49dd192606c349db9662f8de, trapped 8 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2001))),
			vec![(Location::new(0, Here), 6945970864)],
		),
		// 0xb580f1bf1aabe48c4c27ff749d10801e85a7dd22315545c8ee5ba345c67ba6f3, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 1)],
		),
		// 0xb7818ff88d1b160f643c3fb13c5833f498dbcb4b3dfa9f21bf5ae241d7e10574, trapped 3 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 644785246)],
		),
		// 0xb888df0c802ffe9b5e1f22b5f556fc1fe2c99154e05a7a47b85094c61c23f970, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5437976)],
		),
		// 0xba167ce10b93166d1d117a15e15ea9c66915775043e491a59edccc7b837d76cb, trapped 10 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 77204)],
		),
		// 0xbe0a813ef9890c4d0aca3b12caf7b7f2de336cbd30dbe36212f122c30dba6cfa, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2092))),
			vec![(Location::new(0, Here), 1)],
		),
		// 0xbe93163532cdfe567e7df684ad1a48b83c98efe96f7fabb91210473e1faff09e, trapped 830 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5613406)],
		),
		// 0xbecd000ededd43ac409c05b607b4b808f7fa8f0cf04028806ac237118e4727a9, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("cace42531af9f52edfc06bb216706a094cbad3c393fac3d905c37d4b792f3b4c"),
				}),
			),
			vec![(Location::new(0, Here), 17620612636)],
		),
		// 0xbedc33ec90bd832cf339e7c1f317d6e52cf60a2851855abb01ec27d6971be876, trapped 8 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 56134045)],
		),
		// 0xc1368cd5df5b58157c5bbad93b3ae7415d4851bb9e776863a324d061429b1152, trapped 15 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2001))),
			vec![(Location::new(0, Here), 13806313600)],
		),
		// 0xc245f699598d8b80d4e11884db39d76305e4c1d02cfb59a8e182c9505b1d257e, trapped 8 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 28445385)],
		),
		// 0xc2d3562388a6716e94b96666337096f5fad9037fb29a27605f809e2f31ff1d34, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("40555da243fd503afad1083c49c18e8557dc20cdce5dff66869c53152da53153"),
				}),
			),
			vec![(Location::new(0, Here), 122750000000)],
		),
		// 0xc44b9d1c239f50b2f9d92efbe02ea51012645a60b740e109b2b723e70e24f3a8, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2087))),
			vec![(Location::new(0, Here), 150000000)],
		),
		// 0xc4fa06a6e16cd00a19f7d7af32c40d6af7ff5ed075bdf2b0710c035ea615fdd5, trapped 32 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 122131864)],
		),
		// 0xc54306d75304a7a2f240d04b67cfd5f6ff2fc723841c38311663bda9ce8b19c5, trapped 302 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 112359361)],
		),
		// 0xc8095735d241550540a6f7d07965ca79e252caee29473c199296adb89523680b, trapped 6 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5399511)],
		),
		// 0xc878031f41263a9bc8a00d4fbcb33f5f564e7dcab7aa9419e0db7f819c8d9247, trapped 5 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5435776)],
		),
		// 0xc8b0c200491b1876aed6971d0a0e26bc205e33da90bb66781f12e6cdae7e18f3, trapped 20 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 1545634)],
		),
		// 0xc94c7d047462906d51305d08588fce04c4ad174c43e6f04563841a52c23ff57e, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 5000000)],
		),
		// 0xcabe77eb43d9f85a59e5b7fa30e1329d35f84cb42925ba42169cf37a3eb6d348, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2090))),
			vec![(Location::new(0, Here), 202044380)],
		),
		// 0xcb9091d6cdc164228e37d047fd497401cca72420c965a3ab5d1571a3408a4c9f, trapped 361 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 190168117)],
		),
		// 0xcbbaf728ed3ef77cb3e9d5e21894f9aa873bbbe797802f81fa4b3c3224fca0fd, trapped 91 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 28498958)],
		),
		// 0xcbcc7c58fa61a5cdbf2aed76b1ca50bdc786a6875183180706b9feeffc7bf990, trapped 77 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 28287412)],
		),
		// 0xcd88222e7f39baf6a2a76b4af4e9173a0a2a3d1ece46436748abe263d770ee10, trapped 33 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 29647725)],
		),
		// 0xceceb698fd1174154e856d9473f144af38dc599edfbb1166781118f046e42035, trapped 139 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 40)],
		),
		// 0xcee682c0c8ba399d2d74bae4d16128f38752629d32a358eaa7cbf469bec4ed85, trapped 8 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 51038021)],
		),
		// 0xd0b4e89cf1eee2b354a855e9d76e8f400a3d4d6fe4549bf4864c04ec7c9201b7, trapped 15 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 47231504)],
		),
		// 0xd19fc90ce23466b2c3ca92bde5846c351192577861c0c51b97bc0f8590265c52, trapped 5 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 1542328)],
		),
		// 0xd29cde2d25e3867d6062794feafc5bc9e40d40e84a54762c6c45104af2395c70, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2087))),
			vec![(Location::new(0, Here), 25000000)],
		),
		// 0xd2ecfb564d985a8a2dd7476c51c111951c092ea16c444a362dd96cd65a85aeb7, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("1aff3f49ef9f6f72b375a7b1a299100741de133e297ccc958fe0d2fe44691e2b"),
				}),
			),
			vec![(Location::new(0, Here), 9238000000)],
		),
		// 0xd457c45c78bc66724ad5e4d7bb7ad42b4725a3f3ac5435e80ea1f0f1a78dba8c, trapped 52 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 557426441)],
		),
		// 0xd58ac626cc1f87128f851ea00443a6dd1a28aaece4bb8874ead9d795c11c38e1, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2229))),
			vec![(Location::new(0, Here), 998393025063)],
		),
		// 0xd646988adfdcc2478d3834767bf42fbd942263fc039fa3cbfbec34c500ddcfa3, trapped 153 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5444581)],
		),
		// 0xd7cdb5c65f57a62143d9699a9284bb95b61d9876540e36ebd7176575dc93f85c, trapped 18 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 47088721)],
		),
		// 0xd80ca95522a2540caad876478869c1eaaf72af0ad481dee57dd7df7afc5d09b2, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("dced24aa1a84ca93bd1c3d4c5c3f35a32db88a86f5eedb87507c9c601b9a2a05"),
				}),
			),
			vec![(Location::new(0, Here), 139409043197)],
		),
		// 0xd82abec457b1dae36fae5b4d97c2f6d3072ff4ceee686ca165c5178d29319809, trapped 6 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 122308400)],
		),
		// 0xd82fa481ddefc1648a97b63a9f71b59e3c4dff9f4609095596d0822a5e41578f, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 7974854)],
		),
		// 0xd86db8d4cdae8dfdb21fe18c7691a9d3e8a9cde1ebbbfca4507bacf264358161, trapped 9 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 114227076)],
		),
		// 0xd8dfd40df2a9171a5b17da330117b3c98993276e42c8ba73599a29411e2bdbf9, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2222))),
			vec![(Location::new(0, Here), 999993691296)],
		),
		// 0xd92d2655442adf19f25df04017d683e98abb5e53bfd669917cc7820f918282e6, trapped 505 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 111145480)],
		),
		// 0xda4b890bc0499fcfba8f9b12710bdd86ccfb57b06b17f24d0d3ee0e4995ce78f, trapped 19 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5445856)],
		),
		// 0xdb96fae666d1298a619d4d1d3f76f4310f21079894d5278b5cc05ce7bf1bacb3, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(1000))),
			vec![(Location::new(0, Here), 999893333340)],
		),
		// 0xdc2a9002df3fa0410fc9b10f4da636bf80a42e0c4264a38e5131edf809d7f082, trapped 9 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 74632)],
		),
		// 0xdfe3986cb41d036d948dbaded42a7ca17a5b2315a9c74667185a74a0d8c63745, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2015))),
			vec![(Location::new(0, Here), 99955165280)],
		),
		// 0xe00a184def3a2a39bf6cb17d1fcf71f297706affa0bb2a02ba2888c243d36d46, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("de3b9cdbd080304ae773c3a15643238988fba980fe607a00f6ccbea0af2c7c2d"),
				}),
			),
			vec![(Location::new(0, Here), 467686864752)],
		),
		// 0xe064fce6d815bfe0ce01073b72575a4e2dfd6872c51915a34c565eb2fa30c89f, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 3834079)],
		),
		// 0xe1d2351712691658497c3e3d7131b0d5322fc1b459fc89ea09da5caaa2f0bfd5, trapped 3 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2087))),
			vec![(Location::new(0, Here), 999928057919)],
		),
		// 0xe23a7011a2cb676af2786370994305f7f86233fd65e0d2baa3456881d4605ac0, trapped 22 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 110191190)],
		),
		// 0xe34e8f57821123dfdb3f73ea83b654a71fac7d5b02d00e11f4b837abdaaaef29, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2048))),
			vec![(Location::new(0, Here), 999296878247)],
		),
		// 0xe4df00ebdc40dff659dacfa6c5a8a2a19e811b347682da10acf8d543af894ba1, trapped 15 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 261632711)],
		),
		// 0xe6447fe628ec1bc8d288dba85d4ec4466436e88be3520acf9cf0102d94f4a969, trapped 48 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 103854076)],
		),
		// 0xe669301d6ca11a4ce7a0b1396d3e9c8678014d86610523abbd2382f84ceee011, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("de865451e7012f13f3e2dcb4b67a36993ee76922cbf97303795174c8f7347742"),
				}),
			),
			vec![(Location::new(0, Here), 8119766667)],
		),
		// 0xe6e7424f28bd9ffb2ea5ab49348073cf6bc630d3fb466b84b5ce8e5b5828a996, trapped 37 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 11587684)],
		),
		// 0xe7d9730767f88228ea030d47ebebd64f5c7513150e14914d1c4ec28c15905e69, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2090))),
			vec![(Location::new(0, Here), 50000000)],
		),
		// 0xe84d0525195dc9a7b04e288c2e3a7d1ea2dff180e0bdfb5b2ee60ab37439f479, trapped 22 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 112338012)],
		),
		// 0xe8c93ca2bacaaf2282e705a360d225f2730957603318e8efdf4bb2d7052d10ed, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2001))),
			vec![(Location::new(0, Here), 13940829074)],
		),
		// 0xe935f61553e26f426755153adb6444ca2f42c5a3a48605fccef9623ba52cb5ac, trapped 49 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 2223129936)],
		),
		// 0xe99aea4b3a4256ff5f3dc7039fc6c5c65c0612fef8ac534492429843083af6f5, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2085))),
			vec![(Location::new(0, Here), 46936414521)],
		),
		// 0xeaff5f2a8a972b6fc9a99887f9cc5daff0f7fa428b46fd048e06a38e800da994, trapped 14 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5440178)],
		),
		// 0xeb0559b8b714b2f62fb7af482eab94f7721a6594fe4c12a4fda95e721ee88d3e, trapped 5 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5440177)],
		),
		// 0xebac47595b0d24a7927a5728ec1ef6ac8d5fd1ff09ce387478725fb46a91b5c3, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2048))),
			vec![(Location::new(0, Here), 999221367743)],
		),
		// 0xecb6f505cc876360198d7a65f49d06472c08bb6748fc0903f0b047342dcbd72f, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("98e883d34a9de9f1692351c02c390eea41260042fac9e489f2a2f1584796ad04"),
				}),
			),
			vec![(Location::new(0, Here), 8365709440)],
		),
		// 0xeeefcf49b02547b851140190e997ea29a92c9c69933dbb98b3632d812d81aab9, trapped 173 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5613405)],
		),
		// 0xef6d62fff715dc0d12d7c690be582f4f68569959917700ad7ecd95a0394f0ddc, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2001))),
			vec![(Location::new(0, Here), 5786666805)],
		),
		// 0xf018ba6b8d0e9bc61e82dc5ee1162a3ef1433b724eb54e19f9ac339157841b24, trapped 3 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 193525992)],
		),
		// 0xf055eb6278a501c262a0ee5fc095e1e07f655adcacc7570505a9f3dbec3dd6ee, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 50184275)],
		),
		// 0xf06e854a5f8611972e27e55f9371ba8dbd9aa0b90d4402abad94b23e1d34285c, trapped 4 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2007))),
			vec![(Location::new(0, Here), 50000000)],
		),
		// 0xf14de2f456ce089ad72d534e69df873a8e8195439868f300135e00e8beb70337, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 3834080)],
		),
		// 0xf1525ac801319a78016ad479e3d7f7514eaee27d5c983555160f52739bf9605b, trapped 4 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5430097)],
		),
		// 0xf2ac4da54a125c2cc19caca36b3d833c15c6abae9fae433e7809e1f220717da6, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2105))),
			vec![(Location::new(0, Here), 999955165280)],
		),
		// 0xf5221c97570d74a0460b81c2b33b8a0992a0c2292d0011e5500d7f245550343a, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2084))),
			vec![(Location::new(0, Here), 998892174513)],
		),
		// 0xf84740e0bd7dbf322476b96b0842bae4c6cecdec827e53ae03af0bb1142a1b62, trapped 66 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 10707898)],
		),
		// 0xf9abd25230eb3fc1960684d55d4d40edbb2722b98f391b9cadee878345b33bfa, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2105))),
			vec![(Location::new(0, Here), 99993786203)],
		),
		// 0xfbd67f0517c474c45d1132237873b917dcecb07756d44dd19e389ccdcfabae0c, trapped 64 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 12080887)],
		),
		// 0xfccd820365ff918d69c239a30b182e5c31e455e11bea2653a3d678408a0aeae9, trapped 21 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 5433111)],
		),
		// 0xfd02c9f4f543bcd433143ef54a7c42b9d9bd535f1d8517963017afb31987ffb9, trapped 138 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2023))),
			vec![(Location::new(0, Here), 2132664530)],
		),
	]
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The keys of the traps of [`legacy_asset_traps`] on chain, in the same order.
	const HASHES: [[u8; 32]; 254] = [
		hex_literal::hex!("0094fbc66020a22b69c461d0fef5414cc9bfe5ee6576a5548272f15ae8bbd875"),
		hex_literal::hex!("02322a695bbb46fc8ba288f02cebaef829e61c3c4ee3483e302ec10390f5dc80"),
		hex_literal::hex!("04cbedcbf9e300ad686703e448b78d125fdb37faa201f3a237e277b5b7c39dd1"),
		hex_literal::hex!("058580e06ba7496818706031f0ba3a3ec91752a92dc46c4cd8010459d4f258f8"),
		hex_literal::hex!("059ad0c4321afe33a0cbd76be03e1e803c0a51662716a7924587d095e611110c"),
		hex_literal::hex!("05f690c6a0822b2d077dc5419ca00cbe0e9f9b2b996ff7eae47226d11cca833c"),
		hex_literal::hex!("06f8858574b12eb50f784f6eb3f7e65b2df742b7524a98088cafc21b55570178"),
		hex_literal::hex!("09791c2d86fa1091dd9b78d2fec47970c9c03e707a646424fde94f46662db445"),
		hex_literal::hex!("09dc867df6357e39e423ea48c8893e45953ad6a579bf80548ae0bf1498ca0301"),
		hex_literal::hex!("09e05e7a9b5830354b0a95c9a2a5d8e20206b36eb5d0d5f5a846540d735c1600"),
		hex_literal::hex!("0aa22ae9fdc1941d33ae298000bd992393c5ad3e60badd9558679de7a9f433e8"),
		hex_literal::hex!("0b09de081b134d6cba40e7fd5d104b4442730dc647375b690ffa93189b14d2da"),
		hex_literal::hex!("0b206bdf206785228643ac670c4c1f788408583e24918f47f94bfa47a57968ee"),
		hex_literal::hex!("0b3052a0c2d9e4a8d1a6d19e61506e67d2f6294ea0da2805da7af747cc2bdb79"),
		hex_literal::hex!("0cdd6061525145a2a1e491bd860c1f843a3e61146569d65ad30ecc9eb2466ff9"),
		hex_literal::hex!("0db96c205558d664dd0d74d7681a8b38f839e0d51f96d3fedd4a18dddec83f2a"),
		hex_literal::hex!("1153e43fbe63a197e103276e9973fd0f4a430871b8954fced9c5926ec57e16eb"),
		hex_literal::hex!("1181261a99886a781ec94d36caae25562c21b60f3b8660e1442cda843f44890d"),
		hex_literal::hex!("12bd63c3aa802b1f96ec834b153297b78156276d25029c075e1aceaab1cf441b"),
		hex_literal::hex!("14ec0e6910105f3ec80efc23a7627c97ad07f00fc7263126a7c91fdbeed2baa7"),
		hex_literal::hex!("14f734c75f09d2360d0a162928900fad64e30323995f1251f648063242f2739a"),
		hex_literal::hex!("16f3f24bdd9b054e7824db72f1ce42e5f5f6ff90faa5e696cb558bf525d12187"),
		hex_literal::hex!("170a679fe88ef01b0402d5a9deb68a579d743ca418fe3585b90af7c803de64ce"),
		hex_literal::hex!("182816e40e388bf3311e068964aff0bc205dd6a6cbd19e1350c87879f3f9eb10"),
		hex_literal::hex!("18665377ac7c8cf392c351766f9901e96c0f2a6fa4439083c2a585b277f7d569"),
		hex_literal::hex!("194e60a96560aa953e9f3ead7e864a907056f18afb540e51ea5381f364e159e4"),
		hex_literal::hex!("19d6eee233619bb1168fcebee1d51d03a33a84d72ee3377909526e37465f62f5"),
		hex_literal::hex!("19de155c6c82bc4c51cd562c07bc9fb0ce1d595cb2edee4d97519ac1087c84ca"),
		hex_literal::hex!("1c9cc9fb2231e3839172bde5796cd3572b5cba75e596a80d5aeedbdf6be607f1"),
		hex_literal::hex!("1cb705562173bf841a3bcf96d95582aa5286e86557723514f1b9e670c8570ad2"),
		hex_literal::hex!("1d2a2461a71fe5e8c944f6806d322651ecd7ed1cb6d3f3d0ebce2f30c337cfea"),
		hex_literal::hex!("1d4e9dea1199dd7db3ffcd9272cb71b7260317f9dfa585950b0b67c3c1ef7b66"),
		hex_literal::hex!("1d9fb5d728e4c5a04b990fd811c805801d2a9432256e3e5ce7f6968df8b5646d"),
		hex_literal::hex!("1fc78a3484d6266ec08247bae856f89cef696a60540e0d81db489183e13582fc"),
		hex_literal::hex!("20ab1fe2ba91c6744a9fb3c3ace1abe9c6d88953c470fa3381e62a2b55eb3047"),
		hex_literal::hex!("249588a939e9da4e733ee296e55b0f5a45dd35d52f3b0efc69b8c30eeba0cc97"),
		hex_literal::hex!("24cbd68aecddd149b7130505744d02fbaddfb4e27b6ce310701966909ffc5a61"),
		hex_literal::hex!("25a42ec0ca01eb00dbeb53492eafe4dcdbe9c7ce1dc0c7537bc691f12b4edacf"),
		hex_literal::hex!("26a63f6f94a1e17f7984b3c0ede466b8a426dc091936c8754e02e94a1ca8bf5b"),
		hex_literal::hex!("26c0130e440b85c63e5826a930ac9d7d71c0b32ea42a05c2536cba4aeff5faa4"),
		hex_literal::hex!("27b637a45e925ba4c2bc2bdb193da0748153b65cf83e719b7a38d676c5a28a02"),
		hex_literal::hex!("28ec9ed96d9adde42aacbdefde0309665defbb091d500cbf070e1031957f5478"),
		hex_literal::hex!("29af957feae0172e27f7ca4973d76c5837339dbfea55e2460fe21ebe244e1eb6"),
		hex_literal::hex!("2a57d40bdd6ddaf86441813edd6aebde5f2b0dc0779c92c7fd9b9569fcc6c77d"),
		hex_literal::hex!("2c82be175d9634f9f7b89e08796da1aed67691f59e0fb9ec9f9e457a8df99026"),
		hex_literal::hex!("2e7ac557e06615da39664eedbd5aca9d6a5d6b411ac8be9330f096e4c73563af"),
		hex_literal::hex!("3004196d8bee5f2617d8cc178f1842f51185619557501cabf28c173f11e57f61"),
		hex_literal::hex!("301ea9a9047b7fe37863536267f50516ee59e1d1dc9d935625f284b9a0207cd6"),
		hex_literal::hex!("3380567581092551db6107a8a33405181c2260c209838bc0b13796e2d93c85d0"),
		hex_literal::hex!("340d3c783ffdaac18208daa9fb63399fde510659436ff3467d812ea3e21ca9c0"),
		hex_literal::hex!("3468633938aa8d0fdbb8e327282045004fad3e81f70215554b54219cc8e3499a"),
		hex_literal::hex!("35259859c6caa2de76c640051703552142ef3580aefd0aba928e3e1085855a3d"),
		hex_literal::hex!("36da9a388e59b956c10279089e690534f890e2d7fe1780d490381017b972239a"),
		hex_literal::hex!("37ab5703142a8c2b0e26d67b971ac622254aadabca2d7f6ca59a26e940157e86"),
		hex_literal::hex!("38ff9215e89405fd187b60e0f170ce4a7f634a9199a6dd7b07816d513290aa95"),
		hex_literal::hex!("390e1a6f75b59a54d185925efa0c4cdf602aff772d0716f2fe8e84ac1aaec804"),
		hex_literal::hex!("39df4a09294744c20106b03ab051b2fb9570015f8d6b01faa52dd1694dd7ea6d"),
		hex_literal::hex!("39e01aa6e320124e2e7b1d429d34116717a7e9a6a7b9fcbf4edf30b79b330bbf"),
		hex_literal::hex!("3cb69d49c3c0af6dc9a789fefd37e0ae4f99c40fa597d2df1aba24fe8c4aad06"),
		hex_literal::hex!("3e123b28644744cd126195b2135ac6c3caf680275e4c1954a7958b3589971836"),
		hex_literal::hex!("3e35dcbc683a73cce4bb678a76c9be6726dad8b7596f76d2924cebb925309a9a"),
		hex_literal::hex!("3ebe9a73aaf26b75dab1a089125a24f9727c4138f32858f2d3b103ed7c1bbb72"),
		hex_literal::hex!("3f85d9337774b1b6a200410d885fe951fcf686d93860d99d458d08b67b9a1b62"),
		hex_literal::hex!("430b41baacd5f89bd58bf71b8a68d4084aeac946115e386bb06d987c3f456a8e"),
		hex_literal::hex!("4423bc2ca4df522d0c131f8d00b145f1f34e1e5e0ee716b4a4b11a373b31b527"),
		hex_literal::hex!("444cadb727ced8dca7244c0775a27a5c5e43a0360ed31c2c4b1a93f7384e8a02"),
		hex_literal::hex!("459aca0c2fe76dfeba1d48be4dee339458168f09cf0da81f1861062fcf76d128"),
		hex_literal::hex!("48aec4f5cbce4810c46c4846612ec954e99a678096236a26d9b40310924a27f7"),
		hex_literal::hex!("49125c508fc4da06c06fc8afc90416a1aaa7cba12822fae05c7f42c96d4913b3"),
		hex_literal::hex!("49c0aeac41ad3922680cb876ed11fdf9677082a7877f884c87a241bf100d600a"),
		hex_literal::hex!("4d56c01b24149a119bd0a8546605f0e259eb6b588a963f7248098976c64433dd"),
		hex_literal::hex!("4ea196cf1f56a520739d778452819cdcb0f42e2b5607dc838de2e2541d98a6d5"),
		hex_literal::hex!("4eaeae9acb2a5ec2b2ee304a86927385ceecc5f963a40304350bee29250ecc7e"),
		hex_literal::hex!("503066a3a1628fffc38cdac8f262a87ef76f078a56679c2b822d00cc2ab144a5"),
		hex_literal::hex!("503c9018ed3141f8b2cb8887cf4688ec95fbefb6b7c0d41f44465d9323ecb822"),
		hex_literal::hex!("50c4d00433e8826baee6321d2a4a94397ff053da78bafc47096f0af941e96648"),
		hex_literal::hex!("5167a2375fb6782c6a89ceeb2206a3b2ebeb5d2d2819bbdba90fe057a9e4985f"),
		hex_literal::hex!("520de2903f5e3d5450de55a283d1351f70682ab2a534f88e80a59716687227ce"),
		hex_literal::hex!("544d9249db7af3897b5d66962268bf66914df44088e46c805f38bbb1145b5c68"),
		hex_literal::hex!("56c8031491a81d26b20865bb014ab2ff4d188442be909fc9414e923a61d5ca2c"),
		hex_literal::hex!("58d743066ea534f42538eab31b8eddd456804d5007025fab0e2f2f1ec1374a43"),
		hex_literal::hex!("58fd9824e30e9a27e753dc4c2092f1696cab6160c2ca62bebd2fc4c4eec1e8cf"),
		hex_literal::hex!("59c68298155d7365025199db6d62fbf2d32576cb691f33ee18ea929570682137"),
		hex_literal::hex!("5a567ad75381b43f7afb0890b4da9315bf46f0ab58b078cdb497b1bbeafa0527"),
		hex_literal::hex!("5b2a2b8424f6bb1386da23dbf36f0f79392a30cbd40d1e2c9ddc882bda68b336"),
		hex_literal::hex!("5b878541e55ee5a6883deac0cdb5b9b301429f557fc605d53a13d95ae964736b"),
		hex_literal::hex!("5c017ea5e05de069474876f2a1066ce4b90ef9895d9042521a5fbb4115214f7d"),
		hex_literal::hex!("5e5b48a13bca1c3e5ac684239c1c797d42ee1f8df3b3f7d70cc6e5b1f93f2c32"),
		hex_literal::hex!("5e6c527b00cf5f4e185cc695eb68aa8b5052fafe46021e48d28e417a7432b859"),
		hex_literal::hex!("5ea20441d10aeb976a99782544691d9359aee78d923e0dbfc99ba28b8ee66e32"),
		hex_literal::hex!("608bae1d7285dd2e14a0d6f215957a5141c930ae5b2d4b76cde748ae8167aa83"),
		hex_literal::hex!("62262f542f5f888047c98895155a61690f4b0729c23397b3952d35a878e2e0bf"),
		hex_literal::hex!("627ff9158f61ee759aa7156d8caad9633ed887d5ea63933f3f377a78c96e4b4f"),
		hex_literal::hex!("63a042a0f792e023000e0404e3c13d7dff57f3fae787d600c28d5c94cb1b9da6"),
		hex_literal::hex!("64285bb6d7c2d1ab7b0635c2bfc4e3e1bdae2198cd5e549be0e6790dd4368f83"),
		hex_literal::hex!("65b31c014500eaf2c7f4aa1a394937026bb08b3bf17959469d32ced19d59c9ec"),
		hex_literal::hex!("66500d242634aad5a9c62d2e4fee751234df54842505c29d7659b797ce778c53"),
		hex_literal::hex!("67af16f05be49fce97e2b43719f0b46473d88fdd4ff4e45de690961b96238495"),
		hex_literal::hex!("68186de3862f3c8ffcb549f8c35de50ac1a137e4caf5f325125610b9738c2b4b"),
		hex_literal::hex!("6895f153bb99173348abb60c00b751ce38e431165f76b13f7a27422768ef9a36"),
		hex_literal::hex!("69c3df98860cc658bb2c942e646bb677deb94a0d16a9105adb39c7081ee99569"),
		hex_literal::hex!("6a70c07aedd438199ff94781090c8ebd80d84dfb402e55390a11a42052c3f882"),
		hex_literal::hex!("6aa785dedc7d616c24614946d673492772890180effdd78c939798d447279126"),
		hex_literal::hex!("6b7f114fae2e0ebe791459b34cd9c6eac2aac859b06526c4c3b31d125b8772a3"),
		hex_literal::hex!("6be9d96676b2279cf3af49d85a0cc78ae70b00f80bd05fe5dcffa161710fbc36"),
		hex_literal::hex!("6eca61b16c31d17c11db5e206300b713c70e6ce271f8b0194d0e8a61daa17d0c"),
		hex_literal::hex!("70380925ed43297b2ead9197c9277c7b9e84bbdc6991d8c802775244fbb20ea9"),
		hex_literal::hex!("70b2fb7064296cd89feb7a4fbecdfe9b37da007ecf993c6a01f22a716ea5d7aa"),
		hex_literal::hex!("716c5360f6fe0e60a86b695a4b1fb86d41947c41c4e12accecc9a717b0a4a418"),
		hex_literal::hex!("71a42738df11e363743b883a3b104305b0ede45388dd2b6f9e780564d7215901"),
		hex_literal::hex!("72fa2e1ff0187a8dcec7b6f7cb67460f4882f33cc533912a145ab8b17796c6c6"),
		hex_literal::hex!("732cfeffea8d91a53c11442887891108cb1a90abb8a51af42327e1f76760b661"),
		hex_literal::hex!("74c4ad820b58db80e590174e6aa17bccd0a57a9aea1823bb476ea1a9e683d96e"),
		hex_literal::hex!("7510e0045224c4957bdb2d2f3ead5684112f71cfc1fef01aa1c1f3c5c86bb272"),
		hex_literal::hex!("765f2b9120f216356bd090cfdbec60d2e6d29b814719d315004229cc27100a96"),
		hex_literal::hex!("77cb9c1637c941b761360b09c2cbb2726c1b7f23d97e0c61a29e7814f5b3e2a1"),
		hex_literal::hex!("7807d141f6d63f57fbd11a211086f153b2d1c5a90a2d69a3941e887ed1be0356"),
		hex_literal::hex!("78cfd9f45513bf6c3dd8bcf79533e939c0e8e68fc0d3abf0d8bdb2af5b9fa4b9"),
		hex_literal::hex!("7b099d953e530d362dd11b24363c1d98bfc49ebeebd6c36d35a845059b65074a"),
		hex_literal::hex!("7e2066fc6aae8d552ba09321748cfe00761eb6a2fd17294efd3a31527287778d"),
		hex_literal::hex!("7effaf1d6afa613c616ffe749ab4fa361d132ff59c72be21a3fb5e6a3ea9a9ee"),
		hex_literal::hex!("81083911960a2d017930a5a092c9f8f7c41e66d6673cc97ac99f558c0364c38f"),
		hex_literal::hex!("81ce49ff501b86a9187f8bd1eedc996a509796f6727a184a71ab0b8abef7e7e0"),
		hex_literal::hex!("822a3d22a308db066e9bf51c841b868962b7bfa931e477bf6787c58183a6dba4"),
		hex_literal::hex!("8273e94cc96c6e7f588340d6b13f75dffad2febe33f889f9a9932b25122c8d2d"),
		hex_literal::hex!("831aa75f45d410197b348d6ad4ed09954a19c46cd2301b427f86f29562bbe6b9"),
		hex_literal::hex!("8402e1d445b5dbf830c3e1bbce5654fcb8035cc87fde133dd1f011db721dcb81"),
		hex_literal::hex!("864dce63e494351645e1c3403044fd087a7e327ecce47782e8c8f264b2085956"),
		hex_literal::hex!("8676c2a00042480ac849c26533937fc2e9d46662db4e5ad708e9e3b0d7cc85e7"),
		hex_literal::hex!("87cc479b413b5aa3da004223129f26ce4c3455988f494c823d9aa931ae461a1d"),
		hex_literal::hex!("87d57c9ee3825b2f125f9ea566d336a505c51bf04cb962540bfa3aeef85da24c"),
		hex_literal::hex!("88044298a71f421c754f182fb8a395eb0eca7662fac99b4902e945c879e7eec3"),
		hex_literal::hex!("89de558cd8adf0926d2a92d992ee18bbd27255c9a68a45e5d06497287fc3656b"),
		hex_literal::hex!("8c985577f33bee392196fce28d67d698d63e331f432d6923cc496abc2b52ed94"),
		hex_literal::hex!("8e5d6109ca1b255fb7edb981e20a92e92aacd94f42e86ae7d2e2b27d13c1c74d"),
		hex_literal::hex!("8ec8635f52ec8ffc77397355bf03e06651139623ae11635648db7ca99b6b436d"),
		hex_literal::hex!("9387f085e660b150138cea29d561772e8e944a8a164e930fc71fae9f8d9d343d"),
		hex_literal::hex!("94c683fea0611bf72c676194cdb79b652bf7554a7e5c826ce898e6770fb6dffd"),
		hex_literal::hex!("95b6a0d09a6ceee8a44b9832b875d0546e482fd130c302056f5057fb180c28fe"),
		hex_literal::hex!("97f0d00224007c9b32410c9521c0304c4a1e7890dbf09f45417bdbf2ef57f8a9"),
		hex_literal::hex!("988b2add26673986e68b8e2fa087038ed1628a133144509698aad9a621b27edc"),
		hex_literal::hex!("98e5eb72a00ef27833eef6cc77d7a80bed5d4d21622400d3cf40539736a0622e"),
		hex_literal::hex!("9b91a837dd6310abe3590eb261709bdb5fd4e420984752cd529c74935b9ac8fe"),
		hex_literal::hex!("9ceed7284eb4271a371850a875f3909250c8f8f42cba3823b2ad0eee7880ef80"),
		hex_literal::hex!("9db29e3da4ae5685377f346c614b9fa135ef61c296586cfda318002a01e18fd4"),
		hex_literal::hex!("9e96271d2774acb3709eba2d283cea20c7637a1fb798b24856adf0083f6317a1"),
		hex_literal::hex!("9edfd37baa8a51b5a5d0b1e98fb8f51f4b187ef4ef3b890eb04df482ae512a7a"),
		hex_literal::hex!("9f20860303db81c551defdf65d87b7907092600944e7a4977dc7e130f8e31e7a"),
		hex_literal::hex!("a076f91b3e9b095cdf98f6729ee044ca8acda7a1cd6dc46e8ee94969bb3d9c40"),
		hex_literal::hex!("a0e61668f6e944fa7c548a156e1472dc6672390e575b2888728dac6cb060aea4"),
		hex_literal::hex!("a0e89a14f1afa9da5339883cc5009820395ab34c3bebb99003d415b9cc1a37ae"),
		hex_literal::hex!("a1132d9b8263309d1b0ea68f49b53709506c70627a6bf0e8c3cf49072f8b5440"),
		hex_literal::hex!("a251016fe71073f4fec3d3dd0f54dffbbe4e9141c77b2abab874b5c46d1ae4e2"),
		hex_literal::hex!("a347e0f2f34f18187b70d2db0b9ef191f6ea51484bddc19b662d45bb5dd0401d"),
		hex_literal::hex!("a35c6bd8b53c9ec195c7a225baf8addae4b008a175fccb0bf9c2b79ffe8a3f60"),
		hex_literal::hex!("a37844ad3f47bf98a6c790043cc888e040411f6647d8cb35305974b5a176b54b"),
		hex_literal::hex!("a50f75f251a1f45de76ef7d042c38c287d52bd80028587b12ce59b104e8bcc9b"),
		hex_literal::hex!("a56fb7bf89afca8f356b141f06ff99bd77c614a16a10e51221a4342a9ec496ee"),
		hex_literal::hex!("a722ff8860751aebd999bc59a21bc4beb2f25d4faee85cb9ca5dc7634c91a946"),
		hex_literal::hex!("a8c5ad643c1e737c8e0d36bf6e74c80988d50574a06f4cf37f8af289d6600bc7"),
		hex_literal::hex!("a97eaabe4482529e65db435d824d88978aa18080181689377330898c11e78c37"),
		hex_literal::hex!("a9f4efb6b786a130f2f147e88b7c9377ca8b8d21d67dc372f3fec928fcc7b73b"),
		hex_literal::hex!("aaebaa5caaad53c8dfbab3f5a0d1b4d7b7fa601952ad5165f0df69b6b0315b5e"),
		hex_literal::hex!("aaf6a8fc17200d755ac40bb4192d0be42b0b2cb7d765cdf0c9cfbce16901a396"),
		hex_literal::hex!("ab08b134daed236b66f86f13b4dd2133719a54b0f3ae8783e0986189009faa16"),
		hex_literal::hex!("ab8aa82d3978f16c79d2760093c759420e56c640f4546735a41a0649afa231af"),
		hex_literal::hex!("aba5fa63442abefa939886980665cd2b8b04894134af0c7cc389123d1f59725f"),
		hex_literal::hex!("ac6dfb3a56e57c80362b4b323a075f96fa5e650a542dac0dcf96cd7f1ff4f768"),
		hex_literal::hex!("ac7b589466dd28607c6f48b6ca463a873344ccd6a01e9394df87bbb215be4f44"),
		hex_literal::hex!("ad577aaf905a45eacb363202ca73905ca8cc6029ed588b6ba35d247c769dd1bd"),
		hex_literal::hex!("ad98242cf014710e2e3a3471cb8663c577c9f1c4fa8a5d06a3af9b34e5035d52"),
		hex_literal::hex!("b057fddf4d5b54f8731ba4aa856da94daa496cf034f617fd5e44f2f1bcb8566e"),
		hex_literal::hex!("b19944525cccbbf508d59fcc09208e9c9ced2a0f724d1fada54757ae34100515"),
		hex_literal::hex!("b1efbe0091d06a0274a363e1933a9f60855b379af9e8aec98778bedac79fc65f"),
		hex_literal::hex!("b2316dec978e66a26fc144b65c24358116d1a97f0c31a717c12ca1510519b506"),
		hex_literal::hex!("b2ce7ed7c0402cb38722e1641929c8faa8518636a72b544c2eeec38a0117a407"),
		hex_literal::hex!("b2f7b46f04c48c6ed2cbb771ecb723d84bc6709cf31d9b7e68fd6f4e2969a00c"),
		hex_literal::hex!("b338d6a6fe94e93ded0cc651f8a7f3594e6e6c395701d2dfb17ff03d7b613c48"),
		hex_literal::hex!("b4288454a581b295e44b8442e2714547104067dd49dd192606c349db9662f8de"),
		hex_literal::hex!("b580f1bf1aabe48c4c27ff749d10801e85a7dd22315545c8ee5ba345c67ba6f3"),
		hex_literal::hex!("b7818ff88d1b160f643c3fb13c5833f498dbcb4b3dfa9f21bf5ae241d7e10574"),
		hex_literal::hex!("b888df0c802ffe9b5e1f22b5f556fc1fe2c99154e05a7a47b85094c61c23f970"),
		hex_literal::hex!("ba167ce10b93166d1d117a15e15ea9c66915775043e491a59edccc7b837d76cb"),
		hex_literal::hex!("be0a813ef9890c4d0aca3b12caf7b7f2de336cbd30dbe36212f122c30dba6cfa"),
		hex_literal::hex!("be93163532cdfe567e7df684ad1a48b83c98efe96f7fabb91210473e1faff09e"),
		hex_literal::hex!("becd000ededd43ac409c05b607b4b808f7fa8f0cf04028806ac237118e4727a9"),
		hex_literal::hex!("bedc33ec90bd832cf339e7c1f317d6e52cf60a2851855abb01ec27d6971be876"),
		hex_literal::hex!("c1368cd5df5b58157c5bbad93b3ae7415d4851bb9e776863a324d061429b1152"),
		hex_literal::hex!("c245f699598d8b80d4e11884db39d76305e4c1d02cfb59a8e182c9505b1d257e"),
		hex_literal::hex!("c2d3562388a6716e94b96666337096f5fad9037fb29a27605f809e2f31ff1d34"),
		hex_literal::hex!("c44b9d1c239f50b2f9d92efbe02ea51012645a60b740e109b2b723e70e24f3a8"),
		hex_literal::hex!("c4fa06a6e16cd00a19f7d7af32c40d6af7ff5ed075bdf2b0710c035ea615fdd5"),
		hex_literal::hex!("c54306d75304a7a2f240d04b67cfd5f6ff2fc723841c38311663bda9ce8b19c5"),
		hex_literal::hex!("c8095735d241550540a6f7d07965ca79e252caee29473c199296adb89523680b"),
		hex_literal::hex!("c878031f41263a9bc8a00d4fbcb33f5f564e7dcab7aa9419e0db7f819c8d9247"),
		hex_literal::hex!("c8b0c200491b1876aed6971d0a0e26bc205e33da90bb66781f12e6cdae7e18f3"),
		hex_literal::hex!("c94c7d047462906d51305d08588fce04c4ad174c43e6f04563841a52c23ff57e"),
		hex_literal::hex!("cabe77eb43d9f85a59e5b7fa30e1329d35f84cb42925ba42169cf37a3eb6d348"),
		hex_literal::hex!("cb9091d6cdc164228e37d047fd497401cca72420c965a3ab5d1571a3408a4c9f"),
		hex_literal::hex!("cbbaf728ed3ef77cb3e9d5e21894f9aa873bbbe797802f81fa4b3c3224fca0fd"),
		hex_literal::hex!("cbcc7c58fa61a5cdbf2aed76b1ca50bdc786a6875183180706b9feeffc7bf990"),
		hex_literal::hex!("cd88222e7f39baf6a2a76b4af4e9173a0a2a3d1ece46436748abe263d770ee10"),
		hex_literal::hex!("ceceb698fd1174154e856d9473f144af38dc599edfbb1166781118f046e42035"),
		hex_literal::hex!("cee682c0c8ba399d2d74bae4d16128f38752629d32a358eaa7cbf469bec4ed85"),
		hex_literal::hex!("d0b4e89cf1eee2b354a855e9d76e8f400a3d4d6fe4549bf4864c04ec7c9201b7"),
		hex_literal::hex!("d19fc90ce23466b2c3ca92bde5846c351192577861c0c51b97bc0f8590265c52"),
		hex_literal::hex!("d29cde2d25e3867d6062794feafc5bc9e40d40e84a54762c6c45104af2395c70"),
		hex_literal::hex!("d2ecfb564d985a8a2dd7476c51c111951c092ea16c444a362dd96cd65a85aeb7"),
		hex_literal::hex!("d457c45c78bc66724ad5e4d7bb7ad42b4725a3f3ac5435e80ea1f0f1a78dba8c"),
		hex_literal::hex!("d58ac626cc1f87128f851ea00443a6dd1a28aaece4bb8874ead9d795c11c38e1"),
		hex_literal::hex!("d646988adfdcc2478d3834767bf42fbd942263fc039fa3cbfbec34c500ddcfa3"),
		hex_literal::hex!("d7cdb5c65f57a62143d9699a9284bb95b61d9876540e36ebd7176575dc93f85c"),
		hex_literal::hex!("d80ca95522a2540caad876478869c1eaaf72af0ad481dee57dd7df7afc5d09b2"),
		hex_literal::hex!("d82abec457b1dae36fae5b4d97c2f6d3072ff4ceee686ca165c5178d29319809"),
		hex_literal::hex!("d82fa481ddefc1648a97b63a9f71b59e3c4dff9f4609095596d0822a5e41578f"),
		hex_literal::hex!("d86db8d4cdae8dfdb21fe18c7691a9d3e8a9cde1ebbbfca4507bacf264358161"),
		hex_literal::hex!("d8dfd40df2a9171a5b17da330117b3c98993276e42c8ba73599a29411e2bdbf9"),
		hex_literal::hex!("d92d2655442adf19f25df04017d683e98abb5e53bfd669917cc7820f918282e6"),
		hex_literal::hex!("da4b890bc0499fcfba8f9b12710bdd86ccfb57b06b17f24d0d3ee0e4995ce78f"),
		hex_literal::hex!("db96fae666d1298a619d4d1d3f76f4310f21079894d5278b5cc05ce7bf1bacb3"),
		hex_literal::hex!("dc2a9002df3fa0410fc9b10f4da636bf80a42e0c4264a38e5131edf809d7f082"),
		hex_literal::hex!("dfe3986cb41d036d948dbaded42a7ca17a5b2315a9c74667185a74a0d8c63745"),
		hex_literal::hex!("e00a184def3a2a39bf6cb17d1fcf71f297706affa0bb2a02ba2888c243d36d46"),
		hex_literal::hex!("e064fce6d815bfe0ce01073b72575a4e2dfd6872c51915a34c565eb2fa30c89f"),
		hex_literal::hex!("e1d2351712691658497c3e3d7131b0d5322fc1b459fc89ea09da5caaa2f0bfd5"),
		hex_literal::hex!("e23a7011a2cb676af2786370994305f7f86233fd65e0d2baa3456881d4605ac0"),
		hex_literal::hex!("e34e8f57821123dfdb3f73ea83b654a71fac7d5b02d00e11f4b837abdaaaef29"),
		hex_literal::hex!("e4df00ebdc40dff659dacfa6c5a8a2a19e811b347682da10acf8d543af894ba1"),
		hex_literal::hex!("e6447fe628ec1bc8d288dba85d4ec4466436e88be3520acf9cf0102d94f4a969"),
		hex_literal::hex!("e669301d6ca11a4ce7a0b1396d3e9c8678014d86610523abbd2382f84ceee011"),
		hex_literal::hex!("e6e7424f28bd9ffb2ea5ab49348073cf6bc630d3fb466b84b5ce8e5b5828a996"),
		hex_literal::hex!("e7d9730767f88228ea030d47ebebd64f5c7513150e14914d1c4ec28c15905e69"),
		hex_literal::hex!("e84d0525195dc9a7b04e288c2e3a7d1ea2dff180e0bdfb5b2ee60ab37439f479"),
		hex_literal::hex!("e8c93ca2bacaaf2282e705a360d225f2730957603318e8efdf4bb2d7052d10ed"),
		hex_literal::hex!("e935f61553e26f426755153adb6444ca2f42c5a3a48605fccef9623ba52cb5ac"),
		hex_literal::hex!("e99aea4b3a4256ff5f3dc7039fc6c5c65c0612fef8ac534492429843083af6f5"),
		hex_literal::hex!("eaff5f2a8a972b6fc9a99887f9cc5daff0f7fa428b46fd048e06a38e800da994"),
		hex_literal::hex!("eb0559b8b714b2f62fb7af482eab94f7721a6594fe4c12a4fda95e721ee88d3e"),
		hex_literal::hex!("ebac47595b0d24a7927a5728ec1ef6ac8d5fd1ff09ce387478725fb46a91b5c3"),
		hex_literal::hex!("ecb6f505cc876360198d7a65f49d06472c08bb6748fc0903f0b047342dcbd72f"),
		hex_literal::hex!("eeefcf49b02547b851140190e997ea29a92c9c69933dbb98b3632d812d81aab9"),
		hex_literal::hex!("ef6d62fff715dc0d12d7c690be582f4f68569959917700ad7ecd95a0394f0ddc"),
		hex_literal::hex!("f018ba6b8d0e9bc61e82dc5ee1162a3ef1433b724eb54e19f9ac339157841b24"),
		hex_literal::hex!("f055eb6278a501c262a0ee5fc095e1e07f655adcacc7570505a9f3dbec3dd6ee"),
		hex_literal::hex!("f06e854a5f8611972e27e55f9371ba8dbd9aa0b90d4402abad94b23e1d34285c"),
		hex_literal::hex!("f14de2f456ce089ad72d534e69df873a8e8195439868f300135e00e8beb70337"),
		hex_literal::hex!("f1525ac801319a78016ad479e3d7f7514eaee27d5c983555160f52739bf9605b"),
		hex_literal::hex!("f2ac4da54a125c2cc19caca36b3d833c15c6abae9fae433e7809e1f220717da6"),
		hex_literal::hex!("f5221c97570d74a0460b81c2b33b8a0992a0c2292d0011e5500d7f245550343a"),
		hex_literal::hex!("f84740e0bd7dbf322476b96b0842bae4c6cecdec827e53ae03af0bb1142a1b62"),
		hex_literal::hex!("f9abd25230eb3fc1960684d55d4d40edbb2722b98f391b9cadee878345b33bfa"),
		hex_literal::hex!("fbd67f0517c474c45d1132237873b917dcecb07756d44dd19e389ccdcfabae0c"),
		hex_literal::hex!("fccd820365ff918d69c239a30b182e5c31e455e11bea2653a3d678408a0aeae9"),
		hex_literal::hex!("fd02c9f4f543bcd433143ef54a7c42b9d9bd535f1d8517963017afb31987ffb9"),
	];

	#[test]
	fn legacy_asset_traps_can_be_moved() {
		let traps = legacy_asset_traps();
		assert_eq!(traps.len(), HASHES.len());
		for (trap, hash) in traps.iter().zip(HASHES) {
			assert_eq!(trap.hash().map(|hash| hash.0), Some(hash));
			assert!(trap.latest_hash().is_some(), "cannot upgrade asset trap {hash:?}");
		}
	}
}
