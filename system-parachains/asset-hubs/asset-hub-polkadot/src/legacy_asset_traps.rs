// Generated from the asset traps and `AssetsTrapped` events on chain. Do not edit.

//! The asset traps created before XCM v4, for `xcm_storage_migration::AssetTrapsStage`.

use alloc::{vec, vec::Vec};
use hex_literal::hex;
use xcm::v3::{Junction::*, Junctions::*, Location, NetworkId};
use xcm_storage_migration::LegacyTrap;

/// The 179 asset traps created before XCM v4 (189 times assets were trapped).
pub struct LegacyAssetTraps;
impl frame_support::traits::Get<Vec<LegacyTrap>> for LegacyAssetTraps {
	fn get() -> Vec<LegacyTrap> {
		legacy_asset_traps()
	}
}

fn legacy_asset_traps() -> Vec<LegacyTrap> {
	vec![
		// 0x01ba2f9961ed59c16087b1bc4847ec735c75130822c4caacc392305061b5d26a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("0887f584ae9309f983b3b42b082a684de363f898ae6267d34ebf6b6b2b84d641"),
				}),
			),
			vec![(Location::new(1, Here), 764320290)],
		),
		// 0x04971bf322dbefb455852f22a6f7d04675ae3c9418de9226e0463b01b0779941, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("18f8fb09f5e90f7cc6d57ad27006daa0be5f95e5c7a7519bfdb7e7bb93721c69"),
				}),
			),
			vec![(Location::new(1, Here), 2375165972)],
		),
		// 0x062bfcee61ef2958924f70765615b641ac696c72bb844dea429fb0621ae46ca4, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("1e96c5052b8a45e08a4144b54731c1b19f81094c5020f7755a63c671cfef247d"),
				}),
			),
			vec![(Location::new(1, Here), 17305998396)],
		),
		// 0x077fee4a63665d81c91f42062d55ac164361352bfb98e42f883ca614d736ca74, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("ccfc81079e83b61e8ee67d5e855e46aac0d130d02e46eb6cd72a571f7c54471d"),
				}),
			),
			vec![(Location::new(1, Here), 23071315538)],
		),
		// 0x0a6b346ad273d1745270178e57fb52d8c6762353c509057f334c149fed0072f3, trapped 1 time(s).
		LegacyTrap::new(3, Location::new(1, Here), vec![(Location::new(1, Here), 10000)]),
		// 0x0adc688238edce2ee731fce786ca92308da70c1febbf480566cb13cd94d50df4, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("444dcca73466bac5c465b6044df861e184c8865b6feb501983c7af0437c54814"),
				}),
			),
			vec![(Location::new(1, Here), 11828657590)],
		),
		// 0x0d614eda05acc992ecea64319a9bec5cbf116680dfc68a5516486735e9773f25, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("82da876f4137abd7f71495a37e82a8b9df77fe6b0ed499ff9c844803aeb0a36e"),
				}),
			),
			vec![(Location::new(1, Here), 29885630160)],
		),
		// 0x0da9af9d6b0c9a9f253a65fc71b155171efc57832b5b9c13d85362e3ed563a62, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2004))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 500000)],
		),
		// 0x0e10fec3d3da2c30bb0b537f2860968891a8553514135caadb12deb212f0d167, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2032))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 930000)],
		),
		// 0x0f1f29fa0f22c217629a2bd8cbbc7c58532c969aae51b0bc24e4a4b7f489d86e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("ce5c4fb081ffecc673e93fad5ca7e8e3e9df51040ba885a7904c460205ed6259"),
				}),
			),
			vec![(Location::new(1, Here), 3272665972)],
		),
		// 0x10ac98d6ec7e5ad78e36034dac209ac2756a5a30969d4d94f590ac9a77067e6d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b0f6313239029886a0efdc3d6e20ba129278894593ed581e8ae32b2648ad7734"),
				}),
			),
			vec![(Location::new(1, Here), 720165972)],
		),
		// 0x1129c5d68682f983caa85c1a3eb41cb50c6caaa9ebd2f3cc5409526871adf474, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2004))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 7442276057362)],
		),
		// 0x169b506949ea07851ffaeeab9ad67d02a9452632e0eecf4c87c267fbb032eb43, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("52cf747d3e16561a7522911a2976cbd6963f0ba1e68bc44e49abb441e5d0cc0b"),
				}),
			),
			vec![(Location::new(1, Here), 900000000)],
		),
		// 0x19a3f0b12a016575bc9852da3087a83a921b86d049663817352f734f72cb6392, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("78f87d5ec4435e84921fca48cc2caf95be2dffd83c44c579d16fc0528d25fb5a"),
				}),
			),
			vec![(Location::new(1, Here), 20337331749)],
		),
		// 0x19c7d322a76b0b10633b8412d808fac5331482e5225192113b4554c89e6af06c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3ce691dbe7cdd31e52dca14803488330fe5368d8dd75c1a30cc860cf01bc2573"),
				}),
			),
			vec![(Location::new(1, Here), 19507200590)],
		),
		// 0x1a73a918b39940e684ed59d13f727596ce59e749fac9fd0cf6bb0b11fbee0b0e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2040))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 10000000000000)],
		),
		// 0x1a84db7d225c9f7c465ea2cea20a10e9db1eda518294abdde468a020bc2c88c8, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2040))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(30))), 404595000000000),
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 599396),
			],
		),
		// 0x1d1a5b208137b65ec6bb34f9c1088bfb16e682d16204e1bf48c85b3496ed202a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("d86997541d3de5e602951b87a658d2b1f239a44b1aa7db63926677175a296130"),
				}),
			),
			vec![(Location::new(1, Here), 3837989290)],
		),
		// 0x1f8833e6115c1927773250f85fd611314826c0235e0c97c96cc79c3d40c84a8c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2030))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 20000000000),
				(Location::new(1, Here), 1356280000),
			],
		),
		// 0x238e2a3e2ffb3ea2be2885b740f0ad7822c9e7e08511832b52c42ced93fb58f8, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("8aeb328dc61076507cd00b4a91ae5e18b778739c8e6df88a448609731739562c"),
				}),
			),
			vec![(Location::new(1, Here), 14307000000)],
		),
		// 0x2415e788c585406b7be51b28a18b725e25c5da7f1cd03d3d7a52c1a39a53403b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2034))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 100000000)],
		),
		// 0x24ab8627425eebbda95a7887854e3f3afe38f866a2792011b4e29cde2240b548, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2034))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 6827500202347)],
		),
		// 0x2dfea8751c8a594d9fc4a1f6e2bafc209f1e8d519b1c0c6da81f00ce01be8fde, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f0e2bc852742f883777e2603023faa1a8282b2973c08f60945e8efecc345c613"),
				}),
			),
			vec![(Location::new(1, Here), 4620165972)],
		),
		// 0x2e23f2888abdc6d83856cad1e06c028a5f2e883f238ae43f60506bb3e0626408, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("bccb86c5fe9bb883ad03d0456646292a7ad187ac2ab38204134c112b4a99747d"),
				}),
			),
			vec![(Location::new(1, Here), 10000000)],
		),
		// 0x2eada512321c2fabe59a9f5315bd0a000ec57d664f34ea6f9a772ace0a4f05e6, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2034))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 59731)],
		),
		// 0x2f177a27e2876ede78b5a2acd29b87e65b1042b08d2d6ea79a0a0d24dafa99f5, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b866d7f3655e4db391da73be84e3522a559719215e5abed9845f1d7e4a471c04"),
				}),
			),
			vec![(Location::new(1, Here), 3720165972)],
		),
		// 0x305c3f881010f4bcceca0af9915484fa2fcd69a422bebf2a7bb4709288c26143, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("1e60b67e48bdd39b3a3705d7d81f8f542ae5f847801bbb265dd628e532148e62"),
				}),
			),
			vec![(Location::new(1, Here), 800000000)],
		),
		// 0x3320dfdb1519628281ea0abdbc5bb379d900b38b7391b4f1ea84cd4446f0d057, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("2648083c7cebb3cb8ea7e856e092d7618b7b9ce3b11ab950d0c5af5ae37ba459"),
				}),
			),
			vec![(Location::new(1, Here), 11741006750)],
		),
		// 0x33d16a1c09c67611144717307692d432ba6970040f61aabde38775e727fbdc70, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2000))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 10000000000)],
		),
		// 0x3575a5a807b944ce54340dc0888b826ad65847edb7b1534e5f93f3b87cd262d2, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("a8acbc3e34b3cb0ccc52accd31b1246009cb98a01efedd793a5ff8d37728a526"),
				}),
			),
			vec![(Location::new(1, Here), 14850271300)],
		),
		// 0x36e8aceb342f55d7174440d14125f661ac917a11a9bf85084dc2ac08231e1522, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b02a2bde0c0496ae91a80d214b81da9935e90e5237bf2a611799d13ef0288a28"),
				}),
			),
			vec![(Location::new(1, Here), 9720165972)],
		),
		// 0x3764bf02cfb5b903645b2ec7c9f26426b5c52f5f19a25212a01cbbd94ade43c1, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("cad526e63024c3864d61a6cbf84ab7571b6b002ee9838100c242c1eab811f24f"),
				}),
			),
			vec![(Location::new(1, Here), 6100000000)],
		),
		// 0x3790379359a037dc47b81889e7587f88cf74b3510471c10bd9a0bfe77e8a4071, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("dcfe600aec17f6ece4b52da705f1a6de7b8193c7d16ea92ac424fea1e8801d78"),
				}),
			),
			vec![(Location::new(1, Here), 813631473)],
		),
		// 0x37f3609b833173c3faec4d23dad22dbb3f4ada2d307227fd60e3216050765757, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("a6a94c117557181ca0e3dca62f629a376994c67bb2b2f8034d2c28c0dafc7f57"),
				}),
			),
			vec![(Location::new(1, Here), 24000000000)],
		),
		// 0x3874a489601a90ae389052d5a6e98148e81511deec816e19a0baa81b4ca57d96, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("aa3b25e74e22576dec1036b9cd43da9aa1ba118769428adfd22cbd2554856313"),
				}),
			),
			vec![(Location::new(1, Here), 14220165972)],
		),
		// 0x389bfe379088fee564260bbec54ffa32582d0863a4a8f48c84c905fb33c826d9, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("26810a15b3bd2e2461c5d18bc03bf2ba400b7dd31492affc7849b63bfce4870c"),
				}),
			),
			vec![(Location::new(1, Here), 14000000000)],
		),
		// 0x39e55061ebefb45dfabfcce497f67c3dd63872224f96a21a285f1a524b3a74de, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3c5de122547438d0dbb25457d175cf35491c7bb941ccd1754b06eebb62db6f6a"),
				}),
			),
			vec![(Location::new(1, Here), 1878564251)],
		),
		// 0x3ab96ea3ae32bccd84f7aba488520943fda0e79faaa5723e3dd184886da6dfac, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2004))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 100000000)],
		),
		// 0x3ad740008f50acbe5a11b044def83c0e932e804e765f662af1b641b6a8523e4a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("1232508adcaf57c6e78a850f9d715e3694b52000ce537832eb55c7a59f859e13"),
				}),
			),
			vec![(Location::new(1, Here), 5000000000)],
		),
		// 0x3c4213872bbb6deb5dff92207421f78ea2c2f29eb8266539c5412f6178195c58, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("66434a73dd23740651adc13748bff7bd75eafcf56d105930aeb54dfb5df56632"),
				}),
			),
			vec![(Location::new(1, Here), 100000000)],
		),
		// 0x3ccc6d924f480ece13d8e588e1d353709719c88d783bce31a1628ffd6bcdedfd, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2040))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 2257700000000)],
		),
		// 0x3d8e3e5489378dac4f87725e896db0847f8016f4323959328b2d64886ed4b00c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("5293e3f33efb06b1a90638f4a5f2a9cb11a99fe8e86c2525f37c3152f984a36f"),
				}),
			),
			vec![(Location::new(1, Here), 9740265972)],
		),
		// 0x3f36cbfdca7fbf3857ad4932056c7e6f0b239b2998c7aa705e0606d87f761658, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("e463a89d02cfed4f0355447d938d2080b3919f3d4b3a68066ffc6cb0dc85350e"),
				}),
			),
			vec![(Location::new(1, Here), 11397324348)],
		),
		// 0x3f7106cb25bcf1bcb3a5c2778ad88470db7954dbaa434b3065eb19b2bc0f53ce, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("54289f4f21d8e4bd87b5b6258fd1c892486e58eba518d93ef292cf672bdd1e5d"),
				}),
			),
			vec![(Location::new(1, Here), 9500247324)],
		),
		// 0x40f7df749770c910f998499f5e4965c38b8cdfdf3d42a252867db27a1f9c9eb7, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2012))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 500000)],
		),
		// 0x424723beb96e2787d99ae0a4fb7fb4e0c1817411044fcb8892e5cb3cc820c262, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("a4cd85c1d49a155aa3409084c36d240c4bf09bc3b92052a1babca022b8f45913"),
				}),
			),
			vec![(Location::new(1, Here), 19664820290)],
		),
		// 0x441f66febb90fb148ce2f6e68d694e06b618f077a4418067f054299675a7df2e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("c8e5e547b28a0cad0db54f8eff87c7b634df932dbb67d221e74b94219cf2b755"),
				}),
			),
			vec![(Location::new(1, Here), 10433253390)],
		),
		// 0x452c90e49fb9903920cc869e46f3a99a4cc1ab04e15e17fcb69d6db5d99386bb, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("66434a73dd23740651adc13748bff7bd75eafcf56d105930aeb54dfb5df56632"),
				}),
			),
			vec![(Location::new(1, Here), 1500000000)],
		),
		// 0x47e59772888893c2e3fb1ec7769a1a50b572fc5e78ece0a7d3c7bfd735164be0, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("9e08d5e702dea8c14de9076c6716b4fffca3fbdf153d1c17c44e2ffdf900356f"),
				}),
			),
			vec![(Location::new(1, Here), 24886835714)],
		),
		// 0x4a3c2e34aa6567499381efa377061264db4121f189f9800922f619cb02d9a86d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3280cc865007934fc03954232e0b463047698b427c507d2450a4d8ee8a608322"),
				}),
			),
			vec![(Location::new(1, Here), 10430000000)],
		),
		// 0x4a773633e5ebd17fdfcc78b0a2ac4e2ce0ce94db4beb74fee34b6c7ec4c5b8ff, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("7eee747715dc111fd6f16a7df6c150c23890af409a8a7e9591baca8784d4b45a"),
				}),
			),
			vec![(Location::new(1, Here), 9600000000)],
		),
		// 0x4ad9237e1bdb7ee1cd2a058d97ebb0abbaf982280994d29cc93133ee9c14a228, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("da03b87a46cb3f6bfdaeadcc1434b8d331aff3b7407514f91e508f8ee0a1202f"),
				}),
			),
			vec![(Location::new(1, Here), 10800000000)],
		),
		// 0x4bfdd44ef64153d43796d3970047a98884f5f2daca59ded7dec95c8af57e2373, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("651c71ec13e43027b75445cb6edaf72ad9231934a606a553228e07219be7e6dc"),
				}),
			),
			vec![(Location::new(1, Here), 300000000)],
		),
		// 0x4def40bdd012474360f2c5aef71a40d8a9a0addda4ee247f6dfc5509a7cbd3f6, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2004))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 171710000000000),
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 599396),
			],
		),
		// 0x4e8faedab51478025e3c1c63b2211360ffae5c0be8600a5522b4193484368380, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("9ad6f68bc1e005bdf3f0d019ced7503e5ada82f7c61cd37af9445d967428ca3f"),
				}),
			),
			vec![(Location::new(1, Here), 4700000000)],
		),
		// 0x4ef9e8d52c70f022bffa365cd737109d144728228405d4f560aff82a9612b6d6, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2030))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 100000000)],
		),
		// 0x4f80e6895bc3cf7e18c0fa4154e9c2ea241fdb76096f887fe1ed896107453821, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("06a514e03a5c587fb423519d695c0aaf50c6e6559fb091469bcbef601c1eca36"),
				}),
			),
			vec![(Location::new(1, Here), 4900000000)],
		),
		// 0x4f950b930ed9ce36b5646509e6ce11aa84c4b146abde37a963e8ae95abb3f08c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("687921b19c5e979388e798bc2abcd45809352fcae1dcb7af031d9cdab2f90011"),
				}),
			),
			vec![(Location::new(1, Here), 29691110580)],
		),
		// 0x50146d2b68fbf9f33f9806b8ec9463ea0064969fd7bbbeff959536baee223c5d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2037))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 930000)],
		),
		// 0x5101e96bb0a45ef2c4fe3911ab49866e9a9ef752015bcbec91c348e0d4ded8c1, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("13cc46475c1b3ce97c83b01d9e324f47f698533fa51103d210dfae2e96fe5fbd"),
				}),
			),
			vec![(Location::new(1, Here), 4720165972)],
		),
		// 0x512c5184a012f2dd44e81c4f7239d4a23a53703ecda91b4e54e5f9fff5f95a81, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("cace42531af9f52edfc06bb216706a094cbad3c393fac3d905c37d4b792f3b4c"),
				}),
			),
			vec![(Location::new(1, Here), 3327997017)],
		),
		// 0x5265fbfcd49b6e1b6f65bd4c789454f4fe4f74643508cebc732d101c7e6f80e2, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2030))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 14190618573151),
				(Location::new(1, Here), 1356280000),
			],
		),
		// 0x529cc1f7fdb10b43cfa778bce760137586889896d967378a78f9b1e8d4068955, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("64288bf0d9a90ca8b77ea805053a488d86fb7e8251bbf51c80556f102f1a7710"),
				}),
			),
			vec![(Location::new(1, Here), 100000000)],
		),
		// 0x55d429d119ff5326575184b47c8769b1378d7fe0f7deafdd03a2199e4243ea84, trapped 3 time(s).
		LegacyTrap::new(3, Location::new(1, Here), vec![(Location::new(1, Here), 30000000)]),
		// 0x562bf29a3d578fb6179f60c3061f7ab69eec4795757362237a1d1490cf51b33f, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("1aed8512599fb54ee887a0539992e48bf8bae4dc8f68aa1179f398f8451dcd03"),
				}),
			),
			vec![(Location::new(1, Here), 16868848843)],
		),
		// 0x578861ae572ede37a362d8335e6d4139171a4c1f47cc21bac10775fcef70ba17, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("90efe50407f866e511e8fe4c6898af2a891a48adf09f8834701fc37cc69ba76e"),
				}),
			),
			vec![(Location::new(1, Here), 17925832363)],
		),
		// 0x5bcefff40da31c8e0dc3110f0bed0c7a6a2f98aa7c3b2e47ca877775283926e9, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("9a90764540e5600fec9c54845056dbd51fe9713c84a0b6c0a9a5a7df7b342824"),
				}),
			),
			vec![(Location::new(1, Here), 52000000000)],
		),
		// 0x5f6c7d24b0a4ea6631f3bc38c3926518961ff4309892567ba807d78c8cf5e704, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2034))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 7216862030633)],
		),
		// 0x6218470dbc05706d8f1ce7bfc89039b41aa12b2294dab3c22cb7d66576e6f1f3, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("7c13f5f6094f645ad31d8035cfebe9a7e39a121dd1d5935b911d87a1919d0c6a"),
				}),
			),
			vec![(Location::new(1, Here), 5888000000)],
		),
		// 0x639a74e1d0e4b53e2bc7b149b6fe127333d5d201d9c4f7673f11a03e17da1062, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("c2a9fa5ab2d3910db503c37118aec09b433224e06317488e6af407fca5ea6c46"),
				}),
			),
			vec![(Location::new(1, Here), 1300000000)],
		),
		// 0x673b7c71cc584e80c3e05f921d7070a3e661681ae6a17a19bec945b2286910c9, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2000))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 500000)],
		),
		// 0x67a033e0c936fad0cfabd1ae98af8bc79b29683b040f2f05831320ddc82ea826, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2034))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 5000)],
		),
		// 0x67d9f31f3d03d86639db1d5a395a92c9ccaf6b5d1f20a191f409b6af1e110c63, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2030))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 1000000000)],
		),
		// 0x6b7d0d8a96a1b521c2001b2fe76303c0b1cb9abc53ddd7155d9df451357318a1, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2046))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 15000000000),
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 599413),
			],
		),
		// 0x6bc652c5d4663114e3582dc9c78cababead483de897113349a08672cad726811, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("ea0db32c491148d3bf2b4cefa830c978b950b542dca5efc054a91d4a7a429e7e"),
				}),
			),
			vec![(Location::new(1, Here), 3200000000)],
		),
		// 0x6d55406c0598ee7c5fad3309baf270baadce43b1af804594f7512501b4a30821, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("4cd12cac3c924d42ca602dabf6dce0b63af32d69be90dc3086b19aefc19e2640"),
				}),
			),
			vec![(Location::new(1, Here), 422201114)],
		),
		// 0x6df9d55b4dd77a002c94543dcaa0a5bd8215841b3e63b1afab149d388592412d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2037))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 999999999)],
		),
		// 0x70c8e48b01674dd2b238ff8c41de05b26eb6b6c1826a847ccf9eb64634abf83a, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(1, X1(Parachain(2032))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 500000)],
		),
		// 0x712551c00a8fe3561bd494267d6bdf2fde6a72b3acf1bd21924ee75dbec12989, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2004))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 10000000000)],
		),
		// 0x71e21ec459a3e27b81c0fce2124505d918c138b7810c1d07d9a908ff9464d16a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("680ed124f374aaee89f2bccf81c3443796dab389e8e80a8d21d49fc66b0fe441"),
				}),
			),
			vec![(Location::new(1, Here), 40621612116)],
		),
		// 0x737968d040011f30921e1db8ace9dcfaec7093f1c8f8897ce0ffa74be9784164, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2011))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 2403500)],
		),
		// 0x754b3e4e0a931e99c0edd6910c02a0b675cdf50956457a5d5613c62a4e773150, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("76bb6854a58be414f8e9fbe4f849e8f5ae45e2c0911275139739760c704c4c18"),
				}),
			),
			vec![(Location::new(1, Here), 362000000)],
		),
		// 0x7629a146547a696f8c65b53f5234f1616b5cf96de53067d3b0b0574664c35cef, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2034))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 130000)],
		),
		// 0x76f460cac6b4454acee09a6031abc814b08f2b13e33db1a71a42f41cc7a124ef, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("400dda6ee983c3a08143b4aa149a539f5438211a655629cd3a0a7a99b975476f"),
				}),
			),
			vec![(Location::new(1, Here), 13351320290)],
		),
		// 0x7926c68bb6325d481e79aabb436bf88ab73d4cd6025081fccead05a5eeb70a24, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("917f4b71c28f02b236183740f4ba1250e69e5efb1afaa3a25d310b40195fd3c7"),
				}),
			),
			vec![(Location::new(1, Here), 4500000000)],
		),
		// 0x79b748c82b41a8acc2f498fd103a71658cf70793d2c5abbd474a818821c0105f, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("c8a3dd652a14c0a23d2871710bc52f3046f6997ca6824bce89a85844cceaf35c"),
				}),
			),
			vec![(Location::new(1, Here), 9320165972)],
		),
		// 0x7ba7d59acef40075c0da0702c8d12e6b5292a24aa562c076bc8a20d8ea05b3b7, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("66434a73dd23740651adc13748bff7bd75eafcf56d105930aeb54dfb5df56632"),
				}),
			),
			vec![(Location::new(1, Here), 10700000000)],
		),
		// 0x7bd4cdd6b3ea3e6b502f662b9c47e8acc5f26e61f70fa3a5dae48eaa23fba022, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("8ccf9aa578e1ebe59a925d270a8f96f8c1fa298f36e7c7f84abfafe1f8d84e2e"),
				}),
			),
			vec![(Location::new(1, Here), 10933254348)],
		),
		// 0x7c6b44fb5df2ae5b2e885ae333e1cf0cb2d7bf225216a519d85ad62c40b540ac, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("a2d0be3ad006a690a69eb1a9650dc6e676e1822d027ec7a1119be5330cc61a18"),
				}),
			),
			vec![(Location::new(1, Here), 4320165972)],
		),
		// 0x82e8a36c8ad02e364ff9e1911cccf2df7e9328fe51ac6a7cd69c28db6dd2751d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2030))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 30686118249564),
				(Location::new(1, Here), 1356280000),
			],
		),
		// 0x83ea2d1bc9551b7aade43697cdad94c0f276c0271e95ee20d3d4dba876ae095b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f2f36afd351d6331649d26919157871952145506d9ab912d86ad1b90f958c91e"),
				}),
			),
			vec![(Location::new(1, Here), 19451617870)],
		),
		// 0x84e8ac3f0a4b090aa56bf27a1d2a6d0fe9a7a7173ad05e102e1f7a14a34aaace, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("e438b39071f19786fe8547aeae138f3fda2967385ffe8f769086599a57198106"),
				}),
			),
			vec![(Location::new(1, Here), 9800000000)],
		),
		// 0x86dd3f2ed627b2c3a234ebfb899aa56101e3c6e1acfaf296667bb26d3df74499, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("52d4d19353a877170fec6047ace8c2b09bb5a0eb1704781139bd05389c47913d"),
				}),
			),
			vec![(Location::new(1, Here), 14541383480)],
		),
		// 0x88f47b2571d7d796b478968ac791a25567677d53cc4f16191b3f059c2a66b62a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("ee92a79760d0480aab1a940b0abab817dfcde83655e4d2c71682ce272b26ef0a"),
				}),
			),
			vec![(Location::new(1, Here), 2528745537)],
		),
		// 0x92c05a8f22d649e00fd68d9163657145d7fb454cbd624e61c2875e7abfbe955d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("fe0eece234b9cf563b383f23c92778e6cf6996fbb5dfe6b282e721c5912f2900"),
				}),
			),
			vec![(Location::new(1, Here), 9900000000)],
		),
		// 0x9360378ac42bb6a076eb91c29a0b90f0f13b7dabb1c2cfb4d228049b2edd7023, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("c48cbd210165097e4955ba0b35553db067e959752d454331835be646b470d15b"),
				}),
			),
			vec![(Location::new(1, Here), 2800000000)],
		),
		// 0x94720972b3a7343aef4b90aa97efa64d3012a60d4105cebbab460de77f90b336, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("83af5a7d564bf1523218e997834b3e4fc3173be633619bf9f19e4a1be89c58e8"),
				}),
			),
			vec![(Location::new(1, Here), 2700000000)],
		),
		// 0x956dd9e9ea0e5aaf0472c8f811706547152b4992f0cafcd5fef171e4f40378a2, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("9afc26100ce47e5836eb7d6a46ace72b0ef5a683da4bc97cf9b494d56364ce54"),
				}),
			),
			vec![(Location::new(1, Here), 40720165972)],
		),
		// 0x9853af1e788db7d38cf14b0a2acba1f60f8da2d0154ab30cf00cc6e5aaedfee0, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("d89f9ab33f457abaed6b5b22fff33b6a970ac9b33ee1b0bcb7a217fb1a091226"),
				}),
			),
			vec![(Location::new(1, Here), 77952221763)],
		),
		// 0x99f36683ace6f973173f0d6d854743cf560cff531c4e577a5494928a48772182, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("487d23431c6992efc0eb8fa14a263a00c4e8d8dfb868495680191a38cbeb203f"),
				}),
			),
			vec![(Location::new(1, Here), 100000000)],
		),
		// 0x9a4882dd824928ee3c522b1413e234dba5666dfcf06011e581f4832b88e66d23, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2040))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(30))), 100000000000),
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 599396),
			],
		),
		// 0x9b83d2be7149f205fe3dfb88dd7dcb7b206981b730e294923319f9abee71d30a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("30eaf3425455d73e0a5494d66fe23eb66a92ff10846493891a35bf378b96c462"),
				}),
			),
			vec![(Location::new(1, Here), 23664820290)],
		),
		// 0x9e1b140d3e224493536ffc776d35d11089ca70f8a976048c9049f3837e635a03, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2046))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 15000000000),
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 899413),
			],
		),
		// 0xa0974978e9708e3b998aa84803422ca2a92f6077fac7a5101dc19e08b04ff180, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("90efe50407f866e511e8fe4c6898af2a891a48adf09f8834701fc37cc69ba76e"),
				}),
			),
			vec![(Location::new(1, Here), 18029839653)],
		),
		// 0xa140a1f3ccab6c1916b39956583af691f3e1735e67c43a2470684c2a6bd5a321, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("fa5d19630bbf46873485d1b4d5fa07a0a401007140bb54755992263018168f47"),
				}),
			),
			vec![(Location::new(1, Here), 99833254348)],
		),
		// 0xa1532829356abd3f0adf1a17e153fc6401e951ad5f5c08817eee28c02e44c548, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("2cb06353e8b649515d6d55c7d18624e0db43e399c6d644c527eec4f8c7fdbb64"),
				}),
			),
			vec![(Location::new(1, Here), 519934117401)],
		),
		// 0xa33fa4e4e1ae6c099b006911fd988d8573b94635552f7576450b3712b54b4c4c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2030))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 800000000)],
		),
		// 0xa4e4bf4c9a59eb7843668444baa1c2fd1e1cb8f1ed720124cfbb47c50893cfe9, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("726ac63a0a6a700ad7e1178fef89a87620bbc152a19f74708defc7f08bbc6556"),
				}),
			),
			vec![(Location::new(1, Here), 9300000000)],
		),
		// 0xa5232117b725ac25df17155745784e2e15402daba47735cc52c0c9a63f6cbf3c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("1ab2cfd9ffcc59c5d51773f82d15251f96d7e54984644539b96fad766d133110"),
				}),
			),
			vec![(Location::new(1, Here), 12683320580)],
		),
		// 0xa535ef23bed65b085a92a7889815bb92414897a8adda269b3b4a66700d8e5f6b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2006))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 9200000000)],
		),
		// 0xa66ac9b10a65be74ca67694e0dd25db9953bbe46e66af6f886f6a8c1999e487a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("84fc49ce30071ea611731838cc7736113c1ec68fbc47119be8a0805066df9b2b"),
				}),
			),
			vec![(Location::new(1, Here), 664320290)],
		),
		// 0xa685a5961a5d4bbb82dc076f758c5d1388218366cfc20eee32c2c17f3b5d2035, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2034))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 1000000000000)],
		),
		// 0xa82755c1f2c2323a33a616ead7242284b7b39c782258b32a9472b3f5a67d2267, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("86fac680df8925f44efc8adc4a020829fdafeafc61dde92effc68ce7d9e8695e"),
				}),
			),
			vec![(Location::new(1, Here), 1800000000)],
		),
		// 0xa8fee4626997a8e58a0345ea6447dfc2a30915dba8c26fc8c35f8eb7e7381cfc, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("20b6109b31c9cb96299d1e136f0dc593073fdbdc0ad37526cf7d01673f3f1c37"),
				}),
			),
			vec![(Location::new(1, Here), 2606226996)],
		),
		// 0xab47f790f40383e377a813ffd91d2ebe3c5df69371130819dea174f7a623d724, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("7e87335b48889bfab7709a86f43dac2545c2a10d41070390087ffb4704d5c37e"),
				}),
			),
			vec![(Location::new(1, Here), 31789774300)],
		),
		// 0xac7fcdd914a8b1593baadc10584c08954df317fae83ab61e7eee7191bffc2cc6, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("2c6a8612cde41a9dfe372d8df9f543052e88668c434ab1f8a77a9194233fa764"),
				}),
			),
			vec![(Location::new(1, Here), 869631473)],
		),
		// 0xae1c6765b8e8265be3e8b10ed5a7f6bc1320a3cefaf93e11b861bc41fa87084f, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2034))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1337))), 500000)],
		),
		// 0xae4f225be3978cf5e84cd91859e88e6198ca1a5e42ca02155ebbe4f195223c5b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("26937ebb63991d6b89b54a77fd387628fd2b01cc2cb93c505593c433be6ae67f"),
				}),
			),
			vec![(Location::new(1, Here), 12798802144)],
		),
		// 0xaededc7018c1b1d460d94be54976bd2d03cb6dd2ccde170f14edbae94c500fd2, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("082f6e956c6a4bd19c131a1033d8d3dcb5d6c745b86295a7b69c1d68231fc02b"),
				}),
			),
			vec![(Location::new(1, Here), 19000000000)],
		),
		// 0xb1c088a6479ce9d9da32c189e1947faefb792328cde5be47e31cc302de584b03, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("961b9248f9577e072e7cf6f978fdc23dbbef38d6224d836f4080744fd7bbe976"),
				}),
			),
			vec![(Location::new(1, Here), 9720165972)],
		),
		// 0xb1c5dd8b50181a7ec3a18d1ec1554d338d2a557b1728f0a4f7524f8626827c27, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("16ae1a3e5523ad5d80479aef8ba81780c6d364cb8b3157528e393674128d2a53"),
				}),
			),
			vec![(Location::new(1, Here), 22890094993)],
		),
		// 0xb30f6217400a0740b2b7ea2dac209d3d9ef7f08afd94d8e65b56caac3be9fbb7, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("1890d343233738d21bfcb1f7afc7b456bb2dc6b3405c91297c839520d9e93356"),
				}),
			),
			vec![(Location::new(1, Here), 99720165972)],
		),
		// 0xb4864b1db59a8703325e3d45c52b48ea91efc9e51c783c9c89a6bfd0817e1f66, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2030))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 300000000),
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 100000),
			],
		),
		// 0xb592e48a83bac3826fb7f0aa281b9c0050fc984c7f81e8b18460461f19cd21b5, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("aaa88ba3d4008f64fff4507d03e8968753116b20700919d97d5ff94e53efc53a"),
				}),
			),
			vec![(Location::new(1, Here), 6564320290)],
		),
		// 0xbc40ad366bf957625d90fa5a50cb57514538f382feffe1169e25b2080067733c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("7acc9e7e2079c6eea6efc3c7a4cc8141b8c956e7db91fe2b219d89ca39d3746d"),
				}),
			),
			vec![(Location::new(1, Here), 19891110580)],
		),
		// 0xbce6433cf91408c2d484983957bbd4c1cf13a1ed0e475fe52950ef20b6f03bd5, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("2e33c5e14a53e874caa8e7c6d30bd20f6c51cda7dafaad1c465ca004fe61a63e"),
				}),
			),
			vec![(Location::new(1, Here), 320165972)],
		),
		// 0xbddf42c36fd53ed49287adb5d0425bf72efa5255b15ea91e0801a56739b6683b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2000))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 298009300000),
				(Location::new(1, Here), 6280000),
			],
		),
		// 0xbe6d9f5da2275a3f9db74db1fdf183ed49c0f775f55bbaa3cd96b5e82d060710, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b23e93974be56dd9fb5e99799ad637089e4b39e287190d18e990faec97187022"),
				}),
			),
			vec![(Location::new(1, Here), 87821953526)],
		),
		// 0xbe9de1ebcbad19739c64480b14a279ec0e71fc27a0a628bf173a2823f5076921, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2012))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 6930000)],
		),
		// 0xbeb65be76aaf4ef09525abcb24f764ad7661d7a5ef677332cc979ca3108ee857, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("4c4860f4e10dccaf0c7aa3f43bfc7b182dd3a4a553ff6e6ea346f07c8df2a21a"),
				}),
			),
			vec![(Location::new(1, Here), 21582205746)],
		),
		// 0xbed1bbf735a8bd232391e5a6ec211a4823325ad0afe267ef44157f3d0004cdc4, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2034))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 10000000000),
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 79396),
			],
		),
		// 0xbeecbad82eaeedb2664897d3b33403d145270934acfd236ad4c8dd7222365d43, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3800f23bfa0098d10317b6a7ba97a5a3192f4f8a349e7f539d6a31f7576ee114"),
				}),
			),
			vec![(Location::new(1, Here), 1844000000)],
		),
		// 0xbf1bacbd3212c13a2ce1100542f8a9d10da4b9fe5f01270e44f5a12048da0095, trapped 1 time(s).
		LegacyTrap::new(3, Location::new(1, Here), vec![(Location::new(1, Here), 16054982)]),
		// 0xbf40213bd6ba6ba51d7c1c20b25794e8ce25e0e3fd6fd5f58fe11265075ddaf1, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("d898ba18e9805140ea872b54ec0239483dba3ec192643a3b1f90e8250698dc69"),
				}),
			),
			vec![(Location::new(1, Here), 23884572178)],
		),
		// 0xc05b29e9b07615d363ab1d166a9a2d1437f4ebccf8c5337bec13f09a5806cb44, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2004))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 100000000000),
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 599396),
			],
		),
		// 0xc0e344502d60b688adad4a5594c4e5327f19a12d1f828e77c62b3273cf64ac20, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("746955df08b41f944845d56941ce96b98cb628173d7de170f7180b34ff90062f"),
				}),
			),
			vec![(Location::new(1, Here), 10000000000)],
		),
		// 0xc1322a61d83c788df6210d93bef485f590a79e20d792c11a93495bd8a23dab64, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("366d5e01cc23bcb413e4abf33b2461af3dbfed3372bff4ebeba6f3b5aa8e5858"),
				}),
			),
			vec![(Location::new(1, Here), 5800000000)],
		),
		// 0xc2a4f369a7447b000543ccf4fe2214e67296cdb6cabca2989e545c276a6c65fc, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2034))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 22219)],
		),
		// 0xc38d2fb2f698e6e7b61f248d7e950525329966e220295cd8b59fc55b39622178, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("9a2c84d031d5352f04c0c44c46a4c8f644a571239098ec29b147b8b8f7e46c14"),
				}),
			),
			vec![(Location::new(1, Here), 9804100000)],
		),
		// 0xc55afdb7512eee8ee1fa16de45dbae723d6f68156aae7d4f8e2c843a8fccca96, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("ac2ef30176d1b74af2303c439be1d02eb08b038f1726c1f57232218a59470837"),
				}),
			),
			vec![(Location::new(1, Here), 29969284348)],
		),
		// 0xc69e69fd6de56dc891595c73c42ce5cfb6f05129aa2eb82896e58f3b4e04aa20, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("0427408a95218fed441f52ee44fa4940f33bfd52d892dd80b5d09d55a998187d"),
				}),
			),
			vec![(Location::new(1, Here), 19820903590)],
		),
		// 0xc7f4813b82b380b5cdc032fac4c1a6bfdb367407ba73e8bd0941218d913bf5da, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("12fe4fbd751992b0d5273262f949f4fedca99f7e5d5737019657722a5da9b176"),
				}),
			),
			vec![(Location::new(1, Here), 19855180580)],
		),
		// 0xc824b0615aabef505459913da91608572c1abd0947dbcaddb5fe10c247390971, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("54289f4f21d8e4bd87b5b6258fd1c892486e58eba518d93ef292cf672bdd1e5d"),
				}),
			),
			vec![(Location::new(1, Here), 8137123235)],
		),
		// 0xc95b4359ef51c317134eeb1bd20015d511d12ccfc35bff6069ac216ef57f23cf, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("e438b39071f19786fe8547aeae138f3fda2967385ffe8f769086599a57198106"),
				}),
			),
			vec![(Location::new(1, Here), 100000000)],
		),
		// 0xcb77b4d0e11bbdd0a8c1716845562d29cbcc518462523ece3be0338e020e8f9f, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2034))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1337))), 930000)],
		),
		// 0xcdac829ea3c0daf37a469c8cd2d403d3dc59333be7f97d21d46a7a85ae210700, trapped 3 time(s).
		LegacyTrap::new(3, Location::new(1, Here), vec![(Location::new(1, Here), 10000000)]),
		// 0xcf1bf0f85e4bde3bad1626e2255b1c751832d6d41aef54218b55182bcbcd61de, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2006))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 47400000000)],
		),
		// 0xcff5826d4638e45007f8359e1196397d6d59fa29ac63d03e000da1e8ca71341e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2040))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 500000000000)],
		),
		// 0xd137e5555f7a49951fc7103ace0fcb919e4cbbccf44e992650f545a3f51cf9e0, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("da1fd53e8c26e30aa0ef55a86f10c356f92efd7e4d6b2bdd93ac4314abd0c311"),
				}),
			),
			vec![(Location::new(1, Here), 13620165972)],
		),
		// 0xd278ecd4e0c5e3a97f608461c361c316a19fa51dbef15b6f23c0c948ebddf95f, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("8093d9e9b6fa7060fd4c91557140bb69f4bebdcf84826486b13efa591acbbe50"),
				}),
			),
			vec![(Location::new(1, Here), 24889774300)],
		),
		// 0xd2e6f78855b5a42f1fe575762294d729ae0d5f9b17add436fe81da035058e7dc, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f64360e2ad6f1e6c0bab7cbb0e6f81afef67781413acbe27dae02a31ba04c863"),
				}),
			),
			vec![(Location::new(1, Here), 10000000000)],
		),
		// 0xd892d479aceef7434d7a6209c4c12ed9b0590bd67c0cf728e8d1678c51e782e2, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("e4f350927bccbe2966339916bbcd852c7c8e7cbe0fdd7ad64d332565ca3aa57b"),
				}),
			),
			vec![(Location::new(1, Here), 25661349900)],
		),
		// 0xdad6a642735e094cf2e5cdcb5a3d1a8a339a7945d95e47d37371667f83b99531, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("9a1e2df9f41c85a4a369b7cdd1e62527423576bd47326a418320a7349e942f1b"),
				}),
			),
			vec![(Location::new(1, Here), 1900000000)],
		),
		// 0xdb0ba3fba897fa5b85e875746e03f48cfe7a02c16d9cad164b3a39bddf1f607e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("7e15dc04d4d79ffbafa47c851502a96a42b597e942d2544e18fef93766bb0174"),
				}),
			),
			vec![(Location::new(1, Here), 93720165972)],
		),
		// 0xdbb93df0e2f23b6a00aa14ad410a0cf61f045b284e0e59551e7eb412dcb815f8, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("80792b0f171104d74b57f8a250fbbc4b0d60bede0f7a2d99be4bfb1757785f5c"),
				}),
			),
			vec![(Location::new(1, Here), 367422373526)],
		),
		// 0xdcced80fdb4a26dceedff7c65d6fc155d3b7384e49a927e6f1c754ef1e64529b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2000))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 1000000),
				(Location::new(1, Here), 80000000),
			],
		),
		// 0xddc1ecdafb9b87addecb15f110a59d1a5d169bd8952352daa5acb4e56f7e0806, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2040))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 1000000000),
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 599396),
			],
		),
		// 0xdea4249f98a0d5c94b213fcbb614972e32108b3e68ade6d949c12d12b4a3cb30, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("ccba123cc29c8e6464bb6d5d51236a1d9b4c5b61b86061850a7e854348332035"),
				}),
			),
			vec![(Location::new(1, Here), 33661828660)],
		),
		// 0xe061a07792d8cf889ac5d508d2a82e6a6191d71cb1bdf066e467b5fb263d71ae, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("7cc27198ce24b7dd1166fa6ff8ef54b538c5501df1e0b72585a305b9d7b2060e"),
				}),
			),
			vec![(Location::new(1, Here), 979047567)],
		),
		// 0xe28ba06aa016ef41ee1ec39336f4781434a546cb6fe0685ad1df1efcbccb7ab7, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("589ac66941bf18d23d0c07837db939ae6c3ff58a4733ecce14c2986b2361071a"),
				}),
			),
			vec![(Location::new(1, Here), 8071678698)],
		),
		// 0xe2e7ec770778066e29db9b08d105bed753ec4a28528383a60ffa5a595cee3af0, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("164783036f49b84f0dc9af26815995cc1664722ad677415cb77405114c2b3f51"),
				}),
			),
			vec![(Location::new(1, Here), 8700000000)],
		),
		// 0xe571c3307b0e8d7c413491c1624b67c0cae2ed4953d36c57958ab82230eaf6aa, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2030))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 600000000)],
		),
		// 0xe714d11deaf37f138364661556f2dac426b1412fcfaf8b67c224086b6db4ee06, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("c44645bc63f1612eb19b5ca1eca806e943d6146bdb0775d62f5f42bf26da6d2c"),
				}),
			),
			vec![(Location::new(1, Here), 1324537870)],
		),
		// 0xe8befcf28792818866ccfc07ae40955e8b9e5e509da6e6901536fa3d359ce81b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("9812c892c032d2068d31cee768b871e997c9152d672c5b8496156e9e1a170960"),
				}),
			),
			vec![(Location::new(1, Here), 720165972)],
		),
		// 0xe9087150ad164b54f80abbac91e500dbf47d46c0c13dd2f19236248dbfd61a17, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2031))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1337))), 9930000)],
		),
		// 0xecb4fdc9aa57a4a984b5d9dfe6932172629addbae52139926594075d3245feed, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2040))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(30))), 1000000000000),
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 599396),
			],
		),
		// 0xecdc0f27b81bba8fa1894eeb6f8a3526618f1c1103b18af8cffe88f1eb9e983a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2034))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 1000000000),
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 9396),
			],
		),
		// 0xee5bc74e8251b65788379227e4ff0379ac1e4090378e865210eea566cf5bdfd0, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("4448102afad4458666bedda763a42448b07739eb6a2958bbd83e77a4ceb33a03"),
				}),
			),
			vec![(Location::new(1, Here), 320165972)],
		),
		// 0xee96ed77ecd42cd8601348da5ace3c0e92807180365f4408903dc5762db8feab, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("903d92245d2502cfe923d7aa10196aee99c0ae4d54f95faecdf3e9bc08b60119"),
				}),
			),
			vec![(Location::new(1, Here), 19500000000)],
		),
		// 0xf0c8eccaf4bc5be4fac2851a2bb637141a9749fd8b3b5e1f8438909d9fb6dca8, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2034))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 500000)],
		),
		// 0xf1c61cf86f87a4ec0dcb44a8a0303382d0f11ed433d714ab47c638e8eb4df218, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2046))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 15000000000),
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(1984))), 70000),
			],
		),
		// 0xf2e50c0d06ac50654c04c0605d73957870cc8f97f3cd3921f718eef5304e715b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("eebc6de853a1c0754b638b07b46967d832c33d2c188541aed37f5cb9f152c700"),
				}),
			),
			vec![(Location::new(1, Here), 9902867880)],
		),
		// 0xf4b85b59fa0a971b6ea664beb19107e5d439b7142e1c9ef4534138bfb2c59b5f, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2004))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 1000000000)],
		),
		// 0xf6834c32061c54c4119968e2d7e895ea1770aa78867e7bc2e9060bce216e033a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("0ade4a1f1f88596a48b2c9070a6ee7b4135dfed18ccbbfc8e521e984d8498f21"),
				}),
			),
			vec![(Location::new(1, Here), 7800000000)],
		),
		// 0xf6893d5e6e63c335f37dd2a0b9ea2804a46b927206fd9db45fdc05c79196fb0a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("a0160030ba577ad80e739b18a83382ad253f3d8839483a951319a1cd9085575b"),
				}),
			),
			vec![(Location::new(1, Here), 4200000000)],
		),
		// 0xf8bd3f65c5ba09f5c19c11856c13813a5e5fa2272bf17cd3619f85e2837849ce, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("ecff543f4ab7a77d0fb7e84fdc39780677d4552066053c47f0f60f5b0c79c12c"),
				}),
			),
			vec![(Location::new(1, Here), 10581462638)],
		),
		// 0xfef3965a13dc019bb8f12f780bf67471b0ac472b7d00f5cca6c618c30675a0f6, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("362ef3c200ec512ac41b740d7cfebe64bcf31f0ecead103d964557e9494a4211"),
				}),
			),
			vec![(Location::new(1, Here), 34744320290)],
		),
		// 0xff9182bac6e740eb543f6a62a70acbdd31f95d4951123f07bbe05f58a5df76f0, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2030))),
			vec![
				(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 287508360843437),
				(Location::new(1, Here), 1356280000),
			],
		),
		// 0xffe0994e60c6ef9692fa0b6a47006b4c49e8b3304bd018787e6a0c830b61de07, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(1, X1(Parachain(2006))),
			vec![(Location::new(0, X2(PalletInstance(50), GeneralIndex(23))), 1000000000)],
		),
	]
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The keys of the traps of [`legacy_asset_traps`] on chain, in the same order.
	const HASHES: [[u8; 32]; 179] = [
		hex_literal::hex!("01ba2f9961ed59c16087b1bc4847ec735c75130822c4caacc392305061b5d26a"),
		hex_literal::hex!("04971bf322dbefb455852f22a6f7d04675ae3c9418de9226e0463b01b0779941"),
		hex_literal::hex!("062bfcee61ef2958924f70765615b641ac696c72bb844dea429fb0621ae46ca4"),
		hex_literal::hex!("077fee4a63665d81c91f42062d55ac164361352bfb98e42f883ca614d736ca74"),
		hex_literal::hex!("0a6b346ad273d1745270178e57fb52d8c6762353c509057f334c149fed0072f3"),
		hex_literal::hex!("0adc688238edce2ee731fce786ca92308da70c1febbf480566cb13cd94d50df4"),
		hex_literal::hex!("0d614eda05acc992ecea64319a9bec5cbf116680dfc68a5516486735e9773f25"),
		hex_literal::hex!("0da9af9d6b0c9a9f253a65fc71b155171efc57832b5b9c13d85362e3ed563a62"),
		hex_literal::hex!("0e10fec3d3da2c30bb0b537f2860968891a8553514135caadb12deb212f0d167"),
		hex_literal::hex!("0f1f29fa0f22c217629a2bd8cbbc7c58532c969aae51b0bc24e4a4b7f489d86e"),
		hex_literal::hex!("10ac98d6ec7e5ad78e36034dac209ac2756a5a30969d4d94f590ac9a77067e6d"),
		hex_literal::hex!("1129c5d68682f983caa85c1a3eb41cb50c6caaa9ebd2f3cc5409526871adf474"),
		hex_literal::hex!("169b506949ea07851ffaeeab9ad67d02a9452632e0eecf4c87c267fbb032eb43"),
		hex_literal::hex!("19a3f0b12a016575bc9852da3087a83a921b86d049663817352f734f72cb6392"),
		hex_literal::hex!("19c7d322a76b0b10633b8412d808fac5331482e5225192113b4554c89e6af06c"),
		hex_literal::hex!("1a73a918b39940e684ed59d13f727596ce59e749fac9fd0cf6bb0b11fbee0b0e"),
		hex_literal::hex!("1a84db7d225c9f7c465ea2cea20a10e9db1eda518294abdde468a020bc2c88c8"),
		hex_literal::hex!("1d1a5b208137b65ec6bb34f9c1088bfb16e682d16204e1bf48c85b3496ed202a"),
		hex_literal::hex!("1f8833e6115c1927773250f85fd611314826c0235e0c97c96cc79c3d40c84a8c"),
		hex_literal::hex!("238e2a3e2ffb3ea2be2885b740f0ad7822c9e7e08511832b52c42ced93fb58f8"),
		hex_literal::hex!("2415e788c585406b7be51b28a18b725e25c5da7f1cd03d3d7a52c1a39a53403b"),
		hex_literal::hex!("24ab8627425eebbda95a7887854e3f3afe38f866a2792011b4e29cde2240b548"),
		hex_literal::hex!("2dfea8751c8a594d9fc4a1f6e2bafc209f1e8d519b1c0c6da81f00ce01be8fde"),
		hex_literal::hex!("2e23f2888abdc6d83856cad1e06c028a5f2e883f238ae43f60506bb3e0626408"),
		hex_literal::hex!("2eada512321c2fabe59a9f5315bd0a000ec57d664f34ea6f9a772ace0a4f05e6"),
		hex_literal::hex!("2f177a27e2876ede78b5a2acd29b87e65b1042b08d2d6ea79a0a0d24dafa99f5"),
		hex_literal::hex!("305c3f881010f4bcceca0af9915484fa2fcd69a422bebf2a7bb4709288c26143"),
		hex_literal::hex!("3320dfdb1519628281ea0abdbc5bb379d900b38b7391b4f1ea84cd4446f0d057"),
		hex_literal::hex!("33d16a1c09c67611144717307692d432ba6970040f61aabde38775e727fbdc70"),
		hex_literal::hex!("3575a5a807b944ce54340dc0888b826ad65847edb7b1534e5f93f3b87cd262d2"),
		hex_literal::hex!("36e8aceb342f55d7174440d14125f661ac917a11a9bf85084dc2ac08231e1522"),
		hex_literal::hex!("3764bf02cfb5b903645b2ec7c9f26426b5c52f5f19a25212a01cbbd94ade43c1"),
		hex_literal::hex!("3790379359a037dc47b81889e7587f88cf74b3510471c10bd9a0bfe77e8a4071"),
		hex_literal::hex!("37f3609b833173c3faec4d23dad22dbb3f4ada2d307227fd60e3216050765757"),
		hex_literal::hex!("3874a489601a90ae389052d5a6e98148e81511deec816e19a0baa81b4ca57d96"),
		hex_literal::hex!("389bfe379088fee564260bbec54ffa32582d0863a4a8f48c84c905fb33c826d9"),
		hex_literal::hex!("39e55061ebefb45dfabfcce497f67c3dd63872224f96a21a285f1a524b3a74de"),
		hex_literal::hex!("3ab96ea3ae32bccd84f7aba488520943fda0e79faaa5723e3dd184886da6dfac"),
		hex_literal::hex!("3ad740008f50acbe5a11b044def83c0e932e804e765f662af1b641b6a8523e4a"),
		hex_literal::hex!("3c4213872bbb6deb5dff92207421f78ea2c2f29eb8266539c5412f6178195c58"),
		hex_literal::hex!("3ccc6d924f480ece13d8e588e1d353709719c88d783bce31a1628ffd6bcdedfd"),
		hex_literal::hex!("3d8e3e5489378dac4f87725e896db0847f8016f4323959328b2d64886ed4b00c"),
		hex_literal::hex!("3f36cbfdca7fbf3857ad4932056c7e6f0b239b2998c7aa705e0606d87f761658"),
		hex_literal::hex!("3f7106cb25bcf1bcb3a5c2778ad88470db7954dbaa434b3065eb19b2bc0f53ce"),
		hex_literal::hex!("40f7df749770c910f998499f5e4965c38b8cdfdf3d42a252867db27a1f9c9eb7"),
		hex_literal::hex!("424723beb96e2787d99ae0a4fb7fb4e0c1817411044fcb8892e5cb3cc820c262"),
		hex_literal::hex!("441f66febb90fb148ce2f6e68d694e06b618f077a4418067f054299675a7df2e"),
		hex_literal::hex!("452c90e49fb9903920cc869e46f3a99a4cc1ab04e15e17fcb69d6db5d99386bb"),
		hex_literal::hex!("47e59772888893c2e3fb1ec7769a1a50b572fc5e78ece0a7d3c7bfd735164be0"),
		hex_literal::hex!("4a3c2e34aa6567499381efa377061264db4121f189f9800922f619cb02d9a86d"),
		hex_literal::hex!("4a773633e5ebd17fdfcc78b0a2ac4e2ce0ce94db4beb74fee34b6c7ec4c5b8ff"),
		hex_literal::hex!("4ad9237e1bdb7ee1cd2a058d97ebb0abbaf982280994d29cc93133ee9c14a228"),
		hex_literal::hex!("4bfdd44ef64153d43796d3970047a98884f5f2daca59ded7dec95c8af57e2373"),
		hex_literal::hex!("4def40bdd012474360f2c5aef71a40d8a9a0addda4ee247f6dfc5509a7cbd3f6"),
		hex_literal::hex!("4e8faedab51478025e3c1c63b2211360ffae5c0be8600a5522b4193484368380"),
		hex_literal::hex!("4ef9e8d52c70f022bffa365cd737109d144728228405d4f560aff82a9612b6d6"),
		hex_literal::hex!("4f80e6895bc3cf7e18c0fa4154e9c2ea241fdb76096f887fe1ed896107453821"),
		hex_literal::hex!("4f950b930ed9ce36b5646509e6ce11aa84c4b146abde37a963e8ae95abb3f08c"),
		hex_literal::hex!("50146d2b68fbf9f33f9806b8ec9463ea0064969fd7bbbeff959536baee223c5d"),
		hex_literal::hex!("5101e96bb0a45ef2c4fe3911ab49866e9a9ef752015bcbec91c348e0d4ded8c1"),
		hex_literal::hex!("512c5184a012f2dd44e81c4f7239d4a23a53703ecda91b4e54e5f9fff5f95a81"),
		hex_literal::hex!("5265fbfcd49b6e1b6f65bd4c789454f4fe4f74643508cebc732d101c7e6f80e2"),
		hex_literal::hex!("529cc1f7fdb10b43cfa778bce760137586889896d967378a78f9b1e8d4068955"),
		hex_literal::hex!("55d429d119ff5326575184b47c8769b1378d7fe0f7deafdd03a2199e4243ea84"),
		hex_literal::hex!("562bf29a3d578fb6179f60c3061f7ab69eec4795757362237a1d1490cf51b33f"),
		hex_literal::hex!("578861ae572ede37a362d8335e6d4139171a4c1f47cc21bac10775fcef70ba17"),
		hex_literal::hex!("5bcefff40da31c8e0dc3110f0bed0c7a6a2f98aa7c3b2e47ca877775283926e9"),
		hex_literal::hex!("5f6c7d24b0a4ea6631f3bc38c3926518961ff4309892567ba807d78c8cf5e704"),
		hex_literal::hex!("6218470dbc05706d8f1ce7bfc89039b41aa12b2294dab3c22cb7d66576e6f1f3"),
		hex_literal::hex!("639a74e1d0e4b53e2bc7b149b6fe127333d5d201d9c4f7673f11a03e17da1062"),
		hex_literal::hex!("673b7c71cc584e80c3e05f921d7070a3e661681ae6a17a19bec945b2286910c9"),
		hex_literal::hex!("67a033e0c936fad0cfabd1ae98af8bc79b29683b040f2f05831320ddc82ea826"),
		hex_literal::hex!("67d9f31f3d03d86639db1d5a395a92c9ccaf6b5d1f20a191f409b6af1e110c63"),
		hex_literal::hex!("6b7d0d8a96a1b521c2001b2fe76303c0b1cb9abc53ddd7155d9df451357318a1"),
		hex_literal::hex!("6bc652c5d4663114e3582dc9c78cababead483de897113349a08672cad726811"),
		hex_literal::hex!("6d55406c0598ee7c5fad3309baf270baadce43b1af804594f7512501b4a30821"),
		hex_literal::hex!("6df9d55b4dd77a002c94543dcaa0a5bd8215841b3e63b1afab149d388592412d"),
		hex_literal::hex!("70c8e48b01674dd2b238ff8c41de05b26eb6b6c1826a847ccf9eb64634abf83a"),
		hex_literal::hex!("712551c00a8fe3561bd494267d6bdf2fde6a72b3acf1bd21924ee75dbec12989"),
		hex_literal::hex!("71e21ec459a3e27b81c0fce2124505d918c138b7810c1d07d9a908ff9464d16a"),
		hex_literal::hex!("737968d040011f30921e1db8ace9dcfaec7093f1c8f8897ce0ffa74be9784164"),
		hex_literal::hex!("754b3e4e0a931e99c0edd6910c02a0b675cdf50956457a5d5613c62a4e773150"),
		hex_literal::hex!("7629a146547a696f8c65b53f5234f1616b5cf96de53067d3b0b0574664c35cef"),
		hex_literal::hex!("76f460cac6b4454acee09a6031abc814b08f2b13e33db1a71a42f41cc7a124ef"),
		hex_literal::hex!("7926c68bb6325d481e79aabb436bf88ab73d4cd6025081fccead05a5eeb70a24"),
		hex_literal::hex!("79b748c82b41a8acc2f498fd103a71658cf70793d2c5abbd474a818821c0105f"),
		hex_literal::hex!("7ba7d59acef40075c0da0702c8d12e6b5292a24aa562c076bc8a20d8ea05b3b7"),
		hex_literal::hex!("7bd4cdd6b3ea3e6b502f662b9c47e8acc5f26e61f70fa3a5dae48eaa23fba022"),
		hex_literal::hex!("7c6b44fb5df2ae5b2e885ae333e1cf0cb2d7bf225216a519d85ad62c40b540ac"),
		hex_literal::hex!("82e8a36c8ad02e364ff9e1911cccf2df7e9328fe51ac6a7cd69c28db6dd2751d"),
		hex_literal::hex!("83ea2d1bc9551b7aade43697cdad94c0f276c0271e95ee20d3d4dba876ae095b"),
		hex_literal::hex!("84e8ac3f0a4b090aa56bf27a1d2a6d0fe9a7a7173ad05e102e1f7a14a34aaace"),
		hex_literal::hex!("86dd3f2ed627b2c3a234ebfb899aa56101e3c6e1acfaf296667bb26d3df74499"),
		hex_literal::hex!("88f47b2571d7d796b478968ac791a25567677d53cc4f16191b3f059c2a66b62a"),
		hex_literal::hex!("92c05a8f22d649e00fd68d9163657145d7fb454cbd624e61c2875e7abfbe955d"),
		hex_literal::hex!("9360378ac42bb6a076eb91c29a0b90f0f13b7dabb1c2cfb4d228049b2edd7023"),
		hex_literal::hex!("94720972b3a7343aef4b90aa97efa64d3012a60d4105cebbab460de77f90b336"),
		hex_literal::hex!("956dd9e9ea0e5aaf0472c8f811706547152b4992f0cafcd5fef171e4f40378a2"),
		hex_literal::hex!("9853af1e788db7d38cf14b0a2acba1f60f8da2d0154ab30cf00cc6e5aaedfee0"),
		hex_literal::hex!("99f36683ace6f973173f0d6d854743cf560cff531c4e577a5494928a48772182"),
		hex_literal::hex!("9a4882dd824928ee3c522b1413e234dba5666dfcf06011e581f4832b88e66d23"),
		hex_literal::hex!("9b83d2be7149f205fe3dfb88dd7dcb7b206981b730e294923319f9abee71d30a"),
		hex_literal::hex!("9e1b140d3e224493536ffc776d35d11089ca70f8a976048c9049f3837e635a03"),
		hex_literal::hex!("a0974978e9708e3b998aa84803422ca2a92f6077fac7a5101dc19e08b04ff180"),
		hex_literal::hex!("a140a1f3ccab6c1916b39956583af691f3e1735e67c43a2470684c2a6bd5a321"),
		hex_literal::hex!("a1532829356abd3f0adf1a17e153fc6401e951ad5f5c08817eee28c02e44c548"),
		hex_literal::hex!("a33fa4e4e1ae6c099b006911fd988d8573b94635552f7576450b3712b54b4c4c"),
		hex_literal::hex!("a4e4bf4c9a59eb7843668444baa1c2fd1e1cb8f1ed720124cfbb47c50893cfe9"),
		hex_literal::hex!("a5232117b725ac25df17155745784e2e15402daba47735cc52c0c9a63f6cbf3c"),
		hex_literal::hex!("a535ef23bed65b085a92a7889815bb92414897a8adda269b3b4a66700d8e5f6b"),
		hex_literal::hex!("a66ac9b10a65be74ca67694e0dd25db9953bbe46e66af6f886f6a8c1999e487a"),
		hex_literal::hex!("a685a5961a5d4bbb82dc076f758c5d1388218366cfc20eee32c2c17f3b5d2035"),
		hex_literal::hex!("a82755c1f2c2323a33a616ead7242284b7b39c782258b32a9472b3f5a67d2267"),
		hex_literal::hex!("a8fee4626997a8e58a0345ea6447dfc2a30915dba8c26fc8c35f8eb7e7381cfc"),
		hex_literal::hex!("ab47f790f40383e377a813ffd91d2ebe3c5df69371130819dea174f7a623d724"),
		hex_literal::hex!("ac7fcdd914a8b1593baadc10584c08954df317fae83ab61e7eee7191bffc2cc6"),
		hex_literal::hex!("ae1c6765b8e8265be3e8b10ed5a7f6bc1320a3cefaf93e11b861bc41fa87084f"),
		hex_literal::hex!("ae4f225be3978cf5e84cd91859e88e6198ca1a5e42ca02155ebbe4f195223c5b"),
		hex_literal::hex!("aededc7018c1b1d460d94be54976bd2d03cb6dd2ccde170f14edbae94c500fd2"),
		hex_literal::hex!("b1c088a6479ce9d9da32c189e1947faefb792328cde5be47e31cc302de584b03"),
		hex_literal::hex!("b1c5dd8b50181a7ec3a18d1ec1554d338d2a557b1728f0a4f7524f8626827c27"),
		hex_literal::hex!("b30f6217400a0740b2b7ea2dac209d3d9ef7f08afd94d8e65b56caac3be9fbb7"),
		hex_literal::hex!("b4864b1db59a8703325e3d45c52b48ea91efc9e51c783c9c89a6bfd0817e1f66"),
		hex_literal::hex!("b592e48a83bac3826fb7f0aa281b9c0050fc984c7f81e8b18460461f19cd21b5"),
		hex_literal::hex!("bc40ad366bf957625d90fa5a50cb57514538f382feffe1169e25b2080067733c"),
		hex_literal::hex!("bce6433cf91408c2d484983957bbd4c1cf13a1ed0e475fe52950ef20b6f03bd5"),
		hex_literal::hex!("bddf42c36fd53ed49287adb5d0425bf72efa5255b15ea91e0801a56739b6683b"),
		hex_literal::hex!("be6d9f5da2275a3f9db74db1fdf183ed49c0f775f55bbaa3cd96b5e82d060710"),
		hex_literal::hex!("be9de1ebcbad19739c64480b14a279ec0e71fc27a0a628bf173a2823f5076921"),
		hex_literal::hex!("beb65be76aaf4ef09525abcb24f764ad7661d7a5ef677332cc979ca3108ee857"),
		hex_literal::hex!("bed1bbf735a8bd232391e5a6ec211a4823325ad0afe267ef44157f3d0004cdc4"),
		hex_literal::hex!("beecbad82eaeedb2664897d3b33403d145270934acfd236ad4c8dd7222365d43"),
		hex_literal::hex!("bf1bacbd3212c13a2ce1100542f8a9d10da4b9fe5f01270e44f5a12048da0095"),
		hex_literal::hex!("bf40213bd6ba6ba51d7c1c20b25794e8ce25e0e3fd6fd5f58fe11265075ddaf1"),
		hex_literal::hex!("c05b29e9b07615d363ab1d166a9a2d1437f4ebccf8c5337bec13f09a5806cb44"),
		hex_literal::hex!("c0e344502d60b688adad4a5594c4e5327f19a12d1f828e77c62b3273cf64ac20"),
		hex_literal::hex!("c1322a61d83c788df6210d93bef485f590a79e20d792c11a93495bd8a23dab64"),
		hex_literal::hex!("c2a4f369a7447b000543ccf4fe2214e67296cdb6cabca2989e545c276a6c65fc"),
		hex_literal::hex!("c38d2fb2f698e6e7b61f248d7e950525329966e220295cd8b59fc55b39622178"),
		hex_literal::hex!("c55afdb7512eee8ee1fa16de45dbae723d6f68156aae7d4f8e2c843a8fccca96"),
		hex_literal::hex!("c69e69fd6de56dc891595c73c42ce5cfb6f05129aa2eb82896e58f3b4e04aa20"),
		hex_literal::hex!("c7f4813b82b380b5cdc032fac4c1a6bfdb367407ba73e8bd0941218d913bf5da"),
		hex_literal::hex!("c824b0615aabef505459913da91608572c1abd0947dbcaddb5fe10c247390971"),
		hex_literal::hex!("c95b4359ef51c317134eeb1bd20015d511d12ccfc35bff6069ac216ef57f23cf"),
		hex_literal::hex!("cb77b4d0e11bbdd0a8c1716845562d29cbcc518462523ece3be0338e020e8f9f"),
		hex_literal::hex!("cdac829ea3c0daf37a469c8cd2d403d3dc59333be7f97d21d46a7a85ae210700"),
		hex_literal::hex!("cf1bf0f85e4bde3bad1626e2255b1c751832d6d41aef54218b55182bcbcd61de"),
		hex_literal::hex!("cff5826d4638e45007f8359e1196397d6d59fa29ac63d03e000da1e8ca71341e"),
		hex_literal::hex!("d137e5555f7a49951fc7103ace0fcb919e4cbbccf44e992650f545a3f51cf9e0"),
		hex_literal::hex!("d278ecd4e0c5e3a97f608461c361c316a19fa51dbef15b6f23c0c948ebddf95f"),
		hex_literal::hex!("d2e6f78855b5a42f1fe575762294d729ae0d5f9b17add436fe81da035058e7dc"),
		hex_literal::hex!("d892d479aceef7434d7a6209c4c12ed9b0590bd67c0cf728e8d1678c51e782e2"),
		hex_literal::hex!("dad6a642735e094cf2e5cdcb5a3d1a8a339a7945d95e47d37371667f83b99531"),
		hex_literal::hex!("db0ba3fba897fa5b85e875746e03f48cfe7a02c16d9cad164b3a39bddf1f607e"),
		hex_literal::hex!("dbb93df0e2f23b6a00aa14ad410a0cf61f045b284e0e59551e7eb412dcb815f8"),
		hex_literal::hex!("dcced80fdb4a26dceedff7c65d6fc155d3b7384e49a927e6f1c754ef1e64529b"),
		hex_literal::hex!("ddc1ecdafb9b87addecb15f110a59d1a5d169bd8952352daa5acb4e56f7e0806"),
		hex_literal::hex!("dea4249f98a0d5c94b213fcbb614972e32108b3e68ade6d949c12d12b4a3cb30"),
		hex_literal::hex!("e061a07792d8cf889ac5d508d2a82e6a6191d71cb1bdf066e467b5fb263d71ae"),
		hex_literal::hex!("e28ba06aa016ef41ee1ec39336f4781434a546cb6fe0685ad1df1efcbccb7ab7"),
		hex_literal::hex!("e2e7ec770778066e29db9b08d105bed753ec4a28528383a60ffa5a595cee3af0"),
		hex_literal::hex!("e571c3307b0e8d7c413491c1624b67c0cae2ed4953d36c57958ab82230eaf6aa"),
		hex_literal::hex!("e714d11deaf37f138364661556f2dac426b1412fcfaf8b67c224086b6db4ee06"),
		hex_literal::hex!("e8befcf28792818866ccfc07ae40955e8b9e5e509da6e6901536fa3d359ce81b"),
		hex_literal::hex!("e9087150ad164b54f80abbac91e500dbf47d46c0c13dd2f19236248dbfd61a17"),
		hex_literal::hex!("ecb4fdc9aa57a4a984b5d9dfe6932172629addbae52139926594075d3245feed"),
		hex_literal::hex!("ecdc0f27b81bba8fa1894eeb6f8a3526618f1c1103b18af8cffe88f1eb9e983a"),
		hex_literal::hex!("ee5bc74e8251b65788379227e4ff0379ac1e4090378e865210eea566cf5bdfd0"),
		hex_literal::hex!("ee96ed77ecd42cd8601348da5ace3c0e92807180365f4408903dc5762db8feab"),
		hex_literal::hex!("f0c8eccaf4bc5be4fac2851a2bb637141a9749fd8b3b5e1f8438909d9fb6dca8"),
		hex_literal::hex!("f1c61cf86f87a4ec0dcb44a8a0303382d0f11ed433d714ab47c638e8eb4df218"),
		hex_literal::hex!("f2e50c0d06ac50654c04c0605d73957870cc8f97f3cd3921f718eef5304e715b"),
		hex_literal::hex!("f4b85b59fa0a971b6ea664beb19107e5d439b7142e1c9ef4534138bfb2c59b5f"),
		hex_literal::hex!("f6834c32061c54c4119968e2d7e895ea1770aa78867e7bc2e9060bce216e033a"),
		hex_literal::hex!("f6893d5e6e63c335f37dd2a0b9ea2804a46b927206fd9db45fdc05c79196fb0a"),
		hex_literal::hex!("f8bd3f65c5ba09f5c19c11856c13813a5e5fa2272bf17cd3619f85e2837849ce"),
		hex_literal::hex!("fef3965a13dc019bb8f12f780bf67471b0ac472b7d00f5cca6c618c30675a0f6"),
		hex_literal::hex!("ff9182bac6e740eb543f6a62a70acbdd31f95d4951123f07bbe05f58a5df76f0"),
		hex_literal::hex!("ffe0994e60c6ef9692fa0b6a47006b4c49e8b3304bd018787e6a0c830b61de07"),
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
