// Generated from the asset traps and `AssetsTrapped` events on chain. Do not edit.

//! The asset traps created before XCM v4, for `xcm_storage_migration::AssetTrapsStage`.

use alloc::{vec, vec::Vec};
use hex_literal::hex;
use xcm::v3::{BodyId, BodyPart, Junction::*, Junctions::*, Location, NetworkId};
use xcm_storage_migration::LegacyTrap;

/// The 63 asset traps created before XCM v4 (73 times assets were trapped).
pub struct LegacyAssetTraps;
impl frame_support::traits::Get<Vec<LegacyTrap>> for LegacyAssetTraps {
	fn get() -> Vec<LegacyTrap> {
		legacy_asset_traps()
	}
}

fn legacy_asset_traps() -> Vec<LegacyTrap> {
	vec![
		// 0x0156b3f6d09348eca0cf1277b04e1ec5ebd1e95bab938ee728ea10caad66bfcf, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2084))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 2640211)],
		),
		// 0x06730dee9049e72a9ff60673e5c58f8890a51a366518b2b334d4b39d648eac00, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				1,
				X2(Parachain(2125), Plurality { id: BodyId::Index(20), part: BodyPart::Voice }),
			),
			vec![(Location::new(1, Here), 63658984)],
		),
		// 0x06d634456ef18b781d63e3a04d9e948a180c961ecf3c6eb149f704b0d4dfcc41, trapped 3 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2001))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(8))), 50000000)],
		),
		// 0x08b71f9a658c13d92cec7832309cc31f816015bd178c930cf996db3b549b135a, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2001))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(8))), 400000000)],
		),
		// 0x0b0eddb22815465e32971aedf1a493a5d0b8916f5c4132d7cfec50a6e2550766, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2092))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 200000)],
		),
		// 0x10088d25d8bbc76b6bfc8af2b133e4c83bc4e28df1e37f3fdef8e2fe754b7dfd, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("9cdf1b973af2a42ed13b8c346071b5e3f597c34e19754ddb7ee572403f94aa41"),
				}),
			),
			vec![(Location::new(1, Here), 24000000000)],
		),
		// 0x1306d61c02499c05e0b418b5cccc6da5c1d51d6a8c933692cef06b5e744191a9, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("e8fe2f9cd7b9e68790ca9ffbc328cf496162907a526bc335cb51cb5118f4c43f"),
				}),
			),
			vec![(Location::new(1, Here), 119712397065)],
		),
		// 0x1645a1b20415aa9a8ac849065c5d8d1de8955f596335915fea6df1595d09fb68, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("cace42531af9f52edfc06bb216706a094cbad3c393fac3d905c37d4b792f3b4c"),
				}),
			),
			vec![(Location::new(1, Here), 53552176583)],
		),
		// 0x17b992c81930085fbe4c9ef07815d484eeaedfa320b86bdb1afd358d5720404c, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2085))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 38753793)],
		),
		// 0x1adb96a711f3326f3cee07131859059f3522f7a3a8081331265b9a062a478c14, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2001))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(8))), 1212)],
		),
		// 0x1e2eda7439e4e1020bc5bc9736588d7224ef8cec17e63880dc68589af02dacab, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("264bf830b6d45a97a0736681c7991f3ef724cc5180b09817cd4042239157bb63"),
				}),
			),
			vec![(Location::new(1, Here), 1206553376821)],
		),
		// 0x20e97922c3c6639b1436fe67a475dc058a6d211b1bbdfa08d36c444ca1b80c38, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("580f8f1bc74f353d2645a643ce109ba249dfb243e56765c8ceb3ffc0c962416e"),
				}),
			),
			vec![(Location::new(1, Here), 169106918137)],
		),
		// 0x2279c8073bb4e3f8582304abae4098360010f4b91b2e04e5bd222543e83904c2, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("589ac66941bf18d23d0c07837db939ae6c3ff58a4733ecce14c2986b2361071a"),
				}),
			),
			vec![(Location::new(1, Here), 187067802689)],
		),
		// 0x2da2800bc917f1ed91351d91f765bc058827c101a09c78c6538523ce7bb4c5ca, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2085))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 300000)],
		),
		// 0x3bf3cddfb60d456d13304c4e72f84b50e6f9853ffe58f93099aad63349beec4a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("c44bd924e159b65aaf27e9f04edebc8093318e0d7f339f1f2a2e5f02aa71b252"),
				}),
			),
			vec![(Location::new(1, Here), 11700000000)],
		),
		// 0x3ccb7fb26faa6b8629d69615ffef853dbb25f430dbfcd7031ecb9bcfc7588ecd, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("fe46607d3593906c5130c452236879bfd0bb87cda59330fca7b675b050456e02"),
				}),
			),
			vec![(Location::new(1, Here), 30000000)],
		),
		// 0x3d85ccb9f7870f571c3bf161d36aee5e745f099f848079c72793f4a934ce277a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("346f2c34980aa8a9d0c533cd8720437ea9ed76e1632d27613dc77a71f6042325"),
				}),
			),
			vec![(Location::new(1, Here), 108200000000)],
		),
		// 0x4257ab97fc22913ea14e0e5e45dad507b5d01aa542b080a75bdd6c65d7125bbd, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("a87c016b484ced0264e7f00693ab43949b446433a536b39f2243a7e05eb9a873"),
				}),
			),
			vec![(Location::new(1, Here), 81690005800)],
		),
		// 0x470a532f6f98cfd0ad78f24ae69a50686d848fd49a1dbde800a34bf4ab9eb4d0, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("2899f9d979f890602b020a3b180ee28a909cbb31f77803fe24d62db5cd584563"),
				}),
			),
			vec![(Location::new(1, Here), 253399890915)],
		),
		// 0x479b69d69b520703811bbd8f9902495fb3ee4a3892456ad2c773864ad0366059, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("0d004e19f13cc96663f104d016bd3f2b1e54e5575211f107a5a6dc4d9c01799f"),
				}),
			),
			vec![(Location::new(1, Here), 95677000000)],
		),
		// 0x50f1fe9fe0bbd270bcfdd89d7eb184a103c7dd053fd1398e063b52df5bab5484, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("f6eb774a8383aa21843f067b3c5af10774a85e6e422c91f3b0563b0fca122d17"),
				}),
			),
			vec![(Location::new(1, Here), 98000000000)],
		),
		// 0x5223862c71884288dd045561ffea1f9443e24cd7b10eb7ca6ddbbc10dd45fb87, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("264bf830b6d45a97a0736681c7991f3ef724cc5180b09817cd4042239157bb63"),
				}),
			),
			vec![(Location::new(1, Here), 126020267168)],
		),
		// 0x56370f7db7650a421a4fc2254a990481853c653a07db5daae9ac64b4af375be5, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("060a17022a573a756b2abc03842d7976d59051235ffa10e3340b2db259fd6f1b"),
				}),
			),
			vec![(Location::new(1, Here), 403200000000)],
		),
		// 0x6295ace3c58bc4b2ac7ef527992082a8c7c4af87460d4fb92d29a46c1a140b2a, trapped 1 time(s).
		LegacyTrap::new(3, Location::new(1, Here), vec![(Location::new(1, Here), 53051797)]),
		// 0x67d3674b8df8db5ad38d201fe5f1a5b1b492436ebca53171c210695685fbd309, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("fe46607d3593906c5130c452236879bfd0bb87cda59330fca7b675b050456e02"),
				}),
			),
			vec![(Location::new(1, Here), 47160000000)],
		),
		// 0x6be87af02df06b9ce5d52d226f507a6dc9461cbc3c51dce4c10bb6772d0379e7, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("580f8f1bc74f353d2645a643ce109ba249dfb243e56765c8ceb3ffc0c962416e"),
				}),
			),
			vec![(Location::new(1, Here), 186918137)],
		),
		// 0x729c00269367ca2cfd43ce4aec105666cf51a780e12a10f1dfaf94d571df0a88, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("264bf830b6d45a97a0736681c7991f3ef724cc5180b09817cd4042239157bb63"),
				}),
			),
			vec![(Location::new(1, Here), 498671922079)],
		),
		// 0x7846f4f1eae9b11b2c6bb741f29192815072f8ff5ba3d41991c2293e587954e7, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("102adc38db9d7f3570df05a2ddfd6336c0247cf56b8abc12f96f32f6e54f751b"),
				}),
			),
			vec![(Location::new(1, Here), 500000)],
		),
		// 0x7c5362e9939c2546f769e5ca2b91d0d7b70e9465f3b013ea4f60fd607686ad18, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2000))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 5000)],
		),
		// 0x7ca135ff40042c22a2e534d6b7c5f7ee369c13cd740b1270f42f3b69fa46105d, trapped 1 time(s).
		LegacyTrap::new(3, Location::new(1, Here), vec![(Location::new(1, Here), 80851897)]),
		// 0x8235dc1ee3468c8f9404ec03455f17d69ab50b33f586b1bd39d3bf1a774adbbd, trapped 2 time(s).
		LegacyTrap::new(3, Location::new(1, Here), vec![(Location::new(1, Here), 100000000)]),
		// 0x84693165b5b523e1c4e8004e105ee44c964e597464d78a73b747bed3c1e965cc, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("b2c01212f25a1e5f5f3c848973f458188169bdb343d77d6fe3e1be508d9e3074"),
				}),
			),
			vec![(Location::new(1, Here), 675000000000)],
		),
		// 0x8673b88e2940c6c730ccc4af03fd55416d9b46ca4a0d256d71decc385661222b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("a85c3ffd2a6ee23ef3262ea491d924404aba5b534c3ab961c76598079222cd67"),
				}),
			),
			vec![(Location::new(1, Here), 70000000000)],
		),
		// 0x894b17a8024f1f9edcae8a0fbf99bd4248abf28825c0f269cf1eeaefd911b9ec, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2085))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 39787793)],
		),
		// 0x8bfb5bfac8960860e00c1af5bfff9c03ab1e00dbd09814fea72ec6a130677102, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("92aa2496da20d35abf5407fcbcfa62741358276109b86ef2d0bf3774838b9649"),
				}),
			),
			vec![(Location::new(1, Here), 6800000000)],
		),
		// 0x8d08fd6109d0af1aec45e137573c96d44d948f978cff9fd9ea90e915a252a71b, trapped 1 time(s).
		LegacyTrap::new(3, Location::new(1, Here), vec![(Location::new(1, Here), 3400000)]),
		// 0x920844f0db1b8927b67183ef2022080ebd8e31d98f7dbaf923891d6d0a724959, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("c4f6364700cc5bad033af3e7a1fe1c32a72fa0173fe0e0762e0c396f2b182c0e"),
				}),
			),
			vec![(Location::new(1, Here), 199454344354)],
		),
		// 0x9db792ce0a47d7997a732525c0781856826608904b6ad517bf51cc3c47067951, trapped 1 time(s).
		LegacyTrap::new(3, Location::new(1, Here), vec![(Location::new(1, Here), 4000000)]),
		// 0xa3c320408e5e14f5b6d126f77cc2f4b422018fa8b0f99861e2f4b3a0c6c5ddda, trapped 4 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2000))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(8))), 50000000)],
		),
		// 0xa5c559c2bb5d794063f6a167404cc409d61c3f6bdf9aa2be558d9a22af89f2a7, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("1cc5949b805061098685eec3754cff444cf6c0b56794505fdffb4c6c242d2472"),
				}),
			),
			vec![(Location::new(1, Here), 499106918137)],
		),
		// 0xad033a332726bddeffca9c810f68d33e27b0ad6c48f233d10f54b7e42b298aa8, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2085))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 82794835)],
		),
		// 0xadee6442dce3e7a3eb9c30223d08cc0a8762db995d6c9174c6b0de0a9687828e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("eeecc8925382b9150137102a9dad68051727cbd4cc4f4dec3cf970d152077768"),
				}),
			),
			vec![(Location::new(1, Here), 937576504080)],
		),
		// 0xb38f46a105da88c669aace132e962ef43ca25819cb399401d325f74af1978ab2, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("28e57bd5e070f36e25c0f9b75c8efbf2b34a9541c82b09b524bb853447e3d51f"),
				}),
			),
			vec![(Location::new(1, Here), 1500000000)],
		),
		// 0xb44cd4ab8cb2c08598652844394054c7f854c16eabfa8a8ac87d62f4b0be4dcc, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2001))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(8))), 5000000000)],
		),
		// 0xb64b24cf6babc2b70d1bac5a060486b5a1b06ecb5a9f7eed5f81c6aebf9517c9, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("566e4b1b8883c7df8bbbbd974b1ac6fda2ae42065b3c67942786a2c0a119864b"),
				}),
			),
			vec![(Location::new(1, Here), 499900000000)],
		),
		// 0xbde56d1fba5ed6610345221034feef6d29763990e590a0b35a07d50138cced9c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("eec23f30e4388c13c326531b7fc510dd5d34bd9a605439c6d47e8dadfbf14233"),
				}),
			),
			vec![(Location::new(1, Here), 99000000000)],
		),
		// 0xc487fa192b64cb11df219784187ccbf6cd053bfa6da3ca48626bf43cae9ee246, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("102adc38db9d7f3570df05a2ddfd6336c0247cf56b8abc12f96f32f6e54f751b"),
				}),
			),
			vec![(Location::new(1, Here), 10979000000000)],
		),
		// 0xc48971d662f248cc0a5124c7965105813944e7c5b1cbc73fa8b6bb2f7b9d74a9, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("264bf830b6d45a97a0736681c7991f3ef724cc5180b09817cd4042239157bb63"),
				}),
			),
			vec![(Location::new(1, Here), 246609400168)],
		),
		// 0xcc477ac856a3b856a2b82fdfb959fc7dfd068020855f89d3742b055f08d8556d, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2085))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 5000000)],
		),
		// 0xccdcfdd062c65e2bfcb08a565befcfbe6ae878c34ac2b41449909ff50599314d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("82991bc2b05e8574667003c54ded246839e19ef8b99a797e9f76af701ebc6f40"),
				}),
			),
			vec![(Location::new(1, Here), 41917000000)],
		),
		// 0xcdac829ea3c0daf37a469c8cd2d403d3dc59333be7f97d21d46a7a85ae210700, trapped 1 time(s).
		LegacyTrap::new(3, Location::new(1, Here), vec![(Location::new(1, Here), 10000000)]),
		// 0xd27043f9b29ce79591a147e33deca5e7832d64ee0d9c1920adf70f96591c7c5d, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2085))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 76058117)],
		),
		// 0xd6fa7c18cfab507aa7446da47bc224de6d0e006ce3d5aa66dcb64eb5eeecec79, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2000))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(8))), 500000000)],
		),
		// 0xddaa541461e9265220792c97c96daca81f5f9e88b3aa349b9738f9937f9e9e16, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("54c049c9fbcf4a4c41b78b729c7e17a7eefb82ae7a68da6544cad4eb42bb0b2a"),
				}),
			),
			vec![(Location::new(1, Here), 32000000000)],
		),
		// 0xe01b80be99e35ec923c367c414d3de50e8d08aff5981910d91d559821d267b47, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2000))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(8))), 5000000000)],
		),
		// 0xe14323e349fe5dda31598589ff2dbd20b07e639cd8ffb8e67349122f56850ced, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2092))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 250000)],
		),
		// 0xe8931bf9c109bac7309863faa7d8901a78cfce41f859d41eb079a2a40b40f66e, trapped 1 time(s).
		LegacyTrap::new(3, Location::new(1, Here), vec![(Location::new(1, Here), 5000000)]),
		// 0xe89fe4935f68a82267605769ed190206744537a7dd1c4ca132b17d03207e937c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("007e23f682a586c89f54c89c399cdcfd81f8277b24f4b91acc2aacf04115840e"),
				}),
			),
			vec![(Location::new(1, Here), 244731259724)],
		),
		// 0xeb670ca27516601ba49611b28594804be215927883cb496d5ff4f2a1c8726b3c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("6c7a0f0a902aa8ba9c5c1a19d769ccdda5fcc1319bde67e59aa378011dd52a4d"),
				}),
			),
			vec![(Location::new(1, Here), 95500000000)],
		),
		// 0xedfe71f8a3913e9f056a2339d1ee0865b13f47e06c51ec3c008a3b681786ebfb, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("843d11de2da4f9d128dbb6161741bdf7176c67c0d83e65ac1c14cfe2df45d207"),
				}),
			),
			vec![(Location::new(1, Here), 898300000000)],
		),
		// 0xee65f8c3fd6a2bef127c802d98e2d45d6c22abfeb16de05f31b8d33c4205af57, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2001))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(8))), 2423)],
		),
		// 0xf0157b4536c4b670224b0dceba34653ab104ddfea000f60347035f2f9855dd10, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("7eee747715dc111fd6f16a7df6c150c23890af409a8a7e9591baca8784d4b45a"),
				}),
			),
			vec![(Location::new(1, Here), 108781035418)],
		),
		// 0xf4e746be1a37ed47032105d0c98415d087ac42314588935e5d509c0978bab05c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Kusama),
					id: hex!("7060af99ab0946eb63ceb4f502a2ea744d0968c7f48b6c26654052bc1ebcdc1a"),
				}),
			),
			vec![(Location::new(1, Here), 9478652940)],
		),
	]
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The keys of the traps of [`legacy_asset_traps`] on chain, in the same order.
	const HASHES: [[u8; 32]; 63] = [
		hex_literal::hex!("0156b3f6d09348eca0cf1277b04e1ec5ebd1e95bab938ee728ea10caad66bfcf"),
		hex_literal::hex!("06730dee9049e72a9ff60673e5c58f8890a51a366518b2b334d4b39d648eac00"),
		hex_literal::hex!("06d634456ef18b781d63e3a04d9e948a180c961ecf3c6eb149f704b0d4dfcc41"),
		hex_literal::hex!("08b71f9a658c13d92cec7832309cc31f816015bd178c930cf996db3b549b135a"),
		hex_literal::hex!("0b0eddb22815465e32971aedf1a493a5d0b8916f5c4132d7cfec50a6e2550766"),
		hex_literal::hex!("10088d25d8bbc76b6bfc8af2b133e4c83bc4e28df1e37f3fdef8e2fe754b7dfd"),
		hex_literal::hex!("1306d61c02499c05e0b418b5cccc6da5c1d51d6a8c933692cef06b5e744191a9"),
		hex_literal::hex!("1645a1b20415aa9a8ac849065c5d8d1de8955f596335915fea6df1595d09fb68"),
		hex_literal::hex!("17b992c81930085fbe4c9ef07815d484eeaedfa320b86bdb1afd358d5720404c"),
		hex_literal::hex!("1adb96a711f3326f3cee07131859059f3522f7a3a8081331265b9a062a478c14"),
		hex_literal::hex!("1e2eda7439e4e1020bc5bc9736588d7224ef8cec17e63880dc68589af02dacab"),
		hex_literal::hex!("20e97922c3c6639b1436fe67a475dc058a6d211b1bbdfa08d36c444ca1b80c38"),
		hex_literal::hex!("2279c8073bb4e3f8582304abae4098360010f4b91b2e04e5bd222543e83904c2"),
		hex_literal::hex!("2da2800bc917f1ed91351d91f765bc058827c101a09c78c6538523ce7bb4c5ca"),
		hex_literal::hex!("3bf3cddfb60d456d13304c4e72f84b50e6f9853ffe58f93099aad63349beec4a"),
		hex_literal::hex!("3ccb7fb26faa6b8629d69615ffef853dbb25f430dbfcd7031ecb9bcfc7588ecd"),
		hex_literal::hex!("3d85ccb9f7870f571c3bf161d36aee5e745f099f848079c72793f4a934ce277a"),
		hex_literal::hex!("4257ab97fc22913ea14e0e5e45dad507b5d01aa542b080a75bdd6c65d7125bbd"),
		hex_literal::hex!("470a532f6f98cfd0ad78f24ae69a50686d848fd49a1dbde800a34bf4ab9eb4d0"),
		hex_literal::hex!("479b69d69b520703811bbd8f9902495fb3ee4a3892456ad2c773864ad0366059"),
		hex_literal::hex!("50f1fe9fe0bbd270bcfdd89d7eb184a103c7dd053fd1398e063b52df5bab5484"),
		hex_literal::hex!("5223862c71884288dd045561ffea1f9443e24cd7b10eb7ca6ddbbc10dd45fb87"),
		hex_literal::hex!("56370f7db7650a421a4fc2254a990481853c653a07db5daae9ac64b4af375be5"),
		hex_literal::hex!("6295ace3c58bc4b2ac7ef527992082a8c7c4af87460d4fb92d29a46c1a140b2a"),
		hex_literal::hex!("67d3674b8df8db5ad38d201fe5f1a5b1b492436ebca53171c210695685fbd309"),
		hex_literal::hex!("6be87af02df06b9ce5d52d226f507a6dc9461cbc3c51dce4c10bb6772d0379e7"),
		hex_literal::hex!("729c00269367ca2cfd43ce4aec105666cf51a780e12a10f1dfaf94d571df0a88"),
		hex_literal::hex!("7846f4f1eae9b11b2c6bb741f29192815072f8ff5ba3d41991c2293e587954e7"),
		hex_literal::hex!("7c5362e9939c2546f769e5ca2b91d0d7b70e9465f3b013ea4f60fd607686ad18"),
		hex_literal::hex!("7ca135ff40042c22a2e534d6b7c5f7ee369c13cd740b1270f42f3b69fa46105d"),
		hex_literal::hex!("8235dc1ee3468c8f9404ec03455f17d69ab50b33f586b1bd39d3bf1a774adbbd"),
		hex_literal::hex!("84693165b5b523e1c4e8004e105ee44c964e597464d78a73b747bed3c1e965cc"),
		hex_literal::hex!("8673b88e2940c6c730ccc4af03fd55416d9b46ca4a0d256d71decc385661222b"),
		hex_literal::hex!("894b17a8024f1f9edcae8a0fbf99bd4248abf28825c0f269cf1eeaefd911b9ec"),
		hex_literal::hex!("8bfb5bfac8960860e00c1af5bfff9c03ab1e00dbd09814fea72ec6a130677102"),
		hex_literal::hex!("8d08fd6109d0af1aec45e137573c96d44d948f978cff9fd9ea90e915a252a71b"),
		hex_literal::hex!("920844f0db1b8927b67183ef2022080ebd8e31d98f7dbaf923891d6d0a724959"),
		hex_literal::hex!("9db792ce0a47d7997a732525c0781856826608904b6ad517bf51cc3c47067951"),
		hex_literal::hex!("a3c320408e5e14f5b6d126f77cc2f4b422018fa8b0f99861e2f4b3a0c6c5ddda"),
		hex_literal::hex!("a5c559c2bb5d794063f6a167404cc409d61c3f6bdf9aa2be558d9a22af89f2a7"),
		hex_literal::hex!("ad033a332726bddeffca9c810f68d33e27b0ad6c48f233d10f54b7e42b298aa8"),
		hex_literal::hex!("adee6442dce3e7a3eb9c30223d08cc0a8762db995d6c9174c6b0de0a9687828e"),
		hex_literal::hex!("b38f46a105da88c669aace132e962ef43ca25819cb399401d325f74af1978ab2"),
		hex_literal::hex!("b44cd4ab8cb2c08598652844394054c7f854c16eabfa8a8ac87d62f4b0be4dcc"),
		hex_literal::hex!("b64b24cf6babc2b70d1bac5a060486b5a1b06ecb5a9f7eed5f81c6aebf9517c9"),
		hex_literal::hex!("bde56d1fba5ed6610345221034feef6d29763990e590a0b35a07d50138cced9c"),
		hex_literal::hex!("c487fa192b64cb11df219784187ccbf6cd053bfa6da3ca48626bf43cae9ee246"),
		hex_literal::hex!("c48971d662f248cc0a5124c7965105813944e7c5b1cbc73fa8b6bb2f7b9d74a9"),
		hex_literal::hex!("cc477ac856a3b856a2b82fdfb959fc7dfd068020855f89d3742b055f08d8556d"),
		hex_literal::hex!("ccdcfdd062c65e2bfcb08a565befcfbe6ae878c34ac2b41449909ff50599314d"),
		hex_literal::hex!("cdac829ea3c0daf37a469c8cd2d403d3dc59333be7f97d21d46a7a85ae210700"),
		hex_literal::hex!("d27043f9b29ce79591a147e33deca5e7832d64ee0d9c1920adf70f96591c7c5d"),
		hex_literal::hex!("d6fa7c18cfab507aa7446da47bc224de6d0e006ce3d5aa66dcb64eb5eeecec79"),
		hex_literal::hex!("ddaa541461e9265220792c97c96daca81f5f9e88b3aa349b9738f9937f9e9e16"),
		hex_literal::hex!("e01b80be99e35ec923c367c414d3de50e8d08aff5981910d91d559821d267b47"),
		hex_literal::hex!("e14323e349fe5dda31598589ff2dbd20b07e639cd8ffb8e67349122f56850ced"),
		hex_literal::hex!("e8931bf9c109bac7309863faa7d8901a78cfce41f859d41eb079a2a40b40f66e"),
		hex_literal::hex!("e89fe4935f68a82267605769ed190206744537a7dd1c4ca132b17d03207e937c"),
		hex_literal::hex!("eb670ca27516601ba49611b28594804be215927883cb496d5ff4f2a1c8726b3c"),
		hex_literal::hex!("edfe71f8a3913e9f056a2339d1ee0865b13f47e06c51ec3c008a3b681786ebfb"),
		hex_literal::hex!("ee65f8c3fd6a2bef127c802d98e2d45d6c22abfeb16de05f31b8d33c4205af57"),
		hex_literal::hex!("f0157b4536c4b670224b0dceba34653ab104ddfea000f60347035f2f9855dd10"),
		hex_literal::hex!("f4e746be1a37ed47032105d0c98415d087ac42314588935e5d509c0978bab05c"),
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
