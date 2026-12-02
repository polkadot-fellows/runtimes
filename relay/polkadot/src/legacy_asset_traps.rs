// Generated from the asset traps and `AssetsTrapped` events on chain. Do not edit.

//! The asset traps created before XCM v4, for `xcm_storage_migration::AssetTrapsStage`.

use alloc::{vec, vec::Vec};
use hex_literal::hex;
use xcm::v3::{Junction::*, Junctions::*, Location, NetworkId};
use xcm_storage_migration::LegacyTrap;

/// The 390 asset traps created before XCM v4 (2184 times assets were trapped).
pub struct LegacyAssetTraps;
impl frame_support::traits::Get<Vec<LegacyTrap>> for LegacyAssetTraps {
	fn get() -> Vec<LegacyTrap> {
		legacy_asset_traps()
	}
}

fn legacy_asset_traps() -> Vec<LegacyTrap> {
	vec![
		// 0x00d8dc46c50b153dab956056fcbbede7e8c22bbd4091b6b0b6fb48383ffcb260, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("1216bf9e9ff76b27207c011c68e11b47de7d48ab607e3595e10c1a2104cf1f69"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x01003dabc98a99e4939bdad3ea48bea3f6e990c24e247102c1be91ee690f8a97, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("682ce66ee0f4c766f5db65743401afa2b72a306d4cfcdc05d634974ec4df687f"),
				}),
			),
			vec![(Location::new(0, Here), 248000000)],
		),
		// 0x01a9c142706cc11d100424c808128c39c72a0e5d4b1e20fee11ad0f432d56bf9, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("4cae8cebf6d158269f5a659bb129093b2a57cb7dafd8d69f5a68bb3ad8953113"),
				}),
			),
			vec![(Location::new(0, Here), 10201989240)],
		),
		// 0x01f66979fa09c01f8f20d491c15244e21f2cfeef7487183a06c4d0f803cc0a58, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2030))),
			vec![(Location::new(0, Here), 242995771)],
		),
		// 0x036ba2bfddd0a587e505d6dc4131d7b929c262ffbab03bebb8265dce50161beb, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("debb663657acdc41c82bfcf2d7653cd06f8136c7b01a7da9e308a4bec03f5a12"),
				}),
			),
			vec![(Location::new(0, Here), 1010000000)],
		),
		// 0x043c13eed1e2beaa469e05b91a31b51a7567285226aabd77e1cc628455949cbd, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("0c178d808c98ee0050184f83656c06ca71c779637f2638165c707cdfc70ea711"),
				}),
			),
			vec![(Location::new(0, Here), 1100000000)],
		),
		// 0x059e9a2c1e35dfe91f25df58e7dc7075605b2a4d9e84856f5eef93c3244a8848, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("4c15078db132f019b764f7ca2c21548d68dc5818f4f098b8ebd62b1736e01474"),
				}),
			),
			vec![(Location::new(0, Here), 12500000000)],
		),
		// 0x062cf75258d902306cd99f9478608d2eab4ca34a28a45790b5995aec0fae2259, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("629f6a8a36e0d05111f8bcbed2ecadcc924a31bd154a25325f56d7216408cd6e"),
				}),
			),
			vec![(Location::new(0, Here), 18156106881)],
		),
		// 0x0743de1d7ae83c57598c13d27c482d9dc44b0a0116d2ea6ef6f369f865e4163e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3ee875105fb4fac63ee77b393efd6e4c3da13c67354b0953d40d63762f9ced79"),
				}),
			),
			vec![(Location::new(0, Here), 150000000000)],
		),
		// 0x08b76ae7c41629ea9cfd8bfda78938d50a917c1725920c252d86309b65d04d2b, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 1682706064)],
		),
		// 0x0936e83229581b0f712cbeb817f822070a6aea0738dd378216ccde72d4ce89cc, trapped 3 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2032))),
			vec![(Location::new(0, Here), 1000000)],
		),
		// 0x0a374eb19f6685eadcbf5c9f6e8ab7ecd4ca51d7a92ee329923586d08dcb4c0f, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("bec99914a6559aad82f8bee3d4d618628be578368c96d88b0adc334169ed7b2d"),
				}),
			),
			vec![(Location::new(0, Here), 4264000000)],
		),
		// 0x0bae987157bfd73dc04a16432b104769cfc679fc9f429d909cff6fdcc47764f9, trapped 3 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14888120)],
		),
		// 0x0c169977508b5a19e3468a48a7a93083fa4709efbe77fc6b966dbadacbbd2f18, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 13627954)],
		),
		// 0x0c44f979c5ed4577cdd62a08df80aa262520b670578893f8300766db5d6ef030, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 10000000)],
		),
		// 0x0cd451bdd05d2e7dd790b97de77b946459202755950867239a445a5641d2d18c, trapped 276 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14401038)],
		),
		// 0x0d6177685df0754ffb02ad86234c9625d8bb3830f32f123407e81ce825ec8f14, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("10d713be9a63c4ffc9ea41c3cd469c8acf8324e5071767e7f84a0a40636b4d47"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0x0dedc74ca8c7d431a367d071721857b07f225e846faaed5cfeecdf04f8a6f4ff, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b8e6d576a3c45696f14012a42d9d49d11624499d8df519b26eac6514360b0d45"),
				}),
			),
			vec![(Location::new(0, Here), 10300000000)],
		),
		// 0x0df3fa4dfc7cce78a20e85a1a6cdf66046cead0be0182b9dff076377e248db01, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("52ca9f944385b25a53b6203c3b1d184b6a4807de92dd073f6488473e747c712e"),
				}),
			),
			vec![(Location::new(0, Here), 2000000000)],
		),
		// 0x0e6951594b2ef6fdfb2073d98e3901d7e50588f75a70a22e54b0ec5c9328a94f, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("88101feddf71bf58d9068dda341f3af5d45f0500b08fe3d0dfa6fe8cec3a5e19"),
				}),
			),
			vec![(Location::new(0, Here), 3035930000)],
		),
		// 0x0ec024afd31c4c8722516cf36b59ac0d1ad0d1d29f16252735fb1ba6070a6bb6, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("7e5b939e4a6e557789944ff0e4f923a2ae05eaddb4b202307f9d3ace9270ca4f"),
				}),
			),
			vec![(Location::new(0, Here), 25000000000)],
		),
		// 0x11004877c3ee53bbdd6013e3fb618e01c46ad688ef17f7fb6ea1a806f2589219, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("5ae602686c9573bff2ef0483bda7a9589bc9eb7a2e14f91296367c5785394b27"),
				}),
			),
			vec![(Location::new(0, Here), 19980021262)],
		),
		// 0x142afc9fc87f8000b40a4c01dcbfaee0b9df3f35b4dda9624aa298d27669519b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b63d8482d426b040cdecbdf28db109135609c679870c84ca610245106904eb48"),
				}),
			),
			vec![(Location::new(0, Here), 16000000000)],
		),
		// 0x14c895f1f4e7a9f7787f579afcbd485daa61f12401e6eb7f3c6387150d2f5de9, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("0e73ec473b4b50d8223f8da9048b603f93da4f7c971bbf5ebd5241c6ad8e9234"),
				}),
			),
			vec![(Location::new(0, Here), 2000000000)],
		),
		// 0x15c5cb195072f8a6cc48f3d39d6e79f94a897a1dbe5472f859faaac46655be89, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("5ed2e269f8ed98dcaa87ae78b7a45c6f8409f0510a8de03821052e795517662a"),
				}),
			),
			vec![(Location::new(0, Here), 12984347007)],
		),
		// 0x1632a8271754432a3bc7f329c8b1fed052fd63086d098ee5e3acc56433c34b93, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("a65449a91e41e73489a0975db6441f92bbf19121c63a4d96f5a225e4b1fac24b"),
				}),
			),
			vec![(Location::new(0, Here), 1100000000)],
		),
		// 0x168da5aa188ee42111be705497641586baa8aa81d61d3822a0b8bc75de7483d3, trapped 25 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 931178660)],
		),
		// 0x1722cad7f307c35efdf6b7817bbffdc63f176c84e7e18e8ce80b914ddfb0d78f, trapped 4 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2034))),
			vec![(Location::new(0, Here), 55000000)],
		),
		// 0x178aae11e1bb38646ab671f9ac090cb64375d49833f2b94823cc6a82124da17e, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2032))),
			vec![(Location::new(0, Here), 386708726)],
		),
		// 0x1904283ddd51146d50c38f41120a9bde6071cb3048914e177c89db2afdd397cd, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f2e270345a0d2c1de3feea78bbab0714ff3c582b98a52f0d4e9d106a07645869"),
				}),
			),
			vec![(Location::new(0, Here), 100000000)],
		),
		// 0x19674e1a9eb6d6ca11800b1d24e32399f7853aeafe07bfdf3cd7765dd3e87eb5, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("fe652cbdb39b699f064c02ee421a0487027225d4d8457190f9591919e13bbd7c"),
				}),
			),
			vec![(Location::new(0, Here), 190000000000)],
		),
		// 0x19d8616952f13c8c32f40bae71af5994c5e91455b2428cd0e91013f09cf7b029, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("52aa7e629bde68caab8c430b362d69704009c435d8aef0d361102ba66ea05159"),
				}),
			),
			vec![(Location::new(0, Here), 210000000000)],
		),
		// 0x1a29d0cc3403796fc1d60aed6fd80c28a2b21f6f44dc2af427f7685bfe14a5c7, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 681718)],
		),
		// 0x1b0df88cdab1bffbfe8db383bb4461d2225c339684f2d78e1ed687a534baffdc, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b0a8c92e25a0bbe5a24c1bad69e25f767baf300740d8ac548bdb93593610361f"),
				}),
			),
			vec![(Location::new(0, Here), 25238049127)],
		),
		// 0x1b9e5c6aed97ff55da0218adc9449817f3ce00d8967382e156f00c771a61150e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("a6040a94dab4d7901d68e609972471238fba1b1106879ece0dfdcca061395336"),
				}),
			),
			vec![(Location::new(0, Here), 20000000000)],
		),
		// 0x1c018e74af6d827233fb94f4321a8bc359f0c7610fdecdebe03f7336202fd251, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("4a90684f26dd490a3f41894c5ee1ec116b275fd77b311551390a826fab55096b"),
				}),
			),
			vec![(Location::new(0, Here), 5000000000)],
		),
		// 0x1c01acce20821cf2bb61529081b70685daefdc238ef2fa80334687c49038a23f, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("549b103d9280ca5a5c3038497dca04de6555a403f6b07f1595939f57d2bfbe38"),
				}),
			),
			vec![(Location::new(0, Here), 16545220000)],
		),
		// 0x1eab1cc5c8eeb755eab24df41c2b97e1bd50c1c8c1a4597d7adb9600977c4829, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("1096204913738dfacf80b31248632f7322c2775da238bd566545655cc74e9cfe"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0x1f110fdbeed7ac3a079589a47fac88c7fd7b444dffb18aa6dd92ac44fc72c8e8, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("9e95cb9cc4208dc6b7390fa69b823d7fab2979569d0eeea70d975d81edfa1d0b"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0x1f901f49fb1f35bcd47ca589962c1df3bb8af6bb842f75feae4a5a15049a48ab, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("021f2434fc7360b13421dc6c47d5de0d11575768b57587e5ad2d6e5d457a0f0c"),
				}),
			),
			vec![(Location::new(0, Here), 1300000000)],
		),
		// 0x20263c0575fe208cbbae6cf57650fcbcea083cea198718eaf23f50de661299aa, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3ceb177b08265d4463a68d36b78ea31091057b7a370b0a38ab0ab706defc2658"),
				}),
			),
			vec![(Location::new(0, Here), 12000000000)],
		),
		// 0x207f1d4d4099dbbc6874e9039c94eb576a9431e02b31ce97d771ce0fe9779612, trapped 54 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 15090755)],
		),
		// 0x20a58038ddd7aa1249ef22a419385b502a9210331863876b87ae5c5a2c29a9dd, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("a4d3b5a870521065f1bf495a55ee2381b7e468f2a61df8c568ee1a37113f401f"),
				}),
			),
			vec![(Location::new(0, Here), 15000000000)],
		),
		// 0x20d0c2646b4c209332edc1f3f689b3775557355d66e91352daea46c5afcbe2f3, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("5a0c905a6f8fc97464a3b66f52886404b0e6dae0b1d6697869b127d3c8013f00"),
				}),
			),
			vec![(Location::new(0, Here), 32000000000)],
		),
		// 0x20eea506137c9c2f739b2981f2e500943642a4e26aa0d3835ec5667afd8f3b50, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("8898159779727ba8761dbcdf1a5266acd6e272d91bdd14752baac41818a15749"),
				}),
			),
			vec![(Location::new(0, Here), 13000000000)],
		),
		// 0x20f28a5a2de7df7cfafd235f756806e594ee7f38e10db2f349b8f05d25760d93, trapped 8 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 588123187)],
		),
		// 0x22780e861ec2d3c73569d217e6e9349f7c9d05ca26215e5fe771bae44d5f3447, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 72466259)],
		),
		// 0x246c7e329f38e7b3a5ab09a7f8b6530c2851a8916f715ff459307a9469163988, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("d864cafecb14c80424ef6b4a30dc3fce116e874e74e07e854c6dc06397a2ed1a"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x2472d24453b735f1a19fd351c3d21e5697cd0a887efeece6605645de5c3e8b14, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 264758270)],
		),
		// 0x25952058efade34d71d4a09f98cb55709c88531d5dfc2b0355e470e914765b18, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("c4b0d07b497cd2866b6feadbe801a18e30a4691b15e9f38c43ae4663a2437711"),
				}),
			),
			vec![(Location::new(0, Here), 11035930000)],
		),
		// 0x25afab43925ee4d44a089f3aed929eb6acd391e6dcfc091cfc0d64082aab3f38, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2037))),
			vec![(Location::new(0, Here), 9349732466)],
		),
		// 0x274e920af8aa3b1feca876ca126ec3010a4d8560a1bcd02c6cca49ff82d593de, trapped 19 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 80607073)],
		),
		// 0x27c92161b3b331f38ecd608e9de5311e206c8c9b4cc6b92ab929f5bd94ea431c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("c0a741fd68057fe977103ea522a5ecb7bfa97f3054a2db78e44395d63842666f"),
				}),
			),
			vec![(Location::new(0, Here), 2682297625)],
		),
		// 0x27e02dac023b3ff7b47e150f6557fbb57f1943fdfbb8dd3a01a0ac1ea46b66b8, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 411543943)],
		),
		// 0x27fed032496c71170359d889cd55131c0200fc031275c373566fec9df06432ad, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("e423dcaf973df0a71f961bbb376b183e158cfa4ec4dc69e716c4b114ce1a9c2e"),
				}),
			),
			vec![(Location::new(0, Here), 1200000000)],
		),
		// 0x2824a2cb2e48221c125cbd5fde104cdbcada8262205a69c99d1b21ca2a319ca1, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 233612826)],
		),
		// 0x293d374ec942ec9157ea4df685a2155ac3d3216cb58df616e28b9804e30487bd, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 354638726)],
		),
		// 0x29df257bc62ba38ee21fbd0ce640d98e22fe65922ffe8effbac3d07e9f750252, trapped 6 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 15090754)],
		),
		// 0x2a0ba0e55d7a6c99ed12be176c0bfb47f80e46a351939feb072e2b12752fadff, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("c417cf3a870d2b04f08422424db55283d7a085939384f92621124666cef4d84a"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0x2b1577534e29e88e010377222431dba6acaef3702a06633d9196c07cab02cc6d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("defded7b0c248ad57ac7c0d448cf0b3cca58c15fc9ee1cb37782a1a2ec33a46b"),
				}),
			),
			vec![(Location::new(0, Here), 15000000000)],
		),
		// 0x2b8229ecf76aa57ec38094fe84164e74e4b86c9017b126a2e0bd20b94a4c4dab, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("5ed2e269f8ed98dcaa87ae78b7a45c6f8409f0510a8de03821052e795517662a"),
				}),
			),
			vec![(Location::new(0, Here), 9782357767)],
		),
		// 0x2d444d97665a8dac94953d46c1aa4cac4a03255e8abc538d66e24368a100674e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("92b865cc7723255f9244b72df164bad2fc08a01c40f701ffef6cb1775f069313"),
				}),
			),
			vec![(Location::new(0, Here), 11176320290)],
		),
		// 0x2e196b95cf1c7de9bb8f7e3178cdf72467b3bc37db5d0d8d677c8f17d38798db, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("bae5b4a1668879554d74ef7b2d0f58f57badc094ec3a4010262e842b31c3bd0b"),
				}),
			),
			vec![(Location::new(0, Here), 20000000000)],
		),
		// 0x2e684664b8cd3a582bfd854b9f8fb5a699493084df4bd2fed95c26b893fb8ec4, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b4b527e6396d2b91f54722c7f1dd0b32b072cc5e45296d19bd71912ac4f1141c"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x2eca112a584ece165aee1dd74bcceea04b45e22219099dacd012634980686776, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("fa0711f85cdc787bd4502cc03e34e80a66e0bafa571a49a09542c548bc61616d"),
				}),
			),
			vec![(Location::new(0, Here), 20000000000)],
		),
		// 0x2f69af74321f5ce80c6889c500eb4f29848aec47d22d8e44b5ef5d6fd02c323b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("5cddf8649b596258411a1ac86154159f7113774b4b57c196b0fc6b0bff4be922"),
				}),
			),
			vec![(Location::new(0, Here), 2000000000)],
		),
		// 0x2fea42adbbb427ed011252e7548477204c9050a8dc2d6e752e7f7fa1d31efefb, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("90d3af0a95066aa8a1ecf5008664c94371f2ea4fa25756f792d04b03830aef0a"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x3062742ac74a4af6d11b45efb3def1401186d0a9f1eb10bff3bad755d95b86c1, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("e0265592cbbef21cc91cc1f0fa154a6e2d1ce1bed1fae04ca1bd70777ed6d105"),
				}),
			),
			vec![(Location::new(0, Here), 5000000000)],
		),
		// 0x30715e4211d2b794b8c572250e8b4f15af8f1638f28c852720a279ec4efea049, trapped 3 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2034))),
			vec![(Location::new(0, Here), 100000000)],
		),
		// 0x30a1345856b9c83808b990570fe2a85c1a8feb26e8759fbe3e7bc00e1c449f8d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3800f23bfa0098d10317b6a7ba97a5a3192f4f8a349e7f539d6a31f7576ee114"),
				}),
			),
			vec![(Location::new(0, Here), 11166320788)],
		),
		// 0x31491d1f28b68254f35e998982a3a41829de16f709813f2c8576eda934a3adb7, trapped 8 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 191956692)],
		),
		// 0x3187036ef4d5d9e1771b33a0b0992eba0a198e0ac350c9fc608bf5fc18036baf, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("6cd7d89e5ba09703190bdcb822f619232f777f0ac7a42a663e5ca96c64e3b600"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0x31bc51a1c5c17e39be53a2bbd2566dae91fea9714459bf7e7bccebc4e9d02c8f, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 66121134)],
		),
		// 0x31dd314dfe2b1c0b8720321c9e417009ac73178e190bdce9f74b8d40bbe84ba9, trapped 7 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 631593984)],
		),
		// 0x32994fa0c9ec99c3e05c2691f6c180759936c4a6d08f1392fcc576458fdced74, trapped 9 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 207433759)],
		),
		// 0x3523230a48409a2ca52a3ce535050febe8169d69ac40faac442f9d7e3ddda43d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 1000000)],
		),
		// 0x360797a9fc2b4b7df54dce81407b9b2313c485bb830f31637630d34579f84521, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("36e12e096547c771954fb419b515e300a44215df6dabbd106d0717663ea62465"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x36b86bcc4789e396d2bbaa7fe9ac18531849f7631620187999b0a41c597ce694, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("5e2171228378bf2e328dd05c0da121638c3a96f473a38e454e0405c1e628377c"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0x372b785580fc389364c2e84c6bdec264e0900cfce27edf9e849dac4ae4f4db55, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 122551511)],
		),
		// 0x39195517dfed830e481cef56f0f5670760a80595e583aa2df6ad774ce8ddb407, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("0069382171e9a660147b5e9b5eeb2c38be0dd8f30b82e8f7b74b8826e0c6d136"),
				}),
			),
			vec![(Location::new(0, Here), 5100000000)],
		),
		// 0x393aa4d8a3656cc4591851237c2c04cbe39f86a0b1b2754be624f782f292cee1, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("fc40091cf5522ac00894dbf56c6914df15cf02573b78707581fbe2cec10f550a"),
				}),
			),
			vec![(Location::new(0, Here), 17633433502)],
		),
		// 0x3ad7954d7117b29c51015eb7aa658b25365b69c90c9601a1b3e649a78c044b0a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("5291c317fd3ed2c0f609b7f81cbc5ddeda3fd04fe6a8685475f722835e2e3964"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x3b913b2b83f359a931b0a44e75b5a98c61ac241734580ac38d5e057bfc8d57ba, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2032))),
			vec![(Location::new(0, Here), 286708726)],
		),
		// 0x3ccea89b2e32cd4b7ac483dc5889fa3076b3a7c60a4465d4c1864822029957b9, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2034))),
			vec![(Location::new(0, Here), 200000000)],
		),
		// 0x3d531cb4f788752ca05eaca7ff586ba34f791e27659adbf9ed2b3d42c1df923c, trapped 44 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 535526972)],
		),
		// 0x3dfea4584112f2f24a71eedce0c7644fcd93c1f887787c94fff1cc6bd11bce23, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("8c6c05be76abec11aac43f9447eecacf4d644660efcd1b4c177e911dc6d4881c"),
				}),
			),
			vec![(Location::new(0, Here), 19000000000)],
		),
		// 0x3efd948392d3e5d3cc63a5e4f40681d9783ad2720038921da7589f6e4a2a04d0, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("14462ef0c6c99db03cc1dd6aa305077e97997e0e80abbf21d9196066cf5a7f2d"),
				}),
			),
			vec![(Location::new(0, Here), 1890000000)],
		),
		// 0x402e753e99a9271feef68cd06d66a49f9b52fc031e8a9f5f83cef987051d8e02, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("be6813874d10cd6bfa16f3c5919c3dd6454b0ec3a9dee44b7cc9ac4258834b02"),
				}),
			),
			vec![(Location::new(0, Here), 15000000000)],
		),
		// 0x403141a8c31a809db9661c4c884c4828e2b7b461792817df828e45405b583634, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("88a2784070e19c77c82120d20be6cce5831c3df9e918b03b3cde11232c29984b"),
				}),
			),
			vec![(Location::new(0, Here), 10194877700)],
		),
		// 0x4087841f47c51d705151b4cf40bed0fe723a0ef477af47fe7adf555c10f669de, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f6a31c500f435527ea0cb04a414d6be67c838c7670a2128e3cd49db595c60078"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x4090ccf3bd1d68eaeb9ea61adfae576ec1618ec8e603c918732af91d2b5da0b7, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("4c8ce2f93e60d208705357e26de08034c788847cd0a8da210ed758e78d4c1232"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x40fd7183a2e6640a8164ef511c625ba4e20dbab04c5ca1f8de6e8e8d8ba7da2a, trapped 5 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2030))),
			vec![(Location::new(0, Here), 1000000)],
		),
		// 0x4127f9236467080756f4a389b4a3980ee4d3b260ca876c3209370d2aa914dfb8, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("9465ff8afef18572f81b8a9538cb1b86496cc65d2816346d1f37879dd9428c3c"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x417aa2e7c548075d42780e5488ded66e224e72c866ee77f5d59cbf63ed6bde85, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2040))),
			vec![(Location::new(0, Here), 9988903963)],
		),
		// 0x41c68706aab0540f9ef536650ba3152483fa42e5186a7dc6500cbbedff2a54c1, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 11953361)],
		),
		// 0x41f7bcd53574c3612a464209bb9ba799b3f8a5ef0c70f2155eb28c2ea9421649, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 500000)],
		),
		// 0x42f4682addde070adc4a0bd4bf2f9058be362a7c448ad3b1421f1e3ec907ea88, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f25c99b1b42da199b61bc30e84427ec257f7919b539397b254399255dbbea91b"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x4401175b8a660b9d9f54aff6b1ba524cdb9519177976622b98d5775d8af66506, trapped 6 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 50000000)],
		),
		// 0x44bd3bf011d4a0c0e0a23c00b6a4dc729dcc9d0209ffa7d1da738f354f6e5eed, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("56f05b8fbe30a04c25788e17e1c408913f1047291f063186bbecd9e5505f8071"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x44c58373a40f5b0f596aebcd1aa56b24e48ffab06249be428894e6ba2964a602, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b4617adfc152a7b0132a584d55f829e53c78a4fe551e9f123c7b76caf06d8424"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x46e1fa110d361d3010f5b6067f4f23ee12a2e4bad1bdee1e0f6370eae0fb4606, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2030))),
			vec![(Location::new(0, Here), 42581766)],
		),
		// 0x475d78d3de0c0e2f9ecc8ee3eb6a2d5174c2140f2f907fd6b681f93c2854e2cd, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("9a2b9cd5497b8230ad05a8e6e000e9e480024b86c5f30c5847ff4633d02dc424"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x4797e4cd9215fe1b43ce4d428de9862d824d1c57d321f88de21e5280c01f87de, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 25000000)],
		),
		// 0x47e76c633404595d9a691bef221282c0be2b71f734ac004b5b753a638ee909a6, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("08a6b6232d8ca9fb6d88af6f4e9e83d8e02a2f559f6972a44efb30b6a6aae913"),
				}),
			),
			vec![(Location::new(0, Here), 38500000000)],
		),
		// 0x48985f60edad6e69d997aa6ccace2d367a0861475822559284c2b1b357f415b6, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f0566d9d38f2b5d086849e44fddf5c0b50324c5d245ee7cc102814fde354a265"),
				}),
			),
			vec![(Location::new(0, Here), 80500000000)],
		),
		// 0x4a91ee79ce5b7e00a5d38f2a293bb172c8f06cd391990277a07a2d2d5d517c24, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 597479)],
		),
		// 0x4aef2210415fce49fcd2735693c175bcdb876f2b98f72aebe85fe64a08d5d16a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("7091447333f6f63dcb950aa19daa67aa3ca15beccb6f0fe959c20146fed53027"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0x4b31f37036c9d90dcd237cb256cc6db5a4a0ae00932c6f20e5f1a58c615902c8, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("767bac1219ec6ff358ee6dcd4cecc8b97ab40948c69ea3dc247a596bc0f1b232"),
				}),
			),
			vec![(Location::new(0, Here), 179017000000)],
		),
		// 0x4bf5c8615786198534ac45578afefabd6c205267688730e48e65265362821606, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2008))),
			vec![(Location::new(0, Here), 9988402353)],
		),
		// 0x4c63350cb30a23332b96bfc159ba2de9223ec88c375b7ba8a96043665a030895, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("28dae561639f62c293958e2891370f8f473c5c8ff9432c8351b0dcecf8a0e931"),
				}),
			),
			vec![(Location::new(0, Here), 3000000000)],
		),
		// 0x4f43b895654225e0caba306e5344ec8abe7e84af7894f71208e5d4ee45d27d2b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f62738642dee0aacca10427ffbe26e9a6c360995247cb5569745d97f731e7650"),
				}),
			),
			vec![(Location::new(0, Here), 4000000000)],
		),
		// 0x4f809373513e43e8b923c21bc417e03ef7f6a2597f69a1135d036f04753c49e6, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b6a4eea9cde6e8ece0a6da0f19a467b7451d9a8951c95c9dc7c9c40f16339556"),
				}),
			),
			vec![(Location::new(0, Here), 1270000000000)],
		),
		// 0x4fb5411097f019d0436f200b80d146df4309a3d1c6bb752244b50be3f914bc1d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f6a31c500f435527ea0cb04a414d6be67c838c7670a2128e3cd49db595c60078"),
				}),
			),
			vec![(Location::new(0, Here), 2000000000)],
		),
		// 0x4ff0c2804367f170506ff8732390cf1d6340bcbafdea203e89d28c6dd6a295e5, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b2de903127470b542a8d4a39aa8e52272354be5ea236e5fa2f0542cfc9aeed28"),
				}),
			),
			vec![(Location::new(0, Here), 5000000000)],
		),
		// 0x504493636350d7cb694ac9972969344ee2f2ad8fe1eee3f9c55b349a5b4bb527, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("50afefdb86c19b0247ba602dd0acfeabc97a677d342f8208c94e2f8e37ce0053"),
				}),
			),
			vec![(Location::new(0, Here), 220000000000)],
		),
		// 0x515b79e55dd3af4558fab164224ff2f3d438cfc2b0592759ccda573395688c8b, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 70418712)],
		),
		// 0x524c5419626d753fa43f01cf4b775f50d76e5f5d2318ead0ee9bebf44aa57855, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 124436718)],
		),
		// 0x5344746d6a17f13edc764694655ea6225742058a60bd9d2b83389d7a6ae59103, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("c4b0d07b497cd2866b6feadbe801a18e30a4691b15e9f38c43ae4663a2437711"),
				}),
			),
			vec![(Location::new(0, Here), 9035930000)],
		),
		// 0x5393da2f5504b409b85b6ae882b00b5de586f34a2d9bf77e9fe447de284ec1f8, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f6e8e3278f190eecdd5c8d18253271adcc41b0cabdf8c962e652ba5b463b2454"),
				}),
			),
			vec![(Location::new(0, Here), 200000000000)],
		),
		// 0x53d142de3d6c6ec56db1d14d1a277d489bf519cb1873ccc56c027a2eadd60134, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 354638726)],
		),
		// 0x54bcc93b39d4a17badf79ee97722e3b18afafce65e7b937558c5bea1338ec076, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14886008)],
		),
		// 0x55655c789fa491309cd531031f222ab93f36a6310737a416cb4dbddcaf5185d6, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("646371fb24d9a4fa6aafa5682f7316e53d8337b4c55bde3af70d695172538407"),
				}),
			),
			vec![(Location::new(0, Here), 11500000000)],
		),
		// 0x55e1dd22ddb7971bbed932f7ba7cfbba635aa3041ad1c6d6576f519293ac6083, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b676a874473c5913facc5f98d171cf75df72b97f1daf96d612676fb59e8f3b42"),
				}),
			),
			vec![(Location::new(0, Here), 20000000000)],
		),
		// 0x57239d459f49574af2e9f1b7c08c5b6991971061829faf17698622d7002bad33, trapped 3 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2034))),
			vec![(Location::new(0, Here), 57567536)],
		),
		// 0x57c9efca5448e7c67fad9fd8b320b92709e33d79472d1d44f5ed057aa36cffde, trapped 10 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14952077)],
		),
		// 0x588837ef1e9bd7083f8b834f2b65ca00808351c711c480969e89dbea7bb8211a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("8e67c2578afaf0196a8bf8910591e7db0b1478d5b6039af4eae547f672bd3a26"),
				}),
			),
			vec![(Location::new(0, Here), 5000000000)],
		),
		// 0x590cf6f11c8942beed6a47be5c4e83a9fcdfdbe35edaf60702928347b53db972, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2030))),
			vec![(Location::new(0, Here), 50034800)],
		),
		// 0x59f58e0f05930bcb376bf8bfd4e59ed6c9aa4c2caf54500e240e51ac774f1ed5, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("fe2d19d8608eec5221f3881fc401c049660b7d67c7632fdaaa5ab0212ddc792b"),
				}),
			),
			vec![(Location::new(0, Here), 100000000000)],
		),
		// 0x5baf589b9ed3bd31e95eb84027c83c3bde36f096be20d7d3c3b5c67b64239159, trapped 26 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 406309993)],
		),
		// 0x5c2d5c01bc6cf6f2824fa27bcd966d7f3d6b63a9a5a2561d481e7ffa263f4e0a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("98ed95c4398c1546c52d650cdc1fa1aabf39d9a495ded90cbc374d065316158c"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0x5d183781e422dc1d259346e8e955b3698fb56fc72a29e18d7fa80963ba3504d0, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("74355edb0b096275e3c0fd46ecf8e9f15411348428efb43b6512050807fb9623"),
				}),
			),
			vec![(Location::new(0, Here), 2000000000)],
		),
		// 0x5d68c1bbc0fb8f5825935bd8866b2c853fa4d22f0706e246799f959e12be3438, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2040))),
			vec![(Location::new(0, Here), 9671556987)],
		),
		// 0x5e3fbf23fbf44acbef638121259b47d3d31f05ec9e44e892eb6790190f050965, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f630670689e6ea7b41bea1f49527e3d3f15fb9a920a3d45eb6199522135ea107"),
				}),
			),
			vec![(Location::new(0, Here), 9000000000)],
		),
		// 0x5e4ea5fd912e3dbfbf2d90e1f52308db83d1c6c94ab4f07a4ac1e5e8c01f1b48, trapped 8 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 535030562)],
		),
		// 0x5ee01eb32ec6a76f94bd2295adb722911b5c1423087c58eed7606ff3455023f5, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("a0a05a18b671349b0503d932bfd63dd7619f1da9d1b4edc66aba9c3f326bdc14"),
				}),
			),
			vec![(Location::new(0, Here), 12000000000)],
		),
		// 0x5f1e8ed8c4f8fb9efcc3fae5198fa21737396a3843d9c35703a6466cdea1b6b8, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("0a2ebcdfe9f1502ca2d84bbeb8571aa40a35ba78bd03274ab29e60d072bb7a41"),
				}),
			),
			vec![(Location::new(0, Here), 758000000)],
		),
		// 0x5f5d910691745d394a7db53d75a5ebd3f7f17beb88063a572898d3e2fe8d92e9, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3aa4f4dd0d368202b9f7b7803b307ed6f283d585f2466253ec3091f00eef2367"),
				}),
			),
			vec![(Location::new(0, Here), 3000000000)],
		),
		// 0x5f99a6b10dc3a9d57c6bc143455f1d61091635c8144ef35d96e66f1d20819764, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 1000000)],
		),
		// 0x5fd72d51e3e44eede557258945bf3a1789022c717612df0649ac5d5c95e79d67, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("14462ef0c6c99db03cc1dd6aa305077e97997e0e80abbf21d9196066cf5a7f2d"),
				}),
			),
			vec![(Location::new(0, Here), 1040000000)],
		),
		// 0x60bc9beef51a7878e7da68981b11082395c03dec16c66b6d36637444eabfebae, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3ee5544059b063cd7954122f175bdfccabb4e8addbc4305d7387c37d77e70e10"),
				}),
			),
			vec![(Location::new(0, Here), 11000000000)],
		),
		// 0x60d6ce03fb3cae5054b41b5de36be04515861602d845f7cb6b4be3afc4f7160d, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2031))),
			vec![(Location::new(0, Here), 29577524293)],
		),
		// 0x6167e60d488b4003b29bf81dc29b7c013610660673962ee5594a0b8ebd50edeb, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("bcc642ff772b946fda6f78dab8f2ee652b236b25d57398e47eea8176c66e8a59"),
				}),
			),
			vec![(Location::new(0, Here), 25000000000)],
		),
		// 0x6374f08065f8ca4aaa1ea4c4a58d930c8ae8dc39674ca68ae8b18c2e5e837896, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3eba7cf65249e15985ecc416b75059f26eb8a0cf24b86e55d25ac51068ba8532"),
				}),
			),
			vec![(Location::new(0, Here), 11803033041)],
		),
		// 0x63ccab941e3c9c92ed3445c3b1b3c51b56fd7ea81fd2bdbbf473019c062f2011, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 510405889)],
		),
		// 0x63dcbf40263991ceae0593877bff10418f216b5d60527ae712d659b034e3cefe, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3a6cdede7e8ce05785f52da45c7bc20ad0d01fafe6c434ae83d9b74e74c23139"),
				}),
			),
			vec![(Location::new(0, Here), 10500000000)],
		),
		// 0x6464489e7f7f53e41c6ad7a7397c71fb55de52150203a1be3ebd09f9b4583f9d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("ca1b02815802763e51680a32c2c7e9cb595df09e419ec71aaeec2961ba01945e"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x651556b778df985de0ef38e1340184ffaf10fd66376a678cdeb06ca771794956, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f8b67a6a898a11d5c5841afa5cc6a9d9e160965b1ca3a3ecad0412589e650b09"),
				}),
			),
			vec![(Location::new(0, Here), 154000000000)],
		),
		// 0x6639d0f34ed5f1fc6e101c9ba7fa885a7aabd7da56be62ce32595475914a5854, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("82af81c32f4cf822d2e139154ecd89682ca9857c1fc1b256fdd021806db95529"),
				}),
			),
			vec![(Location::new(0, Here), 400000000)],
		),
		// 0x6649a47fa9c1bf21e24654210d956478f31735cd69aba898b298e5463e2b4e5f, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("8ab5e69ae76a8fc60027dbc1649b7820725c96280db139789dfddfa8d7a5b736"),
				}),
			),
			vec![(Location::new(0, Here), 16000000000)],
		),
		// 0x66a666b718f7477495254ca9b3572959b679d965816fa7684b31d2d66526c87c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("bee24fa018f0d9632d05df4e4114dfd31c9033700f89eab7017759b742ad5c64"),
				}),
			),
			vec![(Location::new(0, Here), 2100000000)],
		),
		// 0x66d6498702298f75a1020e5f60a9afdd72a83be508e92e470a265cda5672b743, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b628b05b1e4264a118b20114b1230259ce03c19a8fc876e71c33fd913575e848"),
				}),
			),
			vec![(Location::new(0, Here), 27457617533)],
		),
		// 0x678b15709ae323f375ee19c3402bf39ea57063bb6368ec2a1f4dfad345cde614, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("e6afc5f4d34fae200075eea44a47a397f9a3edf72416c42d3750a511b28e2b16"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x67c6cdee16f567b24d125408f7911b664edd2074d0a32d50fb94ffaa7269eb9c, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 337241186)],
		),
		// 0x67dd02c331cc787587428e05045fc89b06a26d0b4c01a3c403d9484451a0b4da, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("1352f0326efceba34aedfbb9fd20b28e36a6caa3e7c2fc263b11cccd83e91de0"),
				}),
			),
			vec![(Location::new(0, Here), 3000000000)],
		),
		// 0x67dd89ba99c78d81d683058ad41767706471291fd97cadbf850a78f37ff29d8a, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 286708726)],
		),
		// 0x685759a003c21abc585fdad04baa89fb20519bad3aa9dafdac1b5a05894ce41c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("04c760ba8b16be7af64b5fb7e1b3243abc8a02ffc7e87fde86fa29f6ed3c5776"),
				}),
			),
			vec![(Location::new(0, Here), 18998631473)],
		),
		// 0x690cc23c150c454955d017b8bd545751e161626cee7720a9d0e6534b3180da11, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("621da51bba16393fd627aafaaafe9d13bc74a2e807244d4192733a5f219c1d4b"),
				}),
			),
			vec![(Location::new(0, Here), 10035930000)],
		),
		// 0x699816d342a548f93ce0bb92ec61d702cfe82700f79281f9413ab2dd185f5c02, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("cb5216410c43ceea2798e0512988b4d0cc5d4cf7b97f9eba948b0c2d671aa1c9"),
				}),
			),
			vec![(Location::new(0, Here), 10146000000)],
		),
		// 0x6a435f674dd1e9e8a0a11e8adf17674f59210a8991f45f2ed0985ba8d9a5a6a0, trapped 30 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 931635208)],
		),
		// 0x6ab17283a4f05665d720e9568567497641cac69cba22526f84fdfe939084551a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("fe601b4c130ace464381e4c2ca3b37dfc0d3b1e65ea8d04e13ebc70a68125852"),
				}),
			),
			vec![(Location::new(0, Here), 25000000000)],
		),
		// 0x6ad46083fc5b7e20f7eab8803d57639c97f237ad17942dc63cb27e6692b6f5d8, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("de832be0693b13f056a03d6821fadb29d2271893aae6dadea4379eb6cfd65237"),
				}),
			),
			vec![(Location::new(0, Here), 1859891000)],
		),
		// 0x6b93bb284bc18f9c9d1f44e41921f07bc6446110401280512df7610900969c75, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 70047426)],
		),
		// 0x6c05ef176e7135677f10a2ce868eb6064ae6f8eedcd4516e0fd01ef4d24ccbd6, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("381c07848df09e4e658f446f912e46a2272adc73c74f9dd9be70ece66dc7756e"),
				}),
			),
			vec![(Location::new(0, Here), 14362068680)],
		),
		// 0x6c362705c78c492d28b573b25fbb6f124e37e76622f38cfd8bd46de9055e0208, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("2ed0ec2f61ce71b15bbd1d8bc86e6ac6065a215a63dc7fd2768b1376b2006a49"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0x6db80b0bb8734a23107f8ea512aa38860552d263c46d6396e9354ae5974cebd9, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("beb488c6d69068128928a62a3d9104f2d575233dfd6530c44e60cdf352322d69"),
				}),
			),
			vec![(Location::new(0, Here), 15813631473)],
		),
		// 0x6e55ec6ce2500c5ea55f9483bdf6e1c6d695b3bc5fbda96794eadcc647afc997, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("d26f55b16a2d84e0965c05f6451901dcd974f45a49e5eaeab6363b03cf077240"),
				}),
			),
			vec![(Location::new(0, Here), 6000000000)],
		),
		// 0x6f923615941ccb8a5f9811f17a513252ed605a0b01926a103442dcd2e77d23fe, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("a060d3e56b7d61a342b796361508e5bfd4098277600cf88dd88b30c97f035b77"),
				}),
			),
			vec![(Location::new(0, Here), 21648979312)],
		),
		// 0x6fc45ca4867aa6ca7812dee99ac559d33ec1a782636d9529d733e68c45d1de34, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 1704)],
		),
		// 0x70949e9e0c818368b6a407f287da809ad51f242673cda22fec76eecaa6090287, trapped 18 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 411551257)],
		),
		// 0x715634baa4670eac191b1fe0745278089d18dba349e4c885c63f7a320b1a52cd, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("5802c6aba7bedb8d7f624a1868c1815d573464dd058198bfba1f6ef9ce002802"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0x71f0d6745f15f576243a4dcc70081c300313e7c9f9a0b6867af41031660f2955, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3c4e0a30ccb1760ef1d94afeadf98963e5b0341827f52128f7e500b42084a802"),
				}),
			),
			vec![(Location::new(0, Here), 198000000000)],
		),
		// 0x7320e6dca20bda96391c3d75e3b9a52d24bf1d31e2dd193ca366b8bffe7316fa, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("9a8808f443fa60dc3f695e39ac89e2b20807a2aaeaa822aa7eed39d9c38a3273"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x73c904f58d77833de21bd1d841f051ad4bad2db05c734fdb66ca186f0f8db539, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("1c587606e3822f3ac51ef7c764dc2b7e76858eef35b70520c63f1130797cbc50"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x743b01d1d62a72e35336eb5a4d08f20b02102e9e73962e423d9701dbabec282e, trapped 103 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 10000000)],
		),
		// 0x75cef0f3e479b886e309b54daed3b625c061e8cb1d982761129224235693fa2a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("eccafdffed5f183364cdca4ce3deb1c57ea413df66f9865f014a18128042bd72"),
				}),
			),
			vec![(Location::new(0, Here), 48000000000)],
		),
		// 0x762fb84524e4de5ad4bcedfc45b024df8246e6047ccf20343f67b05d9f8ef285, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("52b8384c3c36b86ccaabeb4c8f5d9cafe9d5635d50b0ea7938c7b851e07fba56"),
				}),
			),
			vec![(Location::new(0, Here), 1300000000)],
		),
		// 0x76761a4ed39f143f23952b47e9695bec7d4f39b16734ccfecc468b7fe6a274cb, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14983177)],
		),
		// 0x7714deabc31f76f15c6603ac875b9c6016101c587ae60bb017fbd744d6f5b68a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("6cbfca7564fbbce674540cc9d799af52bc392a2b0aaf0a07de7660091a074013"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x7730cb31837df2d59eff0db4647dd8b1d3920dfb804a79df7202582d0fbf3566, trapped 56 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2030))),
			vec![(Location::new(0, Here), 1474393281)],
		),
		// 0x77a15629fd5b466a739fe3e34d8c02925dd905444784887906c2a2cfa55ce1d8, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("14462ef0c6c99db03cc1dd6aa305077e97997e0e80abbf21d9196066cf5a7f2d"),
				}),
			),
			vec![(Location::new(0, Here), 200000000)],
		),
		// 0x7828749188efbeab450aeeb560a7929df401329db52c8158bab1720212fd8255, trapped 58 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 132029019)],
		),
		// 0x78a1c677a4e44d24736435443094b09eda0c59e9f36450446e2c776ca34b5acd, trapped 10 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14988458)],
		),
		// 0x78b568977af6b6899f19361afbb545b516de4712040044100dd561e4d1f4cf70, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2011))),
			vec![(Location::new(0, Here), 310809506)],
		),
		// 0x78d076041870b7e32d24b4e30143c4a0c26b578b78c919b142d61410a2a07396, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 70240339)],
		),
		// 0x7a644299b610f3eccd07e60cae84e90b86615a5884c233ee5c6b5eff7b858cb2, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b641cd78541c0e7552e3da5a425530764549aa8c4f78405047a02bbd633d2224"),
				}),
			),
			vec![(Location::new(0, Here), 13876804418)],
		),
		// 0x7f3f68da1b2d349dfadea6c80c87e241936bb8fd154e0d40c026cc9ee2c59b82, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("ce9bff52541691f472d0f60520f7969428a6449cbfb170b2b6756b769d8fd10a"),
				}),
			),
			vec![(Location::new(0, Here), 13035930000)],
		),
		// 0x7f9ef69ceeef76530b18c1a79406b9024e22ab75998d3d16c43decb41696516d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("825c0b35313f3b3bed2cff4a7698a8c2998ac8b9d9c7f1c9acdf79c9f881eb56"),
				}),
			),
			vec![(Location::new(0, Here), 20000000000)],
		),
		// 0x7fae6fff7561ec4adf808f61013977e8320328ecba29c669ddf7861db4f61c29, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("207a60f7712c69961aaf9f1f502a27b71af8b867f85cf82da3e5c26f52e7115e"),
				}),
			),
			vec![(Location::new(0, Here), 1100000000)],
		),
		// 0x7fc95b5f53a52db18f727a8c54f13c9842789ca129b129d0e0dab3f5d4eb223a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("8ca28525152900c2fd2f1b7db4015e752682be90722b4cc8936a6e6c83b49d6c"),
				}),
			),
			vec![(Location::new(0, Here), 40000000000)],
		),
		// 0x820c7a51d3f62259dace2ba62921b8e5df34b7e3362560cb3072b3a99ff9e1a0, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("82af81c32f4cf822d2e139154ecd89682ca9857c1fc1b256fdd021806db95529"),
				}),
			),
			vec![(Location::new(0, Here), 800000000)],
		),
		// 0x8332e1e1ffee7418298ab6dfa2a6693308e4be36ebb4b62f1376d71e1e3eef20, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 50000000)],
		),
		// 0x83a654ae3e4d4fec47c7928d01b84bcb78282e93677cfefbd6cc840e93ad45b1, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("9003fe9042a2c3433ecbddf6b360c3f17993544f830dc75f73d9a13a8757bf26"),
				}),
			),
			vec![(Location::new(0, Here), 21657825942)],
		),
		// 0x8476b45b7df0c1af0163fe09feb092da606e37e45d9eb319da090eb5c1e22bcf, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("a22c843a3093af4899032709f46c261b22ea7a5ef47f38714418775c2b63c23d"),
				}),
			),
			vec![(Location::new(0, Here), 16813631473)],
		),
		// 0x8484b855e6dfd5f1106a3267338f17b02178ab9d8f0088a475a19341e7091e58, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("d6526686eda0c142667cc31e290cc9b54f1582a851e2dcab0d1402f5cc5fdd1c"),
				}),
			),
			vec![(Location::new(0, Here), 15000000000)],
		),
		// 0x855dfe2e67fff98c1abba6801d8334d50b5919762575badbe4b1756f31724d3d, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2034))),
			vec![(Location::new(0, Here), 312649215)],
		),
		// 0x857e13a3c26d89174b2d755dacf0f77b0e9fa0c40b5341f338bce61261191b35, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("c0957652a0730b9ba70e0581ee5ef76aefdef9386366180b3af767f138f18a5a"),
				}),
			),
			vec![(Location::new(0, Here), 5000000000)],
		),
		// 0x8583e09ce657344031c65ab0a0af4e9897104bb864a1d5e47b22ad4522267e0a, trapped 40 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14401037)],
		),
		// 0x86dbcbe3431504c2bcdb8410f03d4ec9a51830a759f232d2bb533a3e53c4b87e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("006bf7b2ce7ed00d4958283b676954ecc116d834bb342d6fbbfaa7ca92af456d"),
				}),
			),
			vec![(Location::new(0, Here), 11000000000)],
		),
		// 0x8914f49b19821e669718095dd822fdc1429dfec4d5fe762a3becb5907b605bca, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("20409897f7679db5d4ed0787446dcd53d7b880ce7116553376b2a8ab994c8059"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0x89415d747e24776a2eafcf47449ce3f7fcae1910850070ca78e0b5d66f698f03, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("98267f5e905468da4be814ab6473d6199cce91a83dcf190b623af2dadc1a7f7a"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0x89affaabf1998b1514f83f03daaf4f962d05435c461ead805b6cf70a64a3616c, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14640458)],
		),
		// 0x89f42f622f6993bbb4bdc710d30eca8af7732b244d7d6454038cdbede55bdf73, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("42441bb4bbfc42f5940743ae9521d935b00dc1acb3daf5b3c9c501938059d844"),
				}),
			),
			vec![(Location::new(0, Here), 9000000000)],
		),
		// 0x8a486edd1c2fed357679125ca0b1295dc0921c9d4f16097a655437aec4afdc07, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 267799439)],
		),
		// 0x8adea753527afcbd7c5658200264180ed27431e626f7984346caa7c6031df716, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("a6473d332851a2399f2974991d7ea087cea1f7afe43bf61c74ac67492eb27219"),
				}),
			),
			vec![(Location::new(0, Here), 5000000000)],
		),
		// 0x8b7b6ad9c5d90e8e2e88e29937b87427fe1321bcbbb39fa08ea0e1dc734cec93, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 339222818)],
		),
		// 0x8beb9b46e4cbeedecfccfb19e3b420df147f4b9c40ed13a7c83fe6adb3b6d84a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 121026440)],
		),
		// 0x8cc54a2c1b45a5df3f19a2df962f11bce3d03a6e5581e828218e4aa5897166c6, trapped 7 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 509080647)],
		),
		// 0x8dacb62d60ef83e58e615239783c65b57a9d76fb8f8b308bf0809303d304749d, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 34089)],
		),
		// 0x8ea01ecc3992138ade0be5f8a9981f4294a79cc2f7d651318a45bd34baa39525, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("a060d3e56b7d61a342b796361508e5bfd4098277600cf88dd88b30c97f035b77"),
				}),
			),
			vec![(Location::new(0, Here), 15201960100)],
		),
		// 0x9023949b87d5bd06f92a979b4e01c4a2c7968ada5a8dfc11dcb88553f6fecd0e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("20a7a06b2c520e61a7c5fc2fdcfaf30f6378859d988a386553a15abee618ae1c"),
				}),
			),
			vec![(Location::new(0, Here), 222471456)],
		),
		// 0x90e411852c1adea525c766f865eacdfd9a848ebfcb44e8292a99ede5dccd5002, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("22008573649649090f2dd21520659eb2a288cff9f72300785d98d3d19a69d005"),
				}),
			),
			vec![(Location::new(0, Here), 23204577536)],
		),
		// 0x91d3388efdaa1e03957b0b3dce255b4af4a884bc96d190603be1156d78ab2583, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("8ab5e69ae76a8fc60027dbc1649b7820725c96280db139789dfddfa8d7a5b736"),
				}),
			),
			vec![(Location::new(0, Here), 5000000000)],
		),
		// 0x92492110a7e8fb2010be8d87b428d86b14a0b310277838657a298088b9ed3cfb, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 69735641)],
		),
		// 0x928ac1db6adcdba4d4dbf79d2d5c9a0a1a0d8c0f0ca05e0efb6741ae49739e1d, trapped 5 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 66701528)],
		),
		// 0x938f4c082ce7cd21b4533bafe4444cc2722f778c276a419b03807bfb61af1a81, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("6c047e02e6dd62633714181d4a3597aa6fa010616baeb5effda2f69026195b6f"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x93a8895be14b7b90a5ada9d5a45099e7bc522d2abb6027ceb82ef57d93518deb, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("fe14c63e21c387a4a5674e5d91b08fd1ad831f0e803f8a18706e335a46977d15"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0x93cff824c096deee32c5ac0b35b4cfde74880535023a7ef11ad09e8aad73d3a7, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("46368b87c44bed6a4743c4edb74c0484674fc7f2c2e4911f7aa58632843ba448"),
				}),
			),
			vec![(Location::new(0, Here), 150000000)],
		),
		// 0x93efa2363755f3e37b3fee3bbdceefdb8229505cfc12b903158e7d06d05180fd, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("5a34cad7c11e6b90cdce16e76d1c07e52b87dbcf2883662120a67666e0d15d3a"),
				}),
			),
			vec![(Location::new(0, Here), 99600000000)],
		),
		// 0x9504986619ea2dbe72113d87ae04c0d4b6b593957cf0d23e1def28e318a0fe5b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2030))),
			vec![(Location::new(0, Here), 1792360294)],
		),
		// 0x950c85309490d2a8729f54eb38aa715e3dbabe05e20c9960958831348401303e, trapped 12 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("28582f009b9d5de7acf99748f1b25d1939dabca9ae8fbd281c9544a1d1d0042e"),
				}),
			),
			vec![(Location::new(0, Here), 250000000)],
		),
		// 0x9699e84a291300d265925ff8a4449d3bf62f747a29cac8550885e2cbade4a6fe, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("4a516bcf6009678fa3ab706a60b02a035359c92547a4e08b0487853766e2bd13"),
				}),
			),
			vec![(Location::new(0, Here), 16000000000)],
		),
		// 0x9792ab9e612320e950dfb660b7ef1c201c01d1da1f98f1905d9327096d23657e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("7838c774c5267a63af0cc5681c791e81294c399269fd4504dbdc81432a99eb26"),
				}),
			),
			vec![(Location::new(0, Here), 248000000000)],
		),
		// 0x97d471c8ea8197399f230ab2d8282ebe91c4ba3a4f2201eaed1fb1a978dabbcb, trapped 4 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 138179440)],
		),
		// 0x97fb2e806502de0afbec1b62f51d2a041fc12c264be7e1964efffe15e8dd96b5, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("90cae829ba32721e914813631384378e99a4898c46ff4c8598e83b2fc9e59d04"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x986e25bcda1436341aad001b397e5f7af502682a57bd814e5535843e7979a6dc, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("a4d3b5a870521065f1bf495a55ee2381b7e468f2a61df8c568ee1a37113f401f"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0x99721f782f2a1261f280e66dd412a4d16b4b7884cd457693fccd35d1fe58cccd, trapped 134 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 68426600)],
		),
		// 0x999ed5d42097dba2fce125e1fb27e341f62f102039cd3c184997773f56616add, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("ae152b75b4e5f4af2d1d133dd3d17b09ab8a4ce36d20fb7cac88a9bd4f99023c"),
				}),
			),
			vec![(Location::new(0, Here), 12000000000)],
		),
		// 0x9c3272bb5c5276286fa0aec983307043caf11395eb0a74084a6ae5ff719cd413, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("6a53c2b578e2248a21bc5b0969328b34c13ab754f3ee687e591b36819259880b"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0x9ca446d0035470ba130d80b63bc83868499050e76c67bc0d2d18f160f3c43e60, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("7cc19922dc824597f448be8e1bf76700735f6376db0e435c7156cedf1b2bef0c"),
				}),
			),
			vec![(Location::new(0, Here), 13000000000)],
		),
		// 0x9cc400a0ef7be5148d4b9e2c055a787081b1842a5ae7d5592402142fc50737f8, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 100000000)],
		),
		// 0x9d742d5bc94916b87f53c74573c6b7e99b25bb78e041d3e3cd6c5db4133e6616, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("de0dd66d791d0ab2bafb36f2f4e97748ef7d187a1b4ae301bca098d9d14c4574"),
				}),
			),
			vec![(Location::new(0, Here), 5000000000)],
		),
		// 0x9de2b710d2c3014d54d89a7d3d90087504ceb40e76fb7b08b6b2242d8a6361a5, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f4ed2cccd2cd70547296816eed4461ac9867ebdfb93672dc8e8b9aadf264d572"),
				}),
			),
			vec![(Location::new(0, Here), 2000000000)],
		),
		// 0x9e9cd56a9605417f6c060f5f67b11ea938ea19b71a52416884c0fdea305f2c93, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("7a290206ed2c9a22bd9ab4481fd1dad14dbb9ffd6544b4dda302ac5c2d02fe48"),
				}),
			),
			vec![(Location::new(0, Here), 276000000)],
		),
		// 0xa04b00171c564bdaaa2f9a19a2056414c5ed423c58f2c67115c2598b68395d0e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("ba13b200f26e97fc1b29b6d9870117a8de60f13bd50d328a24871c95643d0336"),
				}),
			),
			vec![(Location::new(0, Here), 1500000000)],
		),
		// 0xa077214dcec4b18b544abae9813d42b151f94c31452a78fe3cde94e28cdf6ed6, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f469d33cb448852e1c56437bc7bba5010d85aad6931e0270cae135eb0cae4e36"),
				}),
			),
			vec![(Location::new(0, Here), 34262763844)],
		),
		// 0xa07f34dd7ba7fb2f69223b7427c827fc37ff71e0417b3fcbc774349c8a15640c, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 70052958)],
		),
		// 0xa19bd5fa0b955693c9fa4cab9d1f2be60ef9a362187165ed0c5427ab7e56d338, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2034))),
			vec![(Location::new(0, Here), 50000000)],
		),
		// 0xa20c4757ddaec3537e1bde43b0855e25f96a764497963325c20f47a9f8f5dc79, trapped 8 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 151838929)],
		),
		// 0xa2a0053396796b77928ce85dec306c97d056561a0ce943c0afbf40055c984a36, trapped 4 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14874341)],
		),
		// 0xa407a968c8715eb46eb60d2baba75e091b006a24786ddbb9a7d00e042bb2da5e, trapped 4 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 64745492)],
		),
		// 0xa4f61406127f5484a0dcee949c6a1c63dface2bdd9efdebf3744d72b6f5aa7be, trapped 12 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14546974)],
		),
		// 0xa51efcea70f5effb42df90532cdbb247072cb3923f92720fc948fda884616a7c, trapped 6 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2034))),
			vec![(Location::new(0, Here), 1000000)],
		),
		// 0xa58f7414ae5b87410b635f53249291a65f69f75302befe4827282416b2fcbb46, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14883896)],
		),
		// 0xa59cafbbeedff17a3328f7b628e0aa086a7cc7ba66ffeb0e233e5249c003a635, trapped 5 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 124041515)],
		),
		// 0xa5f8aea344ae721afd1b377ef7d191d41d1410a8c17f83367c885b5b56500b5a, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2094))),
			vec![(Location::new(0, Here), 1000000)],
		),
		// 0xa6de8e27da1da87d5687a7ac590b4e495df9043bc765f46312d64481ad11a9e7, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("32a60f3b246593b30043cd0062f2704bdbd8ccc16478232f663735e691dfb72e"),
				}),
			),
			vec![(Location::new(0, Here), 1010000000)],
		),
		// 0xa7545be5f77e16d05f0f36622b2eba3975126da14dc3f726491f052aee1f0a4d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("4040a3a0eceb193dc7f606f22b5a8ba7355a2c3e42fac9981053e277a4340575"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0xa7669b63750fe5caec82c2b6c121b27a87056da9512a7d13ff3c3e378360434e, trapped 23 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 120914362)],
		),
		// 0xa88c7966dc260471fbe63cd9b89392aef7955a8fad50980f1c835329d793cbb2, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b8c903f50a2d9620f88fa8c7558733c0b8c884a5c9e15c9e441ccbd1bbd9f64d"),
				}),
			),
			vec![(Location::new(0, Here), 20000000000)],
		),
		// 0xa8a8727017a4354027fb516d05d0c52c67023de3642cd4ca7a3fe0dc307c55a4, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("2482d6d8eedef409310a62e04215e3c24e360d997edd6008b63161bbae41a82f"),
				}),
			),
			vec![(Location::new(0, Here), 1500000000)],
		),
		// 0xa992c062aca27203810e84d320f2b66c2438ec94bafb4f797509a3f04f24e398, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3ece25c1c83eb0b5c08f71d0d0783c8fccef5cbd2fcbd64e8708cb8d001f734d"),
				}),
			),
			vec![(Location::new(0, Here), 15000000000)],
		),
		// 0xaa972ec636356d54daf885677dcf7919d4e3ff4f5d9a7e636aef18553f7336ea, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("8862287ab2c80f17a1aad401efe5dee52750255f20d239dfcad964b423078220"),
				}),
			),
			vec![(Location::new(0, Here), 22834988867)],
		),
		// 0xab6e0d6b1710c213c9922d372823a4697eebc6e091316dda2bbc4bbfe404bef0, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2011))),
			vec![(Location::new(0, Here), 290812090)],
		),
		// 0xac8ffec9e8bc2cfe62103c6795907c15210a7e14d9500f701131d8ae985ac4e3, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("14b7747801cfa786bf595f504ae35aad5d13cff01be9e277c6ebefe959bf8e02"),
				}),
			),
			vec![(Location::new(0, Here), 3000000000)],
		),
		// 0xae6266cb463832d7bcab87de17bbcd9c67ed8744369760f46bd661d1adf060ca, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("98b6713246495f58f460f7be9f5984c804dc45a99fa3124e9d819ab965fb3a09"),
				}),
			),
			vec![(Location::new(0, Here), 10200000000)],
		),
		// 0xafdec3f38502f40d15b908c18789548dbccb347a41495079308f83c45eaec075, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 411986485)],
		),
		// 0xafe1e6df7feb9b29dfaa0749715c6a7c12798cb4c912a31bcda099f1c5706a09, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b4d457d2844b6c4e3f914c7a867071ea91bb9f87bd02fd5ddb61eeb7e3983343"),
				}),
			),
			vec![(Location::new(0, Here), 18899612001)],
		),
		// 0xb1307e29629edd00ceba30f1525fb4d627989247a27ab57552865e3ce5fc5a05, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("94f205712fb03e166c00073dc45531c95869e91ea47429aa792bbb835423590a"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0xb2923dc85f47feecaf39357b6c935da01c0771ab3a647ea826bf182c1971a1f8, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("c043b61c9cbef0bfcb45aadec7d9940af68368fb23dc663bd6611148b55ac62c"),
				}),
			),
			vec![(Location::new(0, Here), 104792511709)],
		),
		// 0xb29d75b50479dedef203a8fa62fd34b093a694ede50be383b322a03aacc65e9d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("26a57f1538d3fca05514a418b8f17dff91a8a6fede0027aa04986a50b3983f18"),
				}),
			),
			vec![(Location::new(0, Here), 5000000000)],
		),
		// 0xb30cd078dd432a6c9b38c7db2ce78623b65dc5b7a44b81f685363e95d3984ea7, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("2001e48d1f95e53b93445403eaa85c75aaf397ebb4a9cde8330daa05f0b6526d"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0xb3143eb2514578fd5ce61b7e7480033b1dee08365765785999218d1b67836f9f, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("8043c9cee80e4e21b23ee3838d7e199a8dda7b81572c5cacaa9c66063985d169"),
				}),
			),
			vec![(Location::new(0, Here), 4000000000)],
		),
		// 0xb3c3d01e8d4283fd1b4b2a2843a4750575f97fafd3913711e156695ea9042d7e, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2034))),
			vec![(Location::new(0, Here), 400000000)],
		),
		// 0xb3cae29f99f1776d99e1de2b16da22dd4c03eb395edd215e53e15fe5b3c7056d, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 108702763)],
		),
		// 0xb3d56de09af3ccb55055152efe3c50fdfce39588eafed7a352dde9131ce73193, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2030))),
			vec![(Location::new(0, Here), 100000000)],
		),
		// 0xb4e33a77146ceee2ea1fa24cfbeaa6be2b4cf115c022296646e4f3dab8f905e1, trapped 22 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 120342660)],
		),
		// 0xb53b7b77dacf2a37a34dff7511d2fac1410360f7ab46ebea03f635758958cf92, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("42024cf5b0ec72a71039cb30ec10adfaebdd1b4392b602dd5614cc1938d9e257"),
				}),
			),
			vec![(Location::new(0, Here), 2101433579)],
		),
		// 0xb5ce7543622ae91c81bec7954b9c17c6fe36dbeedd4c17c5db97606533977f58, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("98b6713246495f58f460f7be9f5984c804dc45a99fa3124e9d819ab965fb3a09"),
				}),
			),
			vec![(Location::new(0, Here), 16000000000)],
		),
		// 0xb659bf869d6a4af9d49097bf844c831f53b29701b3767b47d8e8a996696f7234, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("66434a73dd23740651adc13748bff7bd75eafcf56d105930aeb54dfb5df56632"),
				}),
			),
			vec![(Location::new(0, Here), 800000000)],
		),
		// 0xb7c4ae893ec7be0a492e656667258973a0bac5deb14696eb7593dc9abf643a06, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("98efa8719a758eb9583ff1be38548dceecc2217a65d28b88bc73b8d399d99f36"),
				}),
			),
			vec![(Location::new(0, Here), 339000000000)],
		),
		// 0xb9ff721842068e2e0e39a2217ed878fef9f785d312381d2862b7fcb1b9570a66, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("28c75623fcafd011fcfdc3aaa8b8845b9080624e88b1bc9fe8648242ce62cc27"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0xba709eb8a8fe1bd88cf8b960c019527cc954b09240f84c0219f3f1eed36f7de0, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 300000000)],
		),
		// 0xba91a755aec9d3bab06080b4287819ddd4967ee5596fe8d656d30edd52ce1f30, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 439222818)],
		),
		// 0xbb6217c44e7338fab5fd66329c29ac5afa69ce50402f7679fc563046fad4456e, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 83004259)],
		),
		// 0xbc525b649a5c62fd77a4af02e41822ee93ae6c7ea9f73120f6f17c405786cd90, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("6c7f8853adbe10382e62b02640021149bf4df84f95a30efac679a23920814165"),
				}),
			),
			vec![(Location::new(0, Here), 800000000)],
		),
		// 0xbc6f648f4bd06048d0bb56a1985e23da1673d9cf2bb1fae479c3ccf17164ad80, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("603a3a0ee6263dba53fbfc07ddb3ae54904ef1436cb60c2fbfb7ec53ac038612"),
				}),
			),
			vec![(Location::new(0, Here), 1100000000)],
		),
		// 0xbcdbfca33094049eafbcdf3e15bf433ea6f2d149a691b934147dab5776474036, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("08ec2f6212e862ba754d82ed97359d076c003996ff15ed1eae06ad369c7ae008"),
				}),
			),
			vec![(Location::new(0, Here), 8816310685)],
		),
		// 0xbe220c41a3a8a0be765d4a60e7b8f05e82af484911a330d39fd48626c0fc5d5a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("50256507ffc7df2097805b31d81ef8fa2dc4f2d3816cb593040b0b558d15615e"),
				}),
			),
			vec![(Location::new(0, Here), 500000000)],
		),
		// 0xbe9d5772fc8115347bdb15642677d9e878cdf649369aa566dad381f30eb57bb6, trapped 26 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 2)],
		),
		// 0xbfffcd766d14335505f79a9195feeb8f29c2e275ed82901576843114647a4194, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 250000000)],
		),
		// 0xc14075664109cfed5cf4c4652a1d2b5b149b371f042ece7d9486c10994c17e71, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0xc293d3ca209e095ce2c6e495f861c4e49b6da5b3737d95a0e2d5d62bf9a28036, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 20000000)],
		),
		// 0xc32c61c120f7ea7d103da22d18055f4b47b807371e4205ddf23cde65e2e045b4, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("719cabf9c09b14ccb2d7a362b4d09d5562519cd1c43758df7be4a6c2c18022a7"),
				}),
			),
			vec![(Location::new(0, Here), 2000000000)],
		),
		// 0xc32f6564d138dfb8c445596806447d570de85f770fe05c53248829b472672bdd, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("0c5beab1f7d1c7af5e760fcfc78b67d7f0dc6595d7e19c46c0fbd72bfc11013a"),
				}),
			),
			vec![(Location::new(0, Here), 2560000000)],
		),
		// 0xc41afc2c28a512371186bd042aa76ea4538fcc82636f699064d1c44334be6fc2, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 69778200)],
		),
		// 0xc4406394826bcec5cc7342cbf85a892d8f703af3f2a1b5ecc4a669b4c7872a9a, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("9abef26cf29d2293ca931eb3406fca22081ae1517730cae12b70e8934375ac33"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0xc48a34abfb48775d99e53666b3911dad9e72e8c2ed71e51dae40a3aed10b3efe, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2030))),
			vec![(Location::new(0, Here), 999612730602)],
		),
		// 0xc4dc1e96a4a25a5e78cf5cfc6abad9daff37737d1f9c1561a91c3ddd8027a364, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("5af3b7532dfc2e2344722756f73ee90fb8612212bee85402799c10670d666f35"),
				}),
			),
			vec![(Location::new(0, Here), 402005000000)],
		),
		// 0xc55e65b736355243952d10b825cd7bc6cb49352c0c74cabb3aec273a43910dff, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("4ca856db767338d59d7a0cf470a77b6f0963cb3505f317c9c5af04ae6fea3c20"),
				}),
			),
			vec![(Location::new(0, Here), 30000000000)],
		),
		// 0xc5c604889ba6efd26c6f35979bbb35d78fef8fb375b4fb3b02792d1f34ddf470, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 50000)],
		),
		// 0xc64b62ba0aaf5a15439705cbc0964f5e9c8dce4a2ccd5305b837f70df4204e1e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("8e73c2e4d11bcf1e14faab59fc0ecbbb6b1049dceab92b248c0e5ddca184a022"),
				}),
			),
			vec![(Location::new(0, Here), 10007280033)],
		),
		// 0xc704e7be813cfc0c37fec02797bb6a6e834b9fffd196d0ac335e50006fd03fbb, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("487d23431c6992efc0eb8fa14a263a00c4e8d8dfb868495680191a38cbeb203f"),
				}),
			),
			vec![(Location::new(0, Here), 5000000000)],
		),
		// 0xc75544babfa11330a5c5b74625723a974dbedc9511cc356dc23e1830c914e121, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("dc1729f2e4a0e98cebd6b8ea0f59e4b3c64d1bf5526b0a3687d5f1820f74c277"),
				}),
			),
			vec![(Location::new(0, Here), 5000000000)],
		),
		// 0xc8393f37c2a587e4fd253263493c98808e617624e2a709466bfbf036aab803b7, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3cbed14952a216a2e8c3eddd8e84e6523c318001c220d8865532a2849540de37"),
				}),
			),
			vec![(Location::new(0, Here), 1140000000)],
		),
		// 0xc9069b42036d82ae6a77e1a6f9f9107b46b67fab5e167a46842070c678a3f1f1, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2030))),
			vec![(Location::new(0, Here), 999295873822)],
		),
		// 0xc92d6582f37517a89a25796af3f5605b92bce310e85a9c56248a2f708d921ece, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("648881893f7eb98a9e2500902c7f4d226ba1793c79ee44a527294a9fc9137561"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0xc97b995face08c2f43954af629eee28ccc14cebb88d7cf3e100f717378cb595b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("662fa3ffeddf3ff86be59395ade43a5a212dcf5ff66d136f80570d45f1e9ec44"),
				}),
			),
			vec![(Location::new(0, Here), 6200000000)],
		),
		// 0xca6cdfe6ca33833709f9d898dc7967e417e22e15632c25a9c9d229f19279494d, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2034))),
			vec![(Location::new(0, Here), 298698966)],
		),
		// 0xccb3904dd892399a9d90a857924e9001f1073851ba32c7e61aa03f23fcb4d007, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("04c760ba8b16be7af64b5fb7e1b3243abc8a02ffc7e87fde86fa29f6ed3c5776"),
				}),
			),
			vec![(Location::new(0, Here), 19539233076)],
		),
		// 0xccde9b48aa9f30104d71a77b48a83b4ce9f8433a5e0bec3ca6ee661c49ce4529, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("96f1faa126ac6221605a4ade6b451bbea108bafae633201519f5c7873bcf0c4d"),
				}),
			),
			vec![(Location::new(0, Here), 5000000000)],
		),
		// 0xccf5de0e073248c3cdf7e88b71f570826d4fc18b28f050198edd24761e405e1d, trapped 32 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14874342)],
		),
		// 0xcd9f3743d633aa709bde0cc5edb8f2a1c31c8a8c8c6a91cf6dbc5fb36bfde564, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f9fd71fc06841865a042198f628ea03e03a37e1ec7a2dc83a74b56fce0466d22"),
				}),
			),
			vec![(Location::new(0, Here), 2000000000)],
		),
		// 0xce3c0d3d2f786b331aeb53b0da551a8bcd41a0097d2a5d6a49383087a128a59a, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 286708726)],
		),
		// 0xcefac3da94d5e0a79be671f6426a5b66f22e9db4edcc8f32c20f6d37b6430f79, trapped 24 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 67184003)],
		),
		// 0xcf13b31b83c839e5f0f3606091c74f9a3f25d069d39043e5b6f252ace0de95c7, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2030))),
			vec![(Location::new(0, Here), 39620448)],
		),
		// 0xcff2a6412d06a3549be24c50772dd829b43bab52dd0520288960e44876fa691b, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2032))),
			vec![(Location::new(0, Here), 354638726)],
		),
		// 0xd03b3a50899727eeeb6d7c59ef9cba78eebec2f1ca8ab53b42a18a78542f6a13, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3ee875105fb4fac63ee77b393efd6e4c3da13c67354b0953d40d63762f9ced79"),
				}),
			),
			vec![(Location::new(0, Here), 30000000000)],
		),
		// 0xd0b1abce29e0994e26e0515c90c5c23312b1262ed1ac56b124aa3b5b5e69005d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("96427ffe0d68b65e57d5f32ae674cf85960b350cf32c66be067ce89c7c52642b"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0xd0cc6458627f17e1ace3e1f9a014942f0030406eb584eb1821ffd2e069de8f8c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 410376571)],
		),
		// 0xd0ff6c25130a5f76e1bdc640db0e1bfec4445164dd9ebfb9f2ef3d4ff73ac6e0, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("20a7a06b2c520e61a7c5fc2fdcfaf30f6378859d988a386553a15abee618ae1c"),
				}),
			),
			vec![(Location::new(0, Here), 11915836598)],
		),
		// 0xd1ded0f82d74737427cb941440f98c6b25bf00d56b5bb52d637a55f86dbea620, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("2c1e52e0278fc12854931e99b3fff25f977b43d7d66deced284ad18df8027824"),
				}),
			),
			vec![(Location::new(0, Here), 7000000000)],
		),
		// 0xd204d287c5cfcf3e4f175102d063269d99cf65f2cfcc9585402d4e83366d0c2c, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("ceed37859d8d42d66ef4ffbb614786033bcc70e7c9930fe70442c32951f507a6"),
				}),
			),
			vec![(Location::new(0, Here), 2000000000)],
		),
		// 0xd228e8f211441db3409f9bf15a0fcc7169ad5f103081bc8a8a102f84ddc14c3d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("0e2b10722f95fc50084f352bea85f40e56cd2de454b8da354f1245bedc754f12"),
				}),
			),
			vec![(Location::new(0, Here), 11000000000)],
		),
		// 0xd340dc488ceff2beea9989091fe674fd4ee129d855e98d5af0377914245e1746, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("fc9b8a297796224716c4b5a1eb81b0d8e1c88d225943e428bac1ae66cd867d3c"),
				}),
			),
			vec![(Location::new(0, Here), 14957339704)],
		),
		// 0xd40fb8f30d9f09dbc92150a777368532297ab5ca86fd9ce0a898acee7360270d, trapped 6 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 5000000)],
		),
		// 0xd4cce9e1574429fca096f4784bdd8e7739db3f460e7d7de11b0a4bf5fd30b5e5, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("dc186b6b89d81601aa95e85231712786d30d6a2747b92280280327b9f328f615"),
				}),
			),
			vec![(Location::new(0, Here), 49200000000)],
		),
		// 0xd4d1e3004dfa228f5bb4a8d9eb29ba94e9f7d640b3b74e4352f1511003068a7e, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14939755)],
		),
		// 0xd5bb33d3d705d5135b1e6c9458198c23b311dd52ebb2e3e275ef195561aac0fe, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("4202bb504c7e2a7ce7d1b9c99f541f89b13bf460ae66504a4b88f9083ba2b95e"),
				}),
			),
			vec![(Location::new(0, Here), 23729763573)],
		),
		// 0xd5fc022e7d6914e9306abfe0cfd3f8245720fdc51c5bcbab6433d869940e5679, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("ac9584a47b6c2686c1418bdf6c229b5ff11c3250e213395c0ab8213b782c3870"),
				}),
			),
			vec![(Location::new(0, Here), 20000000000)],
		),
		// 0xd68d285d8e7d76783e02aeb9976d69c43f2f8a1d8cda85790cf229e6e1f73845, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 37209527)],
		),
		// 0xd710c1893825b5ec9c83df7e330c13daec672a672ca455716f8304f35c60bd61, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2030))),
			vec![(Location::new(0, Here), 50000000)],
		),
		// 0xd835edcc10c9c06b5972b2cefa21c99f4473cfbd8faa8f324f68eb6524d81e38, trapped 8 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 82691777)],
		),
		// 0xd97b28d9df1c69b9e8cded23b5690eb7a57996d951085fa8d6bc244d1cd3295f, trapped 8 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 650697772)],
		),
		// 0xda36cfac58d1b140ad03a6dcebc4fce4d6e17028442a0ad349330da4a88ed522, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("60ec48c855c1d00b12b4ee93c1096c00fbf7646342e7738e094de2052e552a28"),
				}),
			),
			vec![(Location::new(0, Here), 20000000000)],
		),
		// 0xda54e9a0a64157d550b1c0d81bb51e51e68be3b054ec38746fffaf080fefbaf3, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("3ca1f0fb752d9762d8c252f2f5fddba0d37e7adb047cee6852358db69bf23118"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0xdc6754ab4777968ac0f7020203207e1d3a794205f6f1500f59efeef80601e3cd, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("dcc59abc15294f8e9ee3bc39d665c476be6cab4a66cbeb57ac4c743257b0532d"),
				}),
			),
			vec![(Location::new(0, Here), 2000000000)],
		),
		// 0xdcb4ff7cb54c4280b321ffcd59eb45141cee3014df29a1d06570cf461a1e0f5d, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2032))),
			vec![(Location::new(0, Here), 436708726)],
		),
		// 0xdd746546f334aef8e73bd828f1aa681eafd5481c0e33ce6be7656b94aebeab6c, trapped 15 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2030))),
			vec![(Location::new(0, Here), 1815630047)],
		),
		// 0xdd97f7317d78c82f728e207ebf6c7bea36ff81a720fb03bbca8345aa392e52bd, trapped 2 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 83007574)],
		),
		// 0xded0a005b5799901076a4f1b807d09d1828f0df09ec636ac53ae819254fb55d7, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("75362ef9dd767258ebdba592945e15d5769a51365c7583c257f8ed7ee7953388"),
				}),
			),
			vec![(Location::new(0, Here), 4000000000)],
		),
		// 0xdedef0687770fc0b49e4d3771a09c0b4f23c7b217f54390ad0cb0709af08727a, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 205263969)],
		),
		// 0xdf2e1ed039c955ec255957094e9637dedc298cfbe6eb481c433b3f1697c18cb5, trapped 136 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 179194269)],
		),
		// 0xdf90ce9da43127a77a12193b3e5ecb1c23545fe1ec7035a72f17f551e67dda93, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("1074dd54f8c0833d249087fd2fc116b11a65b3d3e850ba2859af6d48e50ab23e"),
				}),
			),
			vec![(Location::new(0, Here), 200000000)],
		),
		// 0xe07e3efa2a79bbe5060c5919af00cb6e94c50c808595912d2868c5d464dbd52e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2037))),
			vec![(Location::new(0, Here), 99988406760)],
		),
		// 0xe094597ec8951bc71d1d4e05a3e105a3c4e4b95b4db0e7724d765fc1a28db701, trapped 56 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 236991162)],
		),
		// 0xe0996da43ae94c1898814fbc86fc8b521267c51ca5df3d1464c8d873fecf8c3e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 124439420)],
		),
		// 0xe0b9938ab532102d5978e1f97b5138b97abaf1dc16ee10bc6a209e3d32bfa7db, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 1489)],
		),
		// 0xe2df49fd967e105fb37c7e234734cbb14be1166aa82f6eab3beb439dac428830, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("e621f13d367c11cc86886249b706b7dc7d57237db3c5329aacb338911c05fd04"),
				}),
			),
			vec![(Location::new(0, Here), 1000000000)],
		),
		// 0xe2f61d19d12b3b0bf02e9a7d99164057a5285156df7115ec93c453f744a5f8fb, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("cc0725399ef84629cc28556ea0076cae9e32a61cb1d363c2acf99e5bfa3cb513"),
				}),
			),
			vec![(Location::new(0, Here), 12000000000)],
		),
		// 0xe32336539a3c329dbc6932e0e9d059e00bfbfd123b4b4a102b36accb6bb02c26, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("329bdc21b854c8cf1e62de77b6f31fa6476ed2723b956ab0d5439d1fbbadef2d"),
				}),
			),
			vec![(Location::new(0, Here), 33836989832)],
		),
		// 0xe368224fc369d5db0d0679562a69c13faffc1b5504c0796e3e594abfffedea40, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 422353916)],
		),
		// 0xe3ab7de41bd8dc004c386a2c8e656345d53db7265396dcedddd55c8b7583e17e, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("5e3cc5dec5a88f78ec124df7290d6f6d81eca00422d428b2deaf63dbf22ce132"),
				}),
			),
			vec![(Location::new(0, Here), 15709667235)],
		),
		// 0xe3b12f83c034525576f900de0e1f9f9d19dd291526b9d0b9ed0b9ee6387b7f30, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("e4a32b545b122e33c24f7d69430d54e08e65950148299d6a1a6f49408cc2d63b"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0xe446fee8c42f8056423e29cb0158fa5fe7ea82172cbafac68c5b49521a874fbc, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 292879072)],
		),
		// 0xe4bc86b20789c0b96637f4323baf0643f54d6e7ac9e82bd16cd7fe621370e283, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 412054727)],
		),
		// 0xe68dba08692c69f5644a5646b218491b1da81a20c282fe99a5335585d21b2203, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("f63145924c63f0e5f2e0046d565ef709a6044db15cf493842975945cc85b9c26"),
				}),
			),
			vec![(Location::new(0, Here), 10803969690)],
		),
		// 0xe6b641403c5397bc817851852dd054ae6f8e278c2f635c978a294d9d51c1178d, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("0426ac60d06eacbb006f7151a76a9fc95e010aa8360e82c405d1306bc9cb8811"),
				}),
			),
			vec![(Location::new(0, Here), 10368400915)],
		),
		// 0xe73b13c8951fc1b1e7bc322511121f65b243721d938d036260d86a144cfc0fc8, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 13071342)],
		),
		// 0xe75543b8834fa0d16753cd64fa6d6f00440e8ece5b154fbf54bfd76b70218c3b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("28fc42ad44eed23ce4efac140765e562e49d3fb22e93f042e7f4c8cf6fb8c747"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0xe80da1e91514835716e73da5872f37f668ddd3762a55d036db20bc428310fe58, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 267799439)],
		),
		// 0xe8669c47c7f6aa6c6d3a029b6ed657a5e441a7f2144dfae58887f1488d76ddd8, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("202498d05d4a8a65402b33dd83d6426a88e3f0d9c30bed919165ed274d106048"),
				}),
			),
			vec![(Location::new(0, Here), 3000000000)],
		),
		// 0xe89aee3f14865f44f52e5ecd7e890349b268c5aab3a477514544da0b4d50b1fd, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("b4830ef6874b1d6b91e043ae3bd07425b34a9e240c1e67be77278be0b5285170"),
				}),
			),
			vec![(Location::new(0, Here), 12000000000)],
		),
		// 0xe9eb14e5393af6cd1f9aedeaf4672dc42ba8a48f0e138cc57c975439008db9a3, trapped 7 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 406806403)],
		),
		// 0xea54854494c9a54775f5da15d40244010f7d4f763c3fe7910bef0ed43049428b, trapped 8 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 411547600)],
		),
		// 0xeb4d1193ab315fc3a99fe7a5ac97c287122f11f3d65a6345e0f18cd39d702fe6, trapped 10 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 412058742)],
		),
		// 0xebe7954277c9d40d1cb1ca4d67c7ac1d7d3c5d8fe89037e226ff486182e276d7, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("80b82857812caa107b9fced4e7f9369e994ac994483894cf1aa954fb99501056"),
				}),
			),
			vec![(Location::new(0, Here), 16597077974)],
		),
		// 0xec07bf9ea5bbe95d1f5aafb9d1c36d7a033af929ca22b1cf19f8d63ca73eb93e, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 124444823)],
		),
		// 0xed85f4c6524f091e3e4b56c1814b8e97d38b09751b88ad09a27c294a21fe11bf, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("9bd07c149c29e446d79ba5b6a00fd89695a4413d6d43b8c482c7af83d60a0d66"),
				}),
			),
			vec![(Location::new(0, Here), 1999000000)],
		),
		// 0xed94b2a28398cc0e1c521db4178fbe7fd85e59312438c5e02133125f33554a8c, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 29852)],
		),
		// 0xeda9b70a197cdfc2a8040e13e342b8c6b03afb7aa3bf449f28d456fdc76c99ad, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("7a9fef48e11a0a86d886ffbd72349f2fe84a05ec759d87fe97525d89441dd15e"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0xee169bab02330aebb2cfcea2f3f8a32f10ae9c8a0549ed946c3f123b03d129f1, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("421515409927b9fd7925e01f191b819c1f6187b1e2059ac1bdb58a4e7a82ca1f"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0xee724fc5c3c42799052f101d4147fbceaadd04810c9c98f8340ea2315602ce9f, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2104))),
			vec![(Location::new(0, Here), 9362262333)],
		),
		// 0xef9e0f97449e1c8150b8352dae7a6a3dd97f76e8bace82e8f27e63f9076ac4f3, trapped 4 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2032))),
			vec![(Location::new(0, Here), 250000000)],
		),
		// 0xf06080ff6da7b38269cf34c03e192a99ac62eca7950eaa668fc36e39e4c50347, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("bc99c7d95cc8543ce69ad6a63f02dac56203e3c7559e7c577dc23e667b4c3d31"),
				}),
			),
			vec![(Location::new(0, Here), 13660579679)],
		),
		// 0xf0a41727c81bb61cbcb98f732043368e2d4730b3d13dd9e0c630a69048c6e09a, trapped 12 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14890233)],
		),
		// 0xf1da055e856a7453c8f66836ceb643dd82f1f5dd65f68dca27c28a8a38b4947a, trapped 8 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 15072132)],
		),
		// 0xf28b508e3eeecfa6de335f5882b9dc24f11ab64c57c8c61210e684e6ec73f441, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("0ce19566b91ce60615486881def5769ad158f59c6fd533eed7e0c9e129da831f"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0xf2dc2186e67a9fb29c34b285160d7e6228797c84a0dea672b7b3a8c8a7904eb5, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("d41968097f16f2b4145399e83999e5e7c42cb614db8ad13f7f3a4177c7ea9718"),
				}),
			),
			vec![(Location::new(0, Here), 300000000)],
		),
		// 0xf36aedb607c0b605058f46109ee019b7fcce1ea149bfd358f116b17a1131d1b2, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("423f8a9bfd1e506c24bb85db686106478539dc5198693b79215e1c59540f4335"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0xf3928b7506bdaf0981ffd7a89a32321b9cb54185d491cf68eb6015e8dd23f29b, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("0c2017a4f115c013d899b494c955a7ec4cc9786a3997f1823baacc213896a35a"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0xf63b41fa436fa2106063c0b88e41e50d84d0708712ca08d5edb909c50346814b, trapped 351 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 570937328)],
		),
		// 0xf6815417d3e7d43e91d5fbfadb31f5fe3adae7ec7c921f706625cca58583f783, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("9a2b48a705cfeaea91655d5b44101a27646b285e83b30259fdd1c7df3d110249"),
				}),
			),
			vec![(Location::new(0, Here), 2000000000)],
		),
		// 0xf6c60f528c717cd3df42468cfdf67c78bad444aa6c7a917cbce11b9a4fd99ab0, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14977896)],
		),
		// 0xf6d2ee41f6e8f03e8966c4bf17fb94b7420543312621773b37b542f75d157f77, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("84fc49ce30071ea611731838cc7736113c1ec68fbc47119be8a0805066df9b2b"),
				}),
			),
			vec![(Location::new(0, Here), 212631473)],
		),
		// 0xf6fcce1e3ca79fbbcc962d9945ae92e7fb55491e4d5dc163e0cef6f317dc7f46, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("88f31695b36c8fb6c23f4c31d0c3667ed5a469bc9a99e755c359a05987444c4e"),
				}),
			),
			vec![(Location::new(0, Here), 20000000000)],
		),
		// 0xf79bcb447033b4495db1ca35703fb788c3ad751b3511f195c4ce579b22fa5fe3, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("88a2784070e19c77c82120d20be6cce5831c3df9e918b03b3cde11232c29984b"),
				}),
			),
			vec![(Location::new(0, Here), 10202960100)],
		),
		// 0xf7bfc293531ccbeac909bb09a28b369695ec8f2583a23109d368241ba6ccea4f, trapped 1 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 350000000)],
		),
		// 0xf8f2489d18088d8f34d71f463518c1e5630dd6cdb3bbea9637b2c38493d04d04, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("c09c269b0af30eb09ca32a18db00b80b35fc719eac90c9442ac40021b6f17a0f"),
				}),
			),
			vec![(Location::new(0, Here), 1100000000)],
		),
		// 0xf8ffe6b43a653909f5f95bf6a948798436b530ccc217695f06af79d36407e3f4, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("7a70c47da8f684ddac74e76f387b4f05c2fcddab5fa233807bac9ebc05568379"),
				}),
			),
			vec![(Location::new(0, Here), 12227997661)],
		),
		// 0xf96659208042ba9ab73ea21ec3d1506c7b80d88e2d0264994f77f14de6fe350f, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2000))),
			vec![(Location::new(0, Here), 255000000)],
		),
		// 0xfa3a04c4dcad9ba83573f5f7c0d51e1634eb26a1716761580e48b193dc3ef6de, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("407e568548884028afa484c0711fd5dac7a7a0af8ad97d931801ae1dc38d175f"),
				}),
			),
			vec![(Location::new(0, Here), 11000000000)],
		),
		// 0xfb32c080229c59ba210f3fd484c575be5b5767cff6be433b048c26c5a40f6715, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("583c7917a288bbc382325aa10432c40d98b187356e2d5ca881cc0693b80c807a"),
				}),
			),
			vec![(Location::new(0, Here), 5000000000)],
		),
		// 0xfb68fdee4fd1c8874536c818bd24e8f8acd5714353dd8739cb46da08594b57d9, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("80b82857812caa107b9fced4e7f9369e994ac994483894cf1aa954fb99501056"),
				}),
			),
			vec![(Location::new(0, Here), 15035930000)],
		),
		// 0xfbb45219a07f46a495fda8e457717da131623e627baf097276a1d4c5143d25bc, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("747d348980398d455c566409fd8c1071d65ebbcfc3a1a891e0a40adc8d50be69"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0xfc09a202719e0df6e708d6a8d17c20e0cae203b1abb2db05b5b386303df0d1da, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("164d34ad6a5275322b315afb2cec71ca361304d6fae1a3b4703557539b5e7752"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0xfc0f8ccf7a20673b15de4aa4acc403033e29fe013d16800c701631bd35060eb1, trapped 2 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("d4302e3b7e89f9ed94f487cecf931e712a30f828a7e527ef939071c638eac256"),
				}),
			),
			vec![(Location::new(0, Here), 5000000000)],
		),
		// 0xfc16ff58e647e34a1a157f46058f4b44366ddd83e75d9e79591b206e64c80f65, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("925ff1b300fee1153edba6bafa131bddab6fff9c9294c3fcce741b8fdc93bb16"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
		// 0xfcd447d957a33219415cea291bbf6dd3ac78624768e7ac188111b1eb1fb9a951, trapped 24 time(s).
		LegacyTrap::new(
			1,
			Location::new(0, X1(Parachain(2004))),
			vec![(Location::new(0, Here), 14640459)],
		),
		// 0xfcd4ecd7d9fe8be99b982eff8ce8bd3ef5148f7cd11bc15624aca83c0e0e2875, trapped 7 time(s).
		LegacyTrap::new(
			3,
			Location::new(0, X1(Parachain(2012))),
			vec![(Location::new(0, Here), 3633419285)],
		),
		// 0xff2378bde0ce479b0067d7494c3a1811c973713ae23d4239cd670d3392a20627, trapped 1 time(s).
		LegacyTrap::new(
			3,
			Location::new(
				0,
				X1(AccountId32 {
					network: Some(NetworkId::Polkadot),
					id: hex!("6643d2bf32b0a1cbaad1b29ddafe188466eff9ed1d49b67eca428f415171956a"),
				}),
			),
			vec![(Location::new(0, Here), 10000000000)],
		),
	]
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The keys of the traps of [`legacy_asset_traps`] on chain, in the same order.
	const HASHES: [[u8; 32]; 390] = [
		hex_literal::hex!("00d8dc46c50b153dab956056fcbbede7e8c22bbd4091b6b0b6fb48383ffcb260"),
		hex_literal::hex!("01003dabc98a99e4939bdad3ea48bea3f6e990c24e247102c1be91ee690f8a97"),
		hex_literal::hex!("01a9c142706cc11d100424c808128c39c72a0e5d4b1e20fee11ad0f432d56bf9"),
		hex_literal::hex!("01f66979fa09c01f8f20d491c15244e21f2cfeef7487183a06c4d0f803cc0a58"),
		hex_literal::hex!("036ba2bfddd0a587e505d6dc4131d7b929c262ffbab03bebb8265dce50161beb"),
		hex_literal::hex!("043c13eed1e2beaa469e05b91a31b51a7567285226aabd77e1cc628455949cbd"),
		hex_literal::hex!("059e9a2c1e35dfe91f25df58e7dc7075605b2a4d9e84856f5eef93c3244a8848"),
		hex_literal::hex!("062cf75258d902306cd99f9478608d2eab4ca34a28a45790b5995aec0fae2259"),
		hex_literal::hex!("0743de1d7ae83c57598c13d27c482d9dc44b0a0116d2ea6ef6f369f865e4163e"),
		hex_literal::hex!("08b76ae7c41629ea9cfd8bfda78938d50a917c1725920c252d86309b65d04d2b"),
		hex_literal::hex!("0936e83229581b0f712cbeb817f822070a6aea0738dd378216ccde72d4ce89cc"),
		hex_literal::hex!("0a374eb19f6685eadcbf5c9f6e8ab7ecd4ca51d7a92ee329923586d08dcb4c0f"),
		hex_literal::hex!("0bae987157bfd73dc04a16432b104769cfc679fc9f429d909cff6fdcc47764f9"),
		hex_literal::hex!("0c169977508b5a19e3468a48a7a93083fa4709efbe77fc6b966dbadacbbd2f18"),
		hex_literal::hex!("0c44f979c5ed4577cdd62a08df80aa262520b670578893f8300766db5d6ef030"),
		hex_literal::hex!("0cd451bdd05d2e7dd790b97de77b946459202755950867239a445a5641d2d18c"),
		hex_literal::hex!("0d6177685df0754ffb02ad86234c9625d8bb3830f32f123407e81ce825ec8f14"),
		hex_literal::hex!("0dedc74ca8c7d431a367d071721857b07f225e846faaed5cfeecdf04f8a6f4ff"),
		hex_literal::hex!("0df3fa4dfc7cce78a20e85a1a6cdf66046cead0be0182b9dff076377e248db01"),
		hex_literal::hex!("0e6951594b2ef6fdfb2073d98e3901d7e50588f75a70a22e54b0ec5c9328a94f"),
		hex_literal::hex!("0ec024afd31c4c8722516cf36b59ac0d1ad0d1d29f16252735fb1ba6070a6bb6"),
		hex_literal::hex!("11004877c3ee53bbdd6013e3fb618e01c46ad688ef17f7fb6ea1a806f2589219"),
		hex_literal::hex!("142afc9fc87f8000b40a4c01dcbfaee0b9df3f35b4dda9624aa298d27669519b"),
		hex_literal::hex!("14c895f1f4e7a9f7787f579afcbd485daa61f12401e6eb7f3c6387150d2f5de9"),
		hex_literal::hex!("15c5cb195072f8a6cc48f3d39d6e79f94a897a1dbe5472f859faaac46655be89"),
		hex_literal::hex!("1632a8271754432a3bc7f329c8b1fed052fd63086d098ee5e3acc56433c34b93"),
		hex_literal::hex!("168da5aa188ee42111be705497641586baa8aa81d61d3822a0b8bc75de7483d3"),
		hex_literal::hex!("1722cad7f307c35efdf6b7817bbffdc63f176c84e7e18e8ce80b914ddfb0d78f"),
		hex_literal::hex!("178aae11e1bb38646ab671f9ac090cb64375d49833f2b94823cc6a82124da17e"),
		hex_literal::hex!("1904283ddd51146d50c38f41120a9bde6071cb3048914e177c89db2afdd397cd"),
		hex_literal::hex!("19674e1a9eb6d6ca11800b1d24e32399f7853aeafe07bfdf3cd7765dd3e87eb5"),
		hex_literal::hex!("19d8616952f13c8c32f40bae71af5994c5e91455b2428cd0e91013f09cf7b029"),
		hex_literal::hex!("1a29d0cc3403796fc1d60aed6fd80c28a2b21f6f44dc2af427f7685bfe14a5c7"),
		hex_literal::hex!("1b0df88cdab1bffbfe8db383bb4461d2225c339684f2d78e1ed687a534baffdc"),
		hex_literal::hex!("1b9e5c6aed97ff55da0218adc9449817f3ce00d8967382e156f00c771a61150e"),
		hex_literal::hex!("1c018e74af6d827233fb94f4321a8bc359f0c7610fdecdebe03f7336202fd251"),
		hex_literal::hex!("1c01acce20821cf2bb61529081b70685daefdc238ef2fa80334687c49038a23f"),
		hex_literal::hex!("1eab1cc5c8eeb755eab24df41c2b97e1bd50c1c8c1a4597d7adb9600977c4829"),
		hex_literal::hex!("1f110fdbeed7ac3a079589a47fac88c7fd7b444dffb18aa6dd92ac44fc72c8e8"),
		hex_literal::hex!("1f901f49fb1f35bcd47ca589962c1df3bb8af6bb842f75feae4a5a15049a48ab"),
		hex_literal::hex!("20263c0575fe208cbbae6cf57650fcbcea083cea198718eaf23f50de661299aa"),
		hex_literal::hex!("207f1d4d4099dbbc6874e9039c94eb576a9431e02b31ce97d771ce0fe9779612"),
		hex_literal::hex!("20a58038ddd7aa1249ef22a419385b502a9210331863876b87ae5c5a2c29a9dd"),
		hex_literal::hex!("20d0c2646b4c209332edc1f3f689b3775557355d66e91352daea46c5afcbe2f3"),
		hex_literal::hex!("20eea506137c9c2f739b2981f2e500943642a4e26aa0d3835ec5667afd8f3b50"),
		hex_literal::hex!("20f28a5a2de7df7cfafd235f756806e594ee7f38e10db2f349b8f05d25760d93"),
		hex_literal::hex!("22780e861ec2d3c73569d217e6e9349f7c9d05ca26215e5fe771bae44d5f3447"),
		hex_literal::hex!("246c7e329f38e7b3a5ab09a7f8b6530c2851a8916f715ff459307a9469163988"),
		hex_literal::hex!("2472d24453b735f1a19fd351c3d21e5697cd0a887efeece6605645de5c3e8b14"),
		hex_literal::hex!("25952058efade34d71d4a09f98cb55709c88531d5dfc2b0355e470e914765b18"),
		hex_literal::hex!("25afab43925ee4d44a089f3aed929eb6acd391e6dcfc091cfc0d64082aab3f38"),
		hex_literal::hex!("274e920af8aa3b1feca876ca126ec3010a4d8560a1bcd02c6cca49ff82d593de"),
		hex_literal::hex!("27c92161b3b331f38ecd608e9de5311e206c8c9b4cc6b92ab929f5bd94ea431c"),
		hex_literal::hex!("27e02dac023b3ff7b47e150f6557fbb57f1943fdfbb8dd3a01a0ac1ea46b66b8"),
		hex_literal::hex!("27fed032496c71170359d889cd55131c0200fc031275c373566fec9df06432ad"),
		hex_literal::hex!("2824a2cb2e48221c125cbd5fde104cdbcada8262205a69c99d1b21ca2a319ca1"),
		hex_literal::hex!("293d374ec942ec9157ea4df685a2155ac3d3216cb58df616e28b9804e30487bd"),
		hex_literal::hex!("29df257bc62ba38ee21fbd0ce640d98e22fe65922ffe8effbac3d07e9f750252"),
		hex_literal::hex!("2a0ba0e55d7a6c99ed12be176c0bfb47f80e46a351939feb072e2b12752fadff"),
		hex_literal::hex!("2b1577534e29e88e010377222431dba6acaef3702a06633d9196c07cab02cc6d"),
		hex_literal::hex!("2b8229ecf76aa57ec38094fe84164e74e4b86c9017b126a2e0bd20b94a4c4dab"),
		hex_literal::hex!("2d444d97665a8dac94953d46c1aa4cac4a03255e8abc538d66e24368a100674e"),
		hex_literal::hex!("2e196b95cf1c7de9bb8f7e3178cdf72467b3bc37db5d0d8d677c8f17d38798db"),
		hex_literal::hex!("2e684664b8cd3a582bfd854b9f8fb5a699493084df4bd2fed95c26b893fb8ec4"),
		hex_literal::hex!("2eca112a584ece165aee1dd74bcceea04b45e22219099dacd012634980686776"),
		hex_literal::hex!("2f69af74321f5ce80c6889c500eb4f29848aec47d22d8e44b5ef5d6fd02c323b"),
		hex_literal::hex!("2fea42adbbb427ed011252e7548477204c9050a8dc2d6e752e7f7fa1d31efefb"),
		hex_literal::hex!("3062742ac74a4af6d11b45efb3def1401186d0a9f1eb10bff3bad755d95b86c1"),
		hex_literal::hex!("30715e4211d2b794b8c572250e8b4f15af8f1638f28c852720a279ec4efea049"),
		hex_literal::hex!("30a1345856b9c83808b990570fe2a85c1a8feb26e8759fbe3e7bc00e1c449f8d"),
		hex_literal::hex!("31491d1f28b68254f35e998982a3a41829de16f709813f2c8576eda934a3adb7"),
		hex_literal::hex!("3187036ef4d5d9e1771b33a0b0992eba0a198e0ac350c9fc608bf5fc18036baf"),
		hex_literal::hex!("31bc51a1c5c17e39be53a2bbd2566dae91fea9714459bf7e7bccebc4e9d02c8f"),
		hex_literal::hex!("31dd314dfe2b1c0b8720321c9e417009ac73178e190bdce9f74b8d40bbe84ba9"),
		hex_literal::hex!("32994fa0c9ec99c3e05c2691f6c180759936c4a6d08f1392fcc576458fdced74"),
		hex_literal::hex!("3523230a48409a2ca52a3ce535050febe8169d69ac40faac442f9d7e3ddda43d"),
		hex_literal::hex!("360797a9fc2b4b7df54dce81407b9b2313c485bb830f31637630d34579f84521"),
		hex_literal::hex!("36b86bcc4789e396d2bbaa7fe9ac18531849f7631620187999b0a41c597ce694"),
		hex_literal::hex!("372b785580fc389364c2e84c6bdec264e0900cfce27edf9e849dac4ae4f4db55"),
		hex_literal::hex!("39195517dfed830e481cef56f0f5670760a80595e583aa2df6ad774ce8ddb407"),
		hex_literal::hex!("393aa4d8a3656cc4591851237c2c04cbe39f86a0b1b2754be624f782f292cee1"),
		hex_literal::hex!("3ad7954d7117b29c51015eb7aa658b25365b69c90c9601a1b3e649a78c044b0a"),
		hex_literal::hex!("3b913b2b83f359a931b0a44e75b5a98c61ac241734580ac38d5e057bfc8d57ba"),
		hex_literal::hex!("3ccea89b2e32cd4b7ac483dc5889fa3076b3a7c60a4465d4c1864822029957b9"),
		hex_literal::hex!("3d531cb4f788752ca05eaca7ff586ba34f791e27659adbf9ed2b3d42c1df923c"),
		hex_literal::hex!("3dfea4584112f2f24a71eedce0c7644fcd93c1f887787c94fff1cc6bd11bce23"),
		hex_literal::hex!("3efd948392d3e5d3cc63a5e4f40681d9783ad2720038921da7589f6e4a2a04d0"),
		hex_literal::hex!("402e753e99a9271feef68cd06d66a49f9b52fc031e8a9f5f83cef987051d8e02"),
		hex_literal::hex!("403141a8c31a809db9661c4c884c4828e2b7b461792817df828e45405b583634"),
		hex_literal::hex!("4087841f47c51d705151b4cf40bed0fe723a0ef477af47fe7adf555c10f669de"),
		hex_literal::hex!("4090ccf3bd1d68eaeb9ea61adfae576ec1618ec8e603c918732af91d2b5da0b7"),
		hex_literal::hex!("40fd7183a2e6640a8164ef511c625ba4e20dbab04c5ca1f8de6e8e8d8ba7da2a"),
		hex_literal::hex!("4127f9236467080756f4a389b4a3980ee4d3b260ca876c3209370d2aa914dfb8"),
		hex_literal::hex!("417aa2e7c548075d42780e5488ded66e224e72c866ee77f5d59cbf63ed6bde85"),
		hex_literal::hex!("41c68706aab0540f9ef536650ba3152483fa42e5186a7dc6500cbbedff2a54c1"),
		hex_literal::hex!("41f7bcd53574c3612a464209bb9ba799b3f8a5ef0c70f2155eb28c2ea9421649"),
		hex_literal::hex!("42f4682addde070adc4a0bd4bf2f9058be362a7c448ad3b1421f1e3ec907ea88"),
		hex_literal::hex!("4401175b8a660b9d9f54aff6b1ba524cdb9519177976622b98d5775d8af66506"),
		hex_literal::hex!("44bd3bf011d4a0c0e0a23c00b6a4dc729dcc9d0209ffa7d1da738f354f6e5eed"),
		hex_literal::hex!("44c58373a40f5b0f596aebcd1aa56b24e48ffab06249be428894e6ba2964a602"),
		hex_literal::hex!("46e1fa110d361d3010f5b6067f4f23ee12a2e4bad1bdee1e0f6370eae0fb4606"),
		hex_literal::hex!("475d78d3de0c0e2f9ecc8ee3eb6a2d5174c2140f2f907fd6b681f93c2854e2cd"),
		hex_literal::hex!("4797e4cd9215fe1b43ce4d428de9862d824d1c57d321f88de21e5280c01f87de"),
		hex_literal::hex!("47e76c633404595d9a691bef221282c0be2b71f734ac004b5b753a638ee909a6"),
		hex_literal::hex!("48985f60edad6e69d997aa6ccace2d367a0861475822559284c2b1b357f415b6"),
		hex_literal::hex!("4a91ee79ce5b7e00a5d38f2a293bb172c8f06cd391990277a07a2d2d5d517c24"),
		hex_literal::hex!("4aef2210415fce49fcd2735693c175bcdb876f2b98f72aebe85fe64a08d5d16a"),
		hex_literal::hex!("4b31f37036c9d90dcd237cb256cc6db5a4a0ae00932c6f20e5f1a58c615902c8"),
		hex_literal::hex!("4bf5c8615786198534ac45578afefabd6c205267688730e48e65265362821606"),
		hex_literal::hex!("4c63350cb30a23332b96bfc159ba2de9223ec88c375b7ba8a96043665a030895"),
		hex_literal::hex!("4f43b895654225e0caba306e5344ec8abe7e84af7894f71208e5d4ee45d27d2b"),
		hex_literal::hex!("4f809373513e43e8b923c21bc417e03ef7f6a2597f69a1135d036f04753c49e6"),
		hex_literal::hex!("4fb5411097f019d0436f200b80d146df4309a3d1c6bb752244b50be3f914bc1d"),
		hex_literal::hex!("4ff0c2804367f170506ff8732390cf1d6340bcbafdea203e89d28c6dd6a295e5"),
		hex_literal::hex!("504493636350d7cb694ac9972969344ee2f2ad8fe1eee3f9c55b349a5b4bb527"),
		hex_literal::hex!("515b79e55dd3af4558fab164224ff2f3d438cfc2b0592759ccda573395688c8b"),
		hex_literal::hex!("524c5419626d753fa43f01cf4b775f50d76e5f5d2318ead0ee9bebf44aa57855"),
		hex_literal::hex!("5344746d6a17f13edc764694655ea6225742058a60bd9d2b83389d7a6ae59103"),
		hex_literal::hex!("5393da2f5504b409b85b6ae882b00b5de586f34a2d9bf77e9fe447de284ec1f8"),
		hex_literal::hex!("53d142de3d6c6ec56db1d14d1a277d489bf519cb1873ccc56c027a2eadd60134"),
		hex_literal::hex!("54bcc93b39d4a17badf79ee97722e3b18afafce65e7b937558c5bea1338ec076"),
		hex_literal::hex!("55655c789fa491309cd531031f222ab93f36a6310737a416cb4dbddcaf5185d6"),
		hex_literal::hex!("55e1dd22ddb7971bbed932f7ba7cfbba635aa3041ad1c6d6576f519293ac6083"),
		hex_literal::hex!("57239d459f49574af2e9f1b7c08c5b6991971061829faf17698622d7002bad33"),
		hex_literal::hex!("57c9efca5448e7c67fad9fd8b320b92709e33d79472d1d44f5ed057aa36cffde"),
		hex_literal::hex!("588837ef1e9bd7083f8b834f2b65ca00808351c711c480969e89dbea7bb8211a"),
		hex_literal::hex!("590cf6f11c8942beed6a47be5c4e83a9fcdfdbe35edaf60702928347b53db972"),
		hex_literal::hex!("59f58e0f05930bcb376bf8bfd4e59ed6c9aa4c2caf54500e240e51ac774f1ed5"),
		hex_literal::hex!("5baf589b9ed3bd31e95eb84027c83c3bde36f096be20d7d3c3b5c67b64239159"),
		hex_literal::hex!("5c2d5c01bc6cf6f2824fa27bcd966d7f3d6b63a9a5a2561d481e7ffa263f4e0a"),
		hex_literal::hex!("5d183781e422dc1d259346e8e955b3698fb56fc72a29e18d7fa80963ba3504d0"),
		hex_literal::hex!("5d68c1bbc0fb8f5825935bd8866b2c853fa4d22f0706e246799f959e12be3438"),
		hex_literal::hex!("5e3fbf23fbf44acbef638121259b47d3d31f05ec9e44e892eb6790190f050965"),
		hex_literal::hex!("5e4ea5fd912e3dbfbf2d90e1f52308db83d1c6c94ab4f07a4ac1e5e8c01f1b48"),
		hex_literal::hex!("5ee01eb32ec6a76f94bd2295adb722911b5c1423087c58eed7606ff3455023f5"),
		hex_literal::hex!("5f1e8ed8c4f8fb9efcc3fae5198fa21737396a3843d9c35703a6466cdea1b6b8"),
		hex_literal::hex!("5f5d910691745d394a7db53d75a5ebd3f7f17beb88063a572898d3e2fe8d92e9"),
		hex_literal::hex!("5f99a6b10dc3a9d57c6bc143455f1d61091635c8144ef35d96e66f1d20819764"),
		hex_literal::hex!("5fd72d51e3e44eede557258945bf3a1789022c717612df0649ac5d5c95e79d67"),
		hex_literal::hex!("60bc9beef51a7878e7da68981b11082395c03dec16c66b6d36637444eabfebae"),
		hex_literal::hex!("60d6ce03fb3cae5054b41b5de36be04515861602d845f7cb6b4be3afc4f7160d"),
		hex_literal::hex!("6167e60d488b4003b29bf81dc29b7c013610660673962ee5594a0b8ebd50edeb"),
		hex_literal::hex!("6374f08065f8ca4aaa1ea4c4a58d930c8ae8dc39674ca68ae8b18c2e5e837896"),
		hex_literal::hex!("63ccab941e3c9c92ed3445c3b1b3c51b56fd7ea81fd2bdbbf473019c062f2011"),
		hex_literal::hex!("63dcbf40263991ceae0593877bff10418f216b5d60527ae712d659b034e3cefe"),
		hex_literal::hex!("6464489e7f7f53e41c6ad7a7397c71fb55de52150203a1be3ebd09f9b4583f9d"),
		hex_literal::hex!("651556b778df985de0ef38e1340184ffaf10fd66376a678cdeb06ca771794956"),
		hex_literal::hex!("6639d0f34ed5f1fc6e101c9ba7fa885a7aabd7da56be62ce32595475914a5854"),
		hex_literal::hex!("6649a47fa9c1bf21e24654210d956478f31735cd69aba898b298e5463e2b4e5f"),
		hex_literal::hex!("66a666b718f7477495254ca9b3572959b679d965816fa7684b31d2d66526c87c"),
		hex_literal::hex!("66d6498702298f75a1020e5f60a9afdd72a83be508e92e470a265cda5672b743"),
		hex_literal::hex!("678b15709ae323f375ee19c3402bf39ea57063bb6368ec2a1f4dfad345cde614"),
		hex_literal::hex!("67c6cdee16f567b24d125408f7911b664edd2074d0a32d50fb94ffaa7269eb9c"),
		hex_literal::hex!("67dd02c331cc787587428e05045fc89b06a26d0b4c01a3c403d9484451a0b4da"),
		hex_literal::hex!("67dd89ba99c78d81d683058ad41767706471291fd97cadbf850a78f37ff29d8a"),
		hex_literal::hex!("685759a003c21abc585fdad04baa89fb20519bad3aa9dafdac1b5a05894ce41c"),
		hex_literal::hex!("690cc23c150c454955d017b8bd545751e161626cee7720a9d0e6534b3180da11"),
		hex_literal::hex!("699816d342a548f93ce0bb92ec61d702cfe82700f79281f9413ab2dd185f5c02"),
		hex_literal::hex!("6a435f674dd1e9e8a0a11e8adf17674f59210a8991f45f2ed0985ba8d9a5a6a0"),
		hex_literal::hex!("6ab17283a4f05665d720e9568567497641cac69cba22526f84fdfe939084551a"),
		hex_literal::hex!("6ad46083fc5b7e20f7eab8803d57639c97f237ad17942dc63cb27e6692b6f5d8"),
		hex_literal::hex!("6b93bb284bc18f9c9d1f44e41921f07bc6446110401280512df7610900969c75"),
		hex_literal::hex!("6c05ef176e7135677f10a2ce868eb6064ae6f8eedcd4516e0fd01ef4d24ccbd6"),
		hex_literal::hex!("6c362705c78c492d28b573b25fbb6f124e37e76622f38cfd8bd46de9055e0208"),
		hex_literal::hex!("6db80b0bb8734a23107f8ea512aa38860552d263c46d6396e9354ae5974cebd9"),
		hex_literal::hex!("6e55ec6ce2500c5ea55f9483bdf6e1c6d695b3bc5fbda96794eadcc647afc997"),
		hex_literal::hex!("6f923615941ccb8a5f9811f17a513252ed605a0b01926a103442dcd2e77d23fe"),
		hex_literal::hex!("6fc45ca4867aa6ca7812dee99ac559d33ec1a782636d9529d733e68c45d1de34"),
		hex_literal::hex!("70949e9e0c818368b6a407f287da809ad51f242673cda22fec76eecaa6090287"),
		hex_literal::hex!("715634baa4670eac191b1fe0745278089d18dba349e4c885c63f7a320b1a52cd"),
		hex_literal::hex!("71f0d6745f15f576243a4dcc70081c300313e7c9f9a0b6867af41031660f2955"),
		hex_literal::hex!("7320e6dca20bda96391c3d75e3b9a52d24bf1d31e2dd193ca366b8bffe7316fa"),
		hex_literal::hex!("73c904f58d77833de21bd1d841f051ad4bad2db05c734fdb66ca186f0f8db539"),
		hex_literal::hex!("743b01d1d62a72e35336eb5a4d08f20b02102e9e73962e423d9701dbabec282e"),
		hex_literal::hex!("75cef0f3e479b886e309b54daed3b625c061e8cb1d982761129224235693fa2a"),
		hex_literal::hex!("762fb84524e4de5ad4bcedfc45b024df8246e6047ccf20343f67b05d9f8ef285"),
		hex_literal::hex!("76761a4ed39f143f23952b47e9695bec7d4f39b16734ccfecc468b7fe6a274cb"),
		hex_literal::hex!("7714deabc31f76f15c6603ac875b9c6016101c587ae60bb017fbd744d6f5b68a"),
		hex_literal::hex!("7730cb31837df2d59eff0db4647dd8b1d3920dfb804a79df7202582d0fbf3566"),
		hex_literal::hex!("77a15629fd5b466a739fe3e34d8c02925dd905444784887906c2a2cfa55ce1d8"),
		hex_literal::hex!("7828749188efbeab450aeeb560a7929df401329db52c8158bab1720212fd8255"),
		hex_literal::hex!("78a1c677a4e44d24736435443094b09eda0c59e9f36450446e2c776ca34b5acd"),
		hex_literal::hex!("78b568977af6b6899f19361afbb545b516de4712040044100dd561e4d1f4cf70"),
		hex_literal::hex!("78d076041870b7e32d24b4e30143c4a0c26b578b78c919b142d61410a2a07396"),
		hex_literal::hex!("7a644299b610f3eccd07e60cae84e90b86615a5884c233ee5c6b5eff7b858cb2"),
		hex_literal::hex!("7f3f68da1b2d349dfadea6c80c87e241936bb8fd154e0d40c026cc9ee2c59b82"),
		hex_literal::hex!("7f9ef69ceeef76530b18c1a79406b9024e22ab75998d3d16c43decb41696516d"),
		hex_literal::hex!("7fae6fff7561ec4adf808f61013977e8320328ecba29c669ddf7861db4f61c29"),
		hex_literal::hex!("7fc95b5f53a52db18f727a8c54f13c9842789ca129b129d0e0dab3f5d4eb223a"),
		hex_literal::hex!("820c7a51d3f62259dace2ba62921b8e5df34b7e3362560cb3072b3a99ff9e1a0"),
		hex_literal::hex!("8332e1e1ffee7418298ab6dfa2a6693308e4be36ebb4b62f1376d71e1e3eef20"),
		hex_literal::hex!("83a654ae3e4d4fec47c7928d01b84bcb78282e93677cfefbd6cc840e93ad45b1"),
		hex_literal::hex!("8476b45b7df0c1af0163fe09feb092da606e37e45d9eb319da090eb5c1e22bcf"),
		hex_literal::hex!("8484b855e6dfd5f1106a3267338f17b02178ab9d8f0088a475a19341e7091e58"),
		hex_literal::hex!("855dfe2e67fff98c1abba6801d8334d50b5919762575badbe4b1756f31724d3d"),
		hex_literal::hex!("857e13a3c26d89174b2d755dacf0f77b0e9fa0c40b5341f338bce61261191b35"),
		hex_literal::hex!("8583e09ce657344031c65ab0a0af4e9897104bb864a1d5e47b22ad4522267e0a"),
		hex_literal::hex!("86dbcbe3431504c2bcdb8410f03d4ec9a51830a759f232d2bb533a3e53c4b87e"),
		hex_literal::hex!("8914f49b19821e669718095dd822fdc1429dfec4d5fe762a3becb5907b605bca"),
		hex_literal::hex!("89415d747e24776a2eafcf47449ce3f7fcae1910850070ca78e0b5d66f698f03"),
		hex_literal::hex!("89affaabf1998b1514f83f03daaf4f962d05435c461ead805b6cf70a64a3616c"),
		hex_literal::hex!("89f42f622f6993bbb4bdc710d30eca8af7732b244d7d6454038cdbede55bdf73"),
		hex_literal::hex!("8a486edd1c2fed357679125ca0b1295dc0921c9d4f16097a655437aec4afdc07"),
		hex_literal::hex!("8adea753527afcbd7c5658200264180ed27431e626f7984346caa7c6031df716"),
		hex_literal::hex!("8b7b6ad9c5d90e8e2e88e29937b87427fe1321bcbbb39fa08ea0e1dc734cec93"),
		hex_literal::hex!("8beb9b46e4cbeedecfccfb19e3b420df147f4b9c40ed13a7c83fe6adb3b6d84a"),
		hex_literal::hex!("8cc54a2c1b45a5df3f19a2df962f11bce3d03a6e5581e828218e4aa5897166c6"),
		hex_literal::hex!("8dacb62d60ef83e58e615239783c65b57a9d76fb8f8b308bf0809303d304749d"),
		hex_literal::hex!("8ea01ecc3992138ade0be5f8a9981f4294a79cc2f7d651318a45bd34baa39525"),
		hex_literal::hex!("9023949b87d5bd06f92a979b4e01c4a2c7968ada5a8dfc11dcb88553f6fecd0e"),
		hex_literal::hex!("90e411852c1adea525c766f865eacdfd9a848ebfcb44e8292a99ede5dccd5002"),
		hex_literal::hex!("91d3388efdaa1e03957b0b3dce255b4af4a884bc96d190603be1156d78ab2583"),
		hex_literal::hex!("92492110a7e8fb2010be8d87b428d86b14a0b310277838657a298088b9ed3cfb"),
		hex_literal::hex!("928ac1db6adcdba4d4dbf79d2d5c9a0a1a0d8c0f0ca05e0efb6741ae49739e1d"),
		hex_literal::hex!("938f4c082ce7cd21b4533bafe4444cc2722f778c276a419b03807bfb61af1a81"),
		hex_literal::hex!("93a8895be14b7b90a5ada9d5a45099e7bc522d2abb6027ceb82ef57d93518deb"),
		hex_literal::hex!("93cff824c096deee32c5ac0b35b4cfde74880535023a7ef11ad09e8aad73d3a7"),
		hex_literal::hex!("93efa2363755f3e37b3fee3bbdceefdb8229505cfc12b903158e7d06d05180fd"),
		hex_literal::hex!("9504986619ea2dbe72113d87ae04c0d4b6b593957cf0d23e1def28e318a0fe5b"),
		hex_literal::hex!("950c85309490d2a8729f54eb38aa715e3dbabe05e20c9960958831348401303e"),
		hex_literal::hex!("9699e84a291300d265925ff8a4449d3bf62f747a29cac8550885e2cbade4a6fe"),
		hex_literal::hex!("9792ab9e612320e950dfb660b7ef1c201c01d1da1f98f1905d9327096d23657e"),
		hex_literal::hex!("97d471c8ea8197399f230ab2d8282ebe91c4ba3a4f2201eaed1fb1a978dabbcb"),
		hex_literal::hex!("97fb2e806502de0afbec1b62f51d2a041fc12c264be7e1964efffe15e8dd96b5"),
		hex_literal::hex!("986e25bcda1436341aad001b397e5f7af502682a57bd814e5535843e7979a6dc"),
		hex_literal::hex!("99721f782f2a1261f280e66dd412a4d16b4b7884cd457693fccd35d1fe58cccd"),
		hex_literal::hex!("999ed5d42097dba2fce125e1fb27e341f62f102039cd3c184997773f56616add"),
		hex_literal::hex!("9c3272bb5c5276286fa0aec983307043caf11395eb0a74084a6ae5ff719cd413"),
		hex_literal::hex!("9ca446d0035470ba130d80b63bc83868499050e76c67bc0d2d18f160f3c43e60"),
		hex_literal::hex!("9cc400a0ef7be5148d4b9e2c055a787081b1842a5ae7d5592402142fc50737f8"),
		hex_literal::hex!("9d742d5bc94916b87f53c74573c6b7e99b25bb78e041d3e3cd6c5db4133e6616"),
		hex_literal::hex!("9de2b710d2c3014d54d89a7d3d90087504ceb40e76fb7b08b6b2242d8a6361a5"),
		hex_literal::hex!("9e9cd56a9605417f6c060f5f67b11ea938ea19b71a52416884c0fdea305f2c93"),
		hex_literal::hex!("a04b00171c564bdaaa2f9a19a2056414c5ed423c58f2c67115c2598b68395d0e"),
		hex_literal::hex!("a077214dcec4b18b544abae9813d42b151f94c31452a78fe3cde94e28cdf6ed6"),
		hex_literal::hex!("a07f34dd7ba7fb2f69223b7427c827fc37ff71e0417b3fcbc774349c8a15640c"),
		hex_literal::hex!("a19bd5fa0b955693c9fa4cab9d1f2be60ef9a362187165ed0c5427ab7e56d338"),
		hex_literal::hex!("a20c4757ddaec3537e1bde43b0855e25f96a764497963325c20f47a9f8f5dc79"),
		hex_literal::hex!("a2a0053396796b77928ce85dec306c97d056561a0ce943c0afbf40055c984a36"),
		hex_literal::hex!("a407a968c8715eb46eb60d2baba75e091b006a24786ddbb9a7d00e042bb2da5e"),
		hex_literal::hex!("a4f61406127f5484a0dcee949c6a1c63dface2bdd9efdebf3744d72b6f5aa7be"),
		hex_literal::hex!("a51efcea70f5effb42df90532cdbb247072cb3923f92720fc948fda884616a7c"),
		hex_literal::hex!("a58f7414ae5b87410b635f53249291a65f69f75302befe4827282416b2fcbb46"),
		hex_literal::hex!("a59cafbbeedff17a3328f7b628e0aa086a7cc7ba66ffeb0e233e5249c003a635"),
		hex_literal::hex!("a5f8aea344ae721afd1b377ef7d191d41d1410a8c17f83367c885b5b56500b5a"),
		hex_literal::hex!("a6de8e27da1da87d5687a7ac590b4e495df9043bc765f46312d64481ad11a9e7"),
		hex_literal::hex!("a7545be5f77e16d05f0f36622b2eba3975126da14dc3f726491f052aee1f0a4d"),
		hex_literal::hex!("a7669b63750fe5caec82c2b6c121b27a87056da9512a7d13ff3c3e378360434e"),
		hex_literal::hex!("a88c7966dc260471fbe63cd9b89392aef7955a8fad50980f1c835329d793cbb2"),
		hex_literal::hex!("a8a8727017a4354027fb516d05d0c52c67023de3642cd4ca7a3fe0dc307c55a4"),
		hex_literal::hex!("a992c062aca27203810e84d320f2b66c2438ec94bafb4f797509a3f04f24e398"),
		hex_literal::hex!("aa972ec636356d54daf885677dcf7919d4e3ff4f5d9a7e636aef18553f7336ea"),
		hex_literal::hex!("ab6e0d6b1710c213c9922d372823a4697eebc6e091316dda2bbc4bbfe404bef0"),
		hex_literal::hex!("ac8ffec9e8bc2cfe62103c6795907c15210a7e14d9500f701131d8ae985ac4e3"),
		hex_literal::hex!("ae6266cb463832d7bcab87de17bbcd9c67ed8744369760f46bd661d1adf060ca"),
		hex_literal::hex!("afdec3f38502f40d15b908c18789548dbccb347a41495079308f83c45eaec075"),
		hex_literal::hex!("afe1e6df7feb9b29dfaa0749715c6a7c12798cb4c912a31bcda099f1c5706a09"),
		hex_literal::hex!("b1307e29629edd00ceba30f1525fb4d627989247a27ab57552865e3ce5fc5a05"),
		hex_literal::hex!("b2923dc85f47feecaf39357b6c935da01c0771ab3a647ea826bf182c1971a1f8"),
		hex_literal::hex!("b29d75b50479dedef203a8fa62fd34b093a694ede50be383b322a03aacc65e9d"),
		hex_literal::hex!("b30cd078dd432a6c9b38c7db2ce78623b65dc5b7a44b81f685363e95d3984ea7"),
		hex_literal::hex!("b3143eb2514578fd5ce61b7e7480033b1dee08365765785999218d1b67836f9f"),
		hex_literal::hex!("b3c3d01e8d4283fd1b4b2a2843a4750575f97fafd3913711e156695ea9042d7e"),
		hex_literal::hex!("b3cae29f99f1776d99e1de2b16da22dd4c03eb395edd215e53e15fe5b3c7056d"),
		hex_literal::hex!("b3d56de09af3ccb55055152efe3c50fdfce39588eafed7a352dde9131ce73193"),
		hex_literal::hex!("b4e33a77146ceee2ea1fa24cfbeaa6be2b4cf115c022296646e4f3dab8f905e1"),
		hex_literal::hex!("b53b7b77dacf2a37a34dff7511d2fac1410360f7ab46ebea03f635758958cf92"),
		hex_literal::hex!("b5ce7543622ae91c81bec7954b9c17c6fe36dbeedd4c17c5db97606533977f58"),
		hex_literal::hex!("b659bf869d6a4af9d49097bf844c831f53b29701b3767b47d8e8a996696f7234"),
		hex_literal::hex!("b7c4ae893ec7be0a492e656667258973a0bac5deb14696eb7593dc9abf643a06"),
		hex_literal::hex!("b9ff721842068e2e0e39a2217ed878fef9f785d312381d2862b7fcb1b9570a66"),
		hex_literal::hex!("ba709eb8a8fe1bd88cf8b960c019527cc954b09240f84c0219f3f1eed36f7de0"),
		hex_literal::hex!("ba91a755aec9d3bab06080b4287819ddd4967ee5596fe8d656d30edd52ce1f30"),
		hex_literal::hex!("bb6217c44e7338fab5fd66329c29ac5afa69ce50402f7679fc563046fad4456e"),
		hex_literal::hex!("bc525b649a5c62fd77a4af02e41822ee93ae6c7ea9f73120f6f17c405786cd90"),
		hex_literal::hex!("bc6f648f4bd06048d0bb56a1985e23da1673d9cf2bb1fae479c3ccf17164ad80"),
		hex_literal::hex!("bcdbfca33094049eafbcdf3e15bf433ea6f2d149a691b934147dab5776474036"),
		hex_literal::hex!("be220c41a3a8a0be765d4a60e7b8f05e82af484911a330d39fd48626c0fc5d5a"),
		hex_literal::hex!("be9d5772fc8115347bdb15642677d9e878cdf649369aa566dad381f30eb57bb6"),
		hex_literal::hex!("bfffcd766d14335505f79a9195feeb8f29c2e275ed82901576843114647a4194"),
		hex_literal::hex!("c14075664109cfed5cf4c4652a1d2b5b149b371f042ece7d9486c10994c17e71"),
		hex_literal::hex!("c293d3ca209e095ce2c6e495f861c4e49b6da5b3737d95a0e2d5d62bf9a28036"),
		hex_literal::hex!("c32c61c120f7ea7d103da22d18055f4b47b807371e4205ddf23cde65e2e045b4"),
		hex_literal::hex!("c32f6564d138dfb8c445596806447d570de85f770fe05c53248829b472672bdd"),
		hex_literal::hex!("c41afc2c28a512371186bd042aa76ea4538fcc82636f699064d1c44334be6fc2"),
		hex_literal::hex!("c4406394826bcec5cc7342cbf85a892d8f703af3f2a1b5ecc4a669b4c7872a9a"),
		hex_literal::hex!("c48a34abfb48775d99e53666b3911dad9e72e8c2ed71e51dae40a3aed10b3efe"),
		hex_literal::hex!("c4dc1e96a4a25a5e78cf5cfc6abad9daff37737d1f9c1561a91c3ddd8027a364"),
		hex_literal::hex!("c55e65b736355243952d10b825cd7bc6cb49352c0c74cabb3aec273a43910dff"),
		hex_literal::hex!("c5c604889ba6efd26c6f35979bbb35d78fef8fb375b4fb3b02792d1f34ddf470"),
		hex_literal::hex!("c64b62ba0aaf5a15439705cbc0964f5e9c8dce4a2ccd5305b837f70df4204e1e"),
		hex_literal::hex!("c704e7be813cfc0c37fec02797bb6a6e834b9fffd196d0ac335e50006fd03fbb"),
		hex_literal::hex!("c75544babfa11330a5c5b74625723a974dbedc9511cc356dc23e1830c914e121"),
		hex_literal::hex!("c8393f37c2a587e4fd253263493c98808e617624e2a709466bfbf036aab803b7"),
		hex_literal::hex!("c9069b42036d82ae6a77e1a6f9f9107b46b67fab5e167a46842070c678a3f1f1"),
		hex_literal::hex!("c92d6582f37517a89a25796af3f5605b92bce310e85a9c56248a2f708d921ece"),
		hex_literal::hex!("c97b995face08c2f43954af629eee28ccc14cebb88d7cf3e100f717378cb595b"),
		hex_literal::hex!("ca6cdfe6ca33833709f9d898dc7967e417e22e15632c25a9c9d229f19279494d"),
		hex_literal::hex!("ccb3904dd892399a9d90a857924e9001f1073851ba32c7e61aa03f23fcb4d007"),
		hex_literal::hex!("ccde9b48aa9f30104d71a77b48a83b4ce9f8433a5e0bec3ca6ee661c49ce4529"),
		hex_literal::hex!("ccf5de0e073248c3cdf7e88b71f570826d4fc18b28f050198edd24761e405e1d"),
		hex_literal::hex!("cd9f3743d633aa709bde0cc5edb8f2a1c31c8a8c8c6a91cf6dbc5fb36bfde564"),
		hex_literal::hex!("ce3c0d3d2f786b331aeb53b0da551a8bcd41a0097d2a5d6a49383087a128a59a"),
		hex_literal::hex!("cefac3da94d5e0a79be671f6426a5b66f22e9db4edcc8f32c20f6d37b6430f79"),
		hex_literal::hex!("cf13b31b83c839e5f0f3606091c74f9a3f25d069d39043e5b6f252ace0de95c7"),
		hex_literal::hex!("cff2a6412d06a3549be24c50772dd829b43bab52dd0520288960e44876fa691b"),
		hex_literal::hex!("d03b3a50899727eeeb6d7c59ef9cba78eebec2f1ca8ab53b42a18a78542f6a13"),
		hex_literal::hex!("d0b1abce29e0994e26e0515c90c5c23312b1262ed1ac56b124aa3b5b5e69005d"),
		hex_literal::hex!("d0cc6458627f17e1ace3e1f9a014942f0030406eb584eb1821ffd2e069de8f8c"),
		hex_literal::hex!("d0ff6c25130a5f76e1bdc640db0e1bfec4445164dd9ebfb9f2ef3d4ff73ac6e0"),
		hex_literal::hex!("d1ded0f82d74737427cb941440f98c6b25bf00d56b5bb52d637a55f86dbea620"),
		hex_literal::hex!("d204d287c5cfcf3e4f175102d063269d99cf65f2cfcc9585402d4e83366d0c2c"),
		hex_literal::hex!("d228e8f211441db3409f9bf15a0fcc7169ad5f103081bc8a8a102f84ddc14c3d"),
		hex_literal::hex!("d340dc488ceff2beea9989091fe674fd4ee129d855e98d5af0377914245e1746"),
		hex_literal::hex!("d40fb8f30d9f09dbc92150a777368532297ab5ca86fd9ce0a898acee7360270d"),
		hex_literal::hex!("d4cce9e1574429fca096f4784bdd8e7739db3f460e7d7de11b0a4bf5fd30b5e5"),
		hex_literal::hex!("d4d1e3004dfa228f5bb4a8d9eb29ba94e9f7d640b3b74e4352f1511003068a7e"),
		hex_literal::hex!("d5bb33d3d705d5135b1e6c9458198c23b311dd52ebb2e3e275ef195561aac0fe"),
		hex_literal::hex!("d5fc022e7d6914e9306abfe0cfd3f8245720fdc51c5bcbab6433d869940e5679"),
		hex_literal::hex!("d68d285d8e7d76783e02aeb9976d69c43f2f8a1d8cda85790cf229e6e1f73845"),
		hex_literal::hex!("d710c1893825b5ec9c83df7e330c13daec672a672ca455716f8304f35c60bd61"),
		hex_literal::hex!("d835edcc10c9c06b5972b2cefa21c99f4473cfbd8faa8f324f68eb6524d81e38"),
		hex_literal::hex!("d97b28d9df1c69b9e8cded23b5690eb7a57996d951085fa8d6bc244d1cd3295f"),
		hex_literal::hex!("da36cfac58d1b140ad03a6dcebc4fce4d6e17028442a0ad349330da4a88ed522"),
		hex_literal::hex!("da54e9a0a64157d550b1c0d81bb51e51e68be3b054ec38746fffaf080fefbaf3"),
		hex_literal::hex!("dc6754ab4777968ac0f7020203207e1d3a794205f6f1500f59efeef80601e3cd"),
		hex_literal::hex!("dcb4ff7cb54c4280b321ffcd59eb45141cee3014df29a1d06570cf461a1e0f5d"),
		hex_literal::hex!("dd746546f334aef8e73bd828f1aa681eafd5481c0e33ce6be7656b94aebeab6c"),
		hex_literal::hex!("dd97f7317d78c82f728e207ebf6c7bea36ff81a720fb03bbca8345aa392e52bd"),
		hex_literal::hex!("ded0a005b5799901076a4f1b807d09d1828f0df09ec636ac53ae819254fb55d7"),
		hex_literal::hex!("dedef0687770fc0b49e4d3771a09c0b4f23c7b217f54390ad0cb0709af08727a"),
		hex_literal::hex!("df2e1ed039c955ec255957094e9637dedc298cfbe6eb481c433b3f1697c18cb5"),
		hex_literal::hex!("df90ce9da43127a77a12193b3e5ecb1c23545fe1ec7035a72f17f551e67dda93"),
		hex_literal::hex!("e07e3efa2a79bbe5060c5919af00cb6e94c50c808595912d2868c5d464dbd52e"),
		hex_literal::hex!("e094597ec8951bc71d1d4e05a3e105a3c4e4b95b4db0e7724d765fc1a28db701"),
		hex_literal::hex!("e0996da43ae94c1898814fbc86fc8b521267c51ca5df3d1464c8d873fecf8c3e"),
		hex_literal::hex!("e0b9938ab532102d5978e1f97b5138b97abaf1dc16ee10bc6a209e3d32bfa7db"),
		hex_literal::hex!("e2df49fd967e105fb37c7e234734cbb14be1166aa82f6eab3beb439dac428830"),
		hex_literal::hex!("e2f61d19d12b3b0bf02e9a7d99164057a5285156df7115ec93c453f744a5f8fb"),
		hex_literal::hex!("e32336539a3c329dbc6932e0e9d059e00bfbfd123b4b4a102b36accb6bb02c26"),
		hex_literal::hex!("e368224fc369d5db0d0679562a69c13faffc1b5504c0796e3e594abfffedea40"),
		hex_literal::hex!("e3ab7de41bd8dc004c386a2c8e656345d53db7265396dcedddd55c8b7583e17e"),
		hex_literal::hex!("e3b12f83c034525576f900de0e1f9f9d19dd291526b9d0b9ed0b9ee6387b7f30"),
		hex_literal::hex!("e446fee8c42f8056423e29cb0158fa5fe7ea82172cbafac68c5b49521a874fbc"),
		hex_literal::hex!("e4bc86b20789c0b96637f4323baf0643f54d6e7ac9e82bd16cd7fe621370e283"),
		hex_literal::hex!("e68dba08692c69f5644a5646b218491b1da81a20c282fe99a5335585d21b2203"),
		hex_literal::hex!("e6b641403c5397bc817851852dd054ae6f8e278c2f635c978a294d9d51c1178d"),
		hex_literal::hex!("e73b13c8951fc1b1e7bc322511121f65b243721d938d036260d86a144cfc0fc8"),
		hex_literal::hex!("e75543b8834fa0d16753cd64fa6d6f00440e8ece5b154fbf54bfd76b70218c3b"),
		hex_literal::hex!("e80da1e91514835716e73da5872f37f668ddd3762a55d036db20bc428310fe58"),
		hex_literal::hex!("e8669c47c7f6aa6c6d3a029b6ed657a5e441a7f2144dfae58887f1488d76ddd8"),
		hex_literal::hex!("e89aee3f14865f44f52e5ecd7e890349b268c5aab3a477514544da0b4d50b1fd"),
		hex_literal::hex!("e9eb14e5393af6cd1f9aedeaf4672dc42ba8a48f0e138cc57c975439008db9a3"),
		hex_literal::hex!("ea54854494c9a54775f5da15d40244010f7d4f763c3fe7910bef0ed43049428b"),
		hex_literal::hex!("eb4d1193ab315fc3a99fe7a5ac97c287122f11f3d65a6345e0f18cd39d702fe6"),
		hex_literal::hex!("ebe7954277c9d40d1cb1ca4d67c7ac1d7d3c5d8fe89037e226ff486182e276d7"),
		hex_literal::hex!("ec07bf9ea5bbe95d1f5aafb9d1c36d7a033af929ca22b1cf19f8d63ca73eb93e"),
		hex_literal::hex!("ed85f4c6524f091e3e4b56c1814b8e97d38b09751b88ad09a27c294a21fe11bf"),
		hex_literal::hex!("ed94b2a28398cc0e1c521db4178fbe7fd85e59312438c5e02133125f33554a8c"),
		hex_literal::hex!("eda9b70a197cdfc2a8040e13e342b8c6b03afb7aa3bf449f28d456fdc76c99ad"),
		hex_literal::hex!("ee169bab02330aebb2cfcea2f3f8a32f10ae9c8a0549ed946c3f123b03d129f1"),
		hex_literal::hex!("ee724fc5c3c42799052f101d4147fbceaadd04810c9c98f8340ea2315602ce9f"),
		hex_literal::hex!("ef9e0f97449e1c8150b8352dae7a6a3dd97f76e8bace82e8f27e63f9076ac4f3"),
		hex_literal::hex!("f06080ff6da7b38269cf34c03e192a99ac62eca7950eaa668fc36e39e4c50347"),
		hex_literal::hex!("f0a41727c81bb61cbcb98f732043368e2d4730b3d13dd9e0c630a69048c6e09a"),
		hex_literal::hex!("f1da055e856a7453c8f66836ceb643dd82f1f5dd65f68dca27c28a8a38b4947a"),
		hex_literal::hex!("f28b508e3eeecfa6de335f5882b9dc24f11ab64c57c8c61210e684e6ec73f441"),
		hex_literal::hex!("f2dc2186e67a9fb29c34b285160d7e6228797c84a0dea672b7b3a8c8a7904eb5"),
		hex_literal::hex!("f36aedb607c0b605058f46109ee019b7fcce1ea149bfd358f116b17a1131d1b2"),
		hex_literal::hex!("f3928b7506bdaf0981ffd7a89a32321b9cb54185d491cf68eb6015e8dd23f29b"),
		hex_literal::hex!("f63b41fa436fa2106063c0b88e41e50d84d0708712ca08d5edb909c50346814b"),
		hex_literal::hex!("f6815417d3e7d43e91d5fbfadb31f5fe3adae7ec7c921f706625cca58583f783"),
		hex_literal::hex!("f6c60f528c717cd3df42468cfdf67c78bad444aa6c7a917cbce11b9a4fd99ab0"),
		hex_literal::hex!("f6d2ee41f6e8f03e8966c4bf17fb94b7420543312621773b37b542f75d157f77"),
		hex_literal::hex!("f6fcce1e3ca79fbbcc962d9945ae92e7fb55491e4d5dc163e0cef6f317dc7f46"),
		hex_literal::hex!("f79bcb447033b4495db1ca35703fb788c3ad751b3511f195c4ce579b22fa5fe3"),
		hex_literal::hex!("f7bfc293531ccbeac909bb09a28b369695ec8f2583a23109d368241ba6ccea4f"),
		hex_literal::hex!("f8f2489d18088d8f34d71f463518c1e5630dd6cdb3bbea9637b2c38493d04d04"),
		hex_literal::hex!("f8ffe6b43a653909f5f95bf6a948798436b530ccc217695f06af79d36407e3f4"),
		hex_literal::hex!("f96659208042ba9ab73ea21ec3d1506c7b80d88e2d0264994f77f14de6fe350f"),
		hex_literal::hex!("fa3a04c4dcad9ba83573f5f7c0d51e1634eb26a1716761580e48b193dc3ef6de"),
		hex_literal::hex!("fb32c080229c59ba210f3fd484c575be5b5767cff6be433b048c26c5a40f6715"),
		hex_literal::hex!("fb68fdee4fd1c8874536c818bd24e8f8acd5714353dd8739cb46da08594b57d9"),
		hex_literal::hex!("fbb45219a07f46a495fda8e457717da131623e627baf097276a1d4c5143d25bc"),
		hex_literal::hex!("fc09a202719e0df6e708d6a8d17c20e0cae203b1abb2db05b5b386303df0d1da"),
		hex_literal::hex!("fc0f8ccf7a20673b15de4aa4acc403033e29fe013d16800c701631bd35060eb1"),
		hex_literal::hex!("fc16ff58e647e34a1a157f46058f4b44366ddd83e75d9e79591b206e64c80f65"),
		hex_literal::hex!("fcd447d957a33219415cea291bbf6dd3ac78624768e7ac188111b1eb1fb9a951"),
		hex_literal::hex!("fcd4ecd7d9fe8be99b982eff8ce8bd3ef5148f7cd11bc15624aca83c0e0e2875"),
		hex_literal::hex!("ff2378bde0ce479b0067d7494c3a1811c973713ae23d4239cd670d3392a20627"),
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
