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
// along with Polkadot. If not, see <http://www.gnu.org/licenses/>.

//! Tests for the Kusama Runtime Configuration

use crate::*;
use frame_support::{
	dispatch::GetDispatchInfo, traits::WhitelistedStorageKeys, weights::WeightToFee as WeightToFeeT,
};
use polkadot_runtime_common::MinimumMultiplier;
use separator::Separatable;
use sp_core::hexdisplay::HexDisplay;
use sp_keyring::Sr25519Keyring::Charlie;
use std::collections::HashSet;

#[test]
fn remove_keys_weight_is_sensible() {
	use polkadot_runtime_common::crowdloan::WeightInfo;
	let max_weight = <Runtime as crowdloan::Config>::WeightInfo::refund(RemoveKeysLimit::get());
	// Max remove keys limit should be no more than half the total block weight.
	assert!((max_weight * 2).all_lt(BlockWeights::get().max_block));
}

#[test]
fn sample_size_is_sensible() {
	use polkadot_runtime_common::auctions::WeightInfo;
	// Need to clean up all samples at the end of an auction.
	let samples: BlockNumber = EndingPeriod::get() / SampleLength::get();
	let max_weight: Weight = RocksDbWeight::get().reads_writes(samples.into(), samples.into());
	// Max sample cleanup should be no more than half the total block weight.
	assert!((max_weight * 2).all_lt(BlockWeights::get().max_block));
	assert!((<Runtime as auctions::Config>::WeightInfo::on_initialize() * 2)
		.all_lt(BlockWeights::get().max_block));
}

#[test]
fn payout_weight_portion() {
	use pallet_staking::WeightInfo;
	let payout_weight =
		<Runtime as pallet_staking::Config>::WeightInfo::payout_stakers_alive_staked(
			MaxNominators::get(),
		)
		.ref_time() as f64;
	let block_weight = BlockWeights::get().max_block.ref_time() as f64;

	println!(
		"a full payout takes {:.2} of the block weight [{} / {}]",
		payout_weight / block_weight,
		payout_weight,
		block_weight
	);
	assert!(payout_weight * 2f64 < block_weight);
}

#[test]
#[ignore]
fn block_cost() {
	let max_block_weight = BlockWeights::get().max_block;
	let raw_fee = WeightToFee::weight_to_fee(&max_block_weight);

	println!(
		"Full Block weight == {} // WeightToFee(full_block) == {} plank",
		max_block_weight,
		raw_fee.separated_string(),
	);
}

#[test]
#[ignore]
fn transfer_cost_min_multiplier() {
	let min_multiplier = MinimumMultiplier::get();
	let call = pallet_balances::Call::<Runtime>::transfer_keep_alive {
		dest: Charlie.to_account_id().into(),
		value: Default::default(),
	};
	let info = call.get_dispatch_info();
	// convert to outer call.
	let call = RuntimeCall::Balances(call);
	let len = call.using_encoded(|e| e.len()) as u32;

	let mut ext = sp_io::TestExternalities::new_empty();
	let mut test_with_multiplier = |m| {
		ext.execute_with(|| {
			pallet_transaction_payment::NextFeeMultiplier::<Runtime>::put(m);
			let fee = TransactionPayment::compute_fee(len, &info, 0);
			println!(
				"extension_weight = {:?} // call_weight = {:?} // multiplier = {:?} // full transfer fee = {:?}",
				info.extension_weight.ref_time().separated_string(),
				info.call_weight.ref_time().separated_string(),
				pallet_transaction_payment::NextFeeMultiplier::<Runtime>::get(),
				fee.separated_string(),
			);
		});
	};

	test_with_multiplier(min_multiplier);
	test_with_multiplier(Multiplier::saturating_from_rational(1, 1u128));
	test_with_multiplier(Multiplier::saturating_from_rational(1, 1_000u128));
	test_with_multiplier(Multiplier::saturating_from_rational(1, 1_000_000u128));
	test_with_multiplier(Multiplier::saturating_from_rational(1, 1_000_000_000u128));
}

#[test]
fn call_size() {
	RuntimeCall::assert_size_under(256);
}

#[test]
fn check_whitelist() {
	let whitelist: HashSet<String> = AllPalletsWithSystem::whitelisted_storage_keys()
		.iter()
		.map(|e| HexDisplay::from(&e.key).to_string())
		.collect();

	// Block number
	assert!(whitelist.contains("26aa394eea5630e07c48ae0c9558cef702a5c1b19ab7a04f536c519aca4983ac"));
	// Total issuance
	assert!(whitelist.contains("c2261276cc9d1f8598ea4b6a74b15c2f57c875e4cff74148e4628f264b974c80"));
	// Execution phase
	assert!(whitelist.contains("26aa394eea5630e07c48ae0c9558cef7ff553b5a9862a516939d82b3d3d8661a"));
	// Event count
	assert!(whitelist.contains("26aa394eea5630e07c48ae0c9558cef70a98fdbe9ce6c55837576c60c7af3850"));
	// System events
	assert!(whitelist.contains("26aa394eea5630e07c48ae0c9558cef780d41e5e16056765bc8461851072c9d7"));
	// Configuration ActiveConfig
	assert!(whitelist.contains("06de3d8a54d27e44a9d5ce189618f22db4b49d95320d9021994c850f25b8e385"));
	// XcmPallet VersionDiscoveryQueue
	assert!(whitelist.contains("1405f2411d0af5a7ff397e7c9dc68d194a222ba0333561192e474c59ed8e30e1"));
	// XcmPallet SafeXcmVersion
	assert!(whitelist.contains("1405f2411d0af5a7ff397e7c9dc68d196323ae84c43568be0d1394d5d0d522c4"));
}

#[test]
fn check_treasury_pallet_id() {
	assert_eq!(
		<Treasury as frame_support::traits::PalletInfoAccess>::index() as u8,
		kusama_runtime_constants::TREASURY_PALLET_ID
	);
}

/// Dust accumulates for the forward to Asset Hub instead of being burned here, where the burn
/// would not show in the network total.
#[test]
fn dust_accumulates_instead_of_being_burned() {
	use frame_support::{
		assert_ok,
		traits::{
			fungible::{Inspect, Mutate},
			tokens::Preservation,
		},
	};
	use sp_runtime::BuildStorage;

	const ALICE: [u8; 32] = [1u8; 32];
	const BOB: [u8; 32] = [2u8; 32];

	let accumulation_account = AccumulateForward::accumulation_account();
	let ed = ExistentialDeposit::get();

	let mut t = frame_system::GenesisConfig::<Runtime>::default().build_storage().unwrap();
	pallet_balances::GenesisConfig::<Runtime> {
		// Funded out of band; without the ED, dust is rejected and burned.
		balances: vec![
			(AccountId::from(ALICE), ed),
			(AccountId::from(BOB), ed),
			(accumulation_account.clone(), ed),
		],
		..Default::default()
	}
	.assimilate_storage(&mut t)
	.unwrap();

	sp_io::TestExternalities::from(t).execute_with(|| {
		let issuance_before = Balances::total_issuance();
		let accumulated_before = <Balances as Inspect<_>>::balance(&accumulation_account);

		// Reap Alice, leaving dust behind.
		let dust = ed / 2;
		assert_ok!(<Balances as Mutate<_>>::transfer(
			&AccountId::from(ALICE),
			&AccountId::from(BOB),
			ed - dust,
			Preservation::Expendable,
		));

		assert_eq!(<Balances as Inspect<_>>::balance(&AccountId::from(ALICE)), 0);
		assert_eq!(
			<Balances as Inspect<_>>::balance(&accumulation_account),
			accumulated_before + dust
		);
		assert_eq!(Balances::total_issuance(), issuance_before);
	});
}

/// HRMP with its channel deposits held on the Coretime chain, once the AHM v2 migration is done.
#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
mod hrmp_deposits {
	use crate::*;
	use frame_support::{assert_noop, assert_ok, traits::PalletInfoAccess};
	use hrmp_primitives::{
		ChannelId, MessageToPara, MessageToParaV1, MessageToRelay, MessageToRelayV1,
	};
	use pallet_hrmp_relay::SendToPara;
	use pallet_rc2_migrator::{MigrationStageOf, RcMigrationStage};
	use polkadot_primitives::HrmpChannelId;
	use runtime_parachains::{
		hrmp::deposits::{
			ChannelDepositProvider, DepositAction, DepositChange, DepositChangeRequest,
			DepositChangeResponse,
		},
		Origin as ParachainOrigin,
	};
	use sp_runtime::{
		traits::{AccountIdConversion, Dispatchable},
		DispatchError,
	};
	use system_parachain::BROKER_ID;

	type Stage = MigrationStageOf<Runtime>;
	type DepositProvider = <Runtime as runtime_parachains::hrmp::Config>::DepositProvider;

	const SENDER: u32 = 2000;
	const RECIPIENT: u32 = 2001;
	const DEPOSIT: u128 = 1_000_000_000_000;

	/// A chain at `stage` whose router takes messages for the Coretime chain: the para is
	/// registered, and the router knows which XCM version it speaks and how large a downward
	/// message may be.
	fn at<R>(stage: Stage, f: impl FnOnce() -> R) -> R {
		use runtime_parachains::paras;
		use sp_runtime::BuildStorage;

		// On demand, so that no core is assigned at genesis.
		let coretime = paras::ParaGenesisArgs {
			genesis_head: vec![1].into(),
			validation_code: vec![1].into(),
			para_kind: paras::ParaKind::Parathread,
		};
		let storage = paras::GenesisConfig::<Runtime> {
			paras: vec![(BROKER_ID.into(), coretime)],
			..Default::default()
		}
		.build_storage()
		.expect("the para builds");

		sp_io::TestExternalities::new(storage).execute_with(|| {
			runtime_parachains::configuration::ActiveConfig::<Runtime>::mutate(|c| {
				c.max_downward_message_size = 51_200;
			});
			assert_ok!(crate::XcmPallet::force_default_xcm_version(
				RuntimeOrigin::root(),
				Some(XCM_VERSION)
			));
			RcMigrationStage::<Runtime>::put(stage);
			f()
		})
	}

	/// A request to take the sender's deposit of a channel.
	fn request() -> DepositChangeRequest {
		DepositChangeRequest {
			channel_id: HrmpChannelId { sender: SENDER.into(), recipient: RECIPIENT.into() },
			sender: Some(DepositChange { current: 0, target: DEPOSIT }),
			recipient: None,
			action: DepositAction::InitOpenChannel {
				max_capacity: 1,
				max_message_size: 1,
				max_total_size: 1,
			},
		}
	}

	fn reserved(para: u32) -> u128 {
		let sovereign: crate::AccountId = ParaId::from(para).into_account_truncating();
		pallet_balances::Pallet::<Runtime>::reserved_balance(sovereign)
	}

	/// The messages in the Coretime chain's downward queue, oldest first.
	fn downward_messages() -> Vec<Vec<u8>> {
		runtime_parachains::dmp::Pallet::<Runtime>::dmq_contents_do_not_call_in_consensus(
			ParaId::from(BROKER_ID),
		)
		.into_iter()
		.map(|message| message.msg)
		.collect()
	}

	#[test]
	fn the_pallet_index_is_the_one_the_coretime_chain_encodes() {
		use kusama_runtime_constants::HRMP_RELAY_PALLET_INDEX;

		// The Coretime chain encodes its calls to this pallet with the constant.
		assert_eq!(<HrmpRelay as PalletInfoAccess>::index(), HRMP_RELAY_PALLET_INDEX as usize);
		// `receive` is at the index the pallet announces.
		let call = RuntimeCall::HrmpRelay(pallet_hrmp_relay::Call::receive {
			message: MessageToRelay::V1(MessageToRelayV1::DepositsSet { id: 0, result: Ok(()) }),
		});
		assert_eq!(
			call.encode()[..2],
			[HRMP_RELAY_PALLET_INDEX, pallet_hrmp_relay::RECEIVE_CALL_INDEX]
		);
	}

	#[test]
	fn deposits_are_reserved_here_until_the_migration_is_done() {
		at(Stage::CoolOff { end_at: 0 }, || {
			// GIVEN the sender's sovereign account has funds here.
			let sovereign: crate::AccountId = ParaId::from(SENDER).into_account_truncating();
			assert_ok!(pallet_balances::Pallet::<Runtime>::force_set_balance(
				RuntimeOrigin::root(),
				sovereign.into(),
				10 * DEPOSIT,
			));

			// WHEN `hrmp` asks for a deposit. THEN it is reserved here, within the call, and
			// nothing is sent.
			assert_eq!(
				DepositProvider::try_set_deposit(request()),
				Ok(DepositChangeResponse::Applied)
			);
			assert_eq!(reserved(SENDER), DEPOSIT);
			assert_eq!(downward_messages().len(), 0);
		});
	}

	#[test]
	fn deposits_are_asked_of_the_coretime_chain_once_the_migration_is_done() {
		at(Stage::MigrationDone, || {
			// WHEN `hrmp` asks for a deposit. THEN the request waits for the Coretime chain's
			// answer and the message is in its downward queue. Nothing is reserved here.
			assert_eq!(
				DepositProvider::try_set_deposit(request()),
				Ok(DepositChangeResponse::Pending)
			);
			assert_eq!(reserved(SENDER), 0);
			assert_eq!(downward_messages().len(), 1);
			assert_eq!(pallet_hrmp_relay::PendingRequests::<Runtime>::iter().count(), 1);
		});
	}

	#[test]
	fn the_message_to_the_coretime_chain_is_a_root_transact_of_receive() {
		at(Stage::MigrationDone, || {
			let message = MessageToPara::V1(MessageToParaV1::Release {
				channel: ChannelId { sender: SENDER, recipient: RECIPIENT },
				sender: true,
				recipient: false,
			});
			assert_ok!(HrmpToCoretime::send(message.clone()));

			// THEN the Coretime chain's queue holds the message, a `Transact` as Root of the
			// pallet's `receive`.
			let queue = downward_messages();
			let xcm = xcm::VersionedXcm::<()>::decode(&mut &queue[0][..]).unwrap();
			let xcm: Xcm<()> = xcm.try_into().unwrap();
			let Some(Transact { origin_kind, call, .. }) =
				xcm.0.iter().find(|i| matches!(i, Transact { .. }))
			else {
				panic!("no `Transact` in {xcm:?}")
			};
			assert_eq!(*origin_kind, OriginKind::Superuser);
			assert_eq!(
				call.encoded(),
				(
					system_parachain::coretime::HRMP_PARA_PALLET_INDEX,
					pallet_hrmp_para::RECEIVE_CALL_INDEX,
					message
				)
					.encode()
			);
		});
	}

	#[test]
	fn only_the_coretime_chain_answers() {
		let answer = || {
			RuntimeCall::HrmpRelay(pallet_hrmp_relay::Call::receive {
				message: MessageToRelay::V1(MessageToRelayV1::DepositsSet {
					id: 0,
					result: Ok(()),
				}),
			})
		};
		let from = |para: u32| RuntimeOrigin::from(ParachainOrigin::Parachain(para.into()));

		// GIVEN the migration at any stage. THEN the Coretime chain's answer is taken, here one
		// to no pending request, which is ignored. Another para's is refused.
		for stage in [
			Stage::Pending,
			Stage::WarmUp { end_at: 0 },
			Stage::CoolOff { end_at: 0 },
			Stage::MigrationDone,
		] {
			at(stage, || {
				assert_ok!(answer().dispatch(from(BROKER_ID)));
				assert_noop!(
					answer().dispatch(from(SENDER)).map_err(|e| e.error),
					DispatchError::BadOrigin
				);
			});
		}
	}
}

/// `pallet_xcm`'s trap account migration funds the trap account and keeps old traps claimable.
#[test]
// Covers the deprecated legacy asset traps on purpose.
#[allow(deprecated)]
fn pallet_xcm_trap_account_migration_works() {
	use frame_support::{
		assert_ok,
		traits::{fungible::Inspect, Currency, OnRuntimeUpgrade, StorageVersion},
	};
	use sp_runtime::traits::{BlakeTwo256, Hash};
	use xcm::prelude::*;
	use xcm_executor::traits::{ClaimAssets, TransactAsset};

	let storage = frame_system::GenesisConfig::<Runtime>::default().build_storage().unwrap();
	sp_io::TestExternalities::from(storage).execute_with(|| {
		let balance = |who: &AccountId| <Balances as Inspect<AccountId>>::balance(who);
		let issuance = || <Balances as Inspect<AccountId>>::total_issuance();
		let trap_account = XcmPallet::trap_account().expect("the trap location converts");
		let ed = ExistentialDeposit::get();
		let amount = 10 * ed;
		let origin = Location::new(0, [Parachain(2000)]);
		let assets: Assets = (Here, amount).into();

		// GIVEN a chain from before the trap account: no trap account, storage version 1, and a
		// trap made under XCM v4, counted in total issuance but held by nobody
		assert_eq!(balance(&trap_account), 0);
		StorageVersion::new(1).put::<XcmPallet>();
		let versioned_assets = VersionedAssets::from(assets.clone()).into_version(4).unwrap();
		let VersionedLocation::V4(origin_v4) =
			VersionedLocation::from(origin.clone()).into_version(4).unwrap()
		else {
			panic!("converted to v4")
		};
		let hash = BlakeTwo256::hash_of(&(origin_v4, versioned_assets));
		pallet_xcm::LegacyAssetTraps::<Runtime>::insert(hash, 1);
		core::mem::forget(<Balances as Currency<AccountId>>::issue(amount));
		let issuance_before = issuance();
		assert!(XcmPallet::try_state_trap_account().is_err());

		// WHEN the migration runs
		pallet_xcm::migration::v2::MigrateToV2::<Runtime>::on_runtime_upgrade();

		// THEN the trap account holds the ED, the only new issuance
		assert_eq!(StorageVersion::get::<XcmPallet>(), 2);
		assert_ok!(XcmPallet::try_state_trap_account());
		assert_eq!(balance(&trap_account), ed);
		assert_eq!(issuance(), issuance_before + ed);
		// AND the old trap stays, as a legacy trap
		assert!(pallet_xcm::HeldAssetTraps::<Runtime>::iter().next().is_none());
		assert_eq!(pallet_xcm::LegacyAssetTraps::<Runtime>::get(hash), 1);

		// WHEN the old trap is claimed with its v4 ticket
		let context = XcmContext { origin: Some(origin.clone()), message_id: [0; 32], topic: None };
		let ticket: Location = GeneralIndex(4).into();
		let claimed = <XcmPallet as ClaimAssets>::claim_assets(&origin, &ticket, &assets, &context)
			.expect("legacy traps are claimable");

		// THEN it is minted back, with total issuance unchanged
		assert!(claimed.ensure_contains(&assets).is_ok());
		assert_eq!(pallet_xcm::LegacyAssetTraps::<Runtime>::get(hash), 0);
		assert_eq!(issuance(), issuance_before + ed);
		// AND it can be deposited, like a `DepositAsset` after `ClaimAsset`
		let beneficiary_account = AccountId::from([7u8; 32]);
		let beneficiary: Location =
			AccountId32 { network: None, id: beneficiary_account.clone().into() }.into();
		<xcm_config::XcmConfig as xcm_executor::Config>::AssetTransactor::deposit_asset(
			claimed,
			&beneficiary,
			Some(&context),
		)
		.map_err(|(_, error)| error)
		.expect("claimed assets can be deposited");
		assert_eq!(balance(&beneficiary_account), amount);
		assert_eq!(balance(&trap_account), ed);
		assert_eq!(issuance(), issuance_before + ed);
		assert_ok!(XcmPallet::try_state_trap_account());
	});
}
