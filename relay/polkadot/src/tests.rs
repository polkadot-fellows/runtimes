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

//! Tests for the Polkadot Runtime Configuration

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
		use polkadot_runtime_constants::HRMP_RELAY_PALLET_INDEX;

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
