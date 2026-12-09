// Copyright (C) Parity Technologies (UK) Ltd.
// This file is part of Cumulus.

// Cumulus is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// Cumulus is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with Cumulus.  If not, see <http://www.gnu.org/licenses/>.

#![cfg(test)]

use bp_asset_hub_polkadot::ASSET_HUB_POLKADOT_PARACHAIN_ID;
use bp_bridge_hub_polkadot::{snowbridge::EthereumLocation, BRIDGE_HUB_POLKADOT_PARACHAIN_ID};
use bp_polkadot_core::Signature;
use bridge_hub_polkadot_runtime::{
	bridge_to_ethereum_config::{EthereumGatewayAddress, EthereumNetwork},
	bridge_to_kusama_config::OnBridgeHubPolkadotRefundBridgeHubKusamaMessages,
	xcm_config::{UniversalLocation, XcmConfig},
	AllPalletsWithoutSystem, BridgeRejectObsoleteHeadersAndMessages, Executive,
	MessageQueueServiceWeight, Runtime, RuntimeCall, RuntimeEvent, RuntimeOrigin, SessionKeys,
	TxExtension, UncheckedExtrinsic,
};
use bridge_hub_test_utils::{GovernanceOrigin, XcmReceivedFrom};
use codec::{Decode, Encode};
use cumulus_primitives_core::{ParaId, XcmError::FailedToTransactAsset};
use frame_support::{parameter_types, traits::Contains};
use hex_literal::hex;
use parachains_common::{AccountId, AuraId, Balance};
pub use parachains_runtimes_test_utils::test_cases::change_storage_constant_by_governance_works;
use parachains_runtimes_test_utils::{CollatorSessionKeys, ExtBuilder, RuntimeHelper};
use snowbridge_core::{TokenId, TokenIdOf};
use snowbridge_pallet_ethereum_client::WeightInfo;
use sp_core::H160;
use sp_keyring::Sr25519Keyring::Alice;
use sp_runtime::{
	generic::{Era, SignedPayload},
	AccountId32,
};
use xcm::latest::prelude::*;
use xcm_builder::{HandleFee, XcmFeeManagerFromComponents};
use xcm_executor::{
	traits::{ConvertLocation, FeeManager, FeeReason},
	AssetsInHolding,
};

parameter_types! {
	pub const DefaultBridgeHubEthereumBaseFee: Balance = 3_833_568_200_000;
	// Local OpenGov
	pub Governance: GovernanceOrigin<RuntimeOrigin> = GovernanceOrigin::Origin(RuntimeOrigin::root());
}
fn collator_session_keys() -> CollatorSessionKeys<Runtime> {
	CollatorSessionKeys::new(
		AccountId::from(Alice),
		AccountId::from(Alice),
		SessionKeys { aura: AuraId::from(Alice.public()) },
	)
}

/// Gives the accumulation account the ED it holds on chain. It receives the XCM execution fees,
/// and the pallet treats a deposit it cannot take as a defensive failure.
fn fund_accumulation_account() {
	use bridge_hub_polkadot_runtime::{AccumulateForward, Balances, ExistentialDeposit};
	use frame_support::traits::fungible::{Inspect, Mutate};

	let accumulation_account = AccumulateForward::accumulation_account();
	if Balances::balance(&accumulation_account) == 0 {
		Balances::mint_into(&accumulation_account, ExistentialDeposit::get()).unwrap();
	}
}

/// Sends a token transfer to Ethereum from Asset Hub and checks it is queued, as the
/// `snowbridge_runtime_test_common` tests do, then runs `then`.
///
/// Those tests build their own externalities with no way to fund the accumulation account, so
/// this composes the same public steps with the account funded.
fn transfer_token_to_ethereum_is_queued(then: impl FnOnce()) {
	const RUNTIME_PARA_ID: u32 = 1013;
	const ASSET_HUB_PARA_ID: u32 = 1000;

	ExtBuilder::<Runtime>::default()
		.with_collators(collator_session_keys().collators())
		.with_session_keys(collator_session_keys().session_keys())
		.with_para_id(RUNTIME_PARA_ID.into())
		.with_tracing()
		.build()
		.execute_with(|| {
			fund_accumulation_account();
			<snowbridge_pallet_system::Pallet<Runtime>>::initialize(
				RUNTIME_PARA_ID.into(),
				ASSET_HUB_PARA_ID.into(),
			)
			.unwrap();
			snowbridge_runtime_test_common::initial_fund::<Runtime>(
				ASSET_HUB_PARA_ID,
				5_000_000_000_000,
			);

			let outcome =
				snowbridge_runtime_test_common::send_transfer_token_message::<Runtime, XcmConfig>(
					1,
					ASSET_HUB_PARA_ID,
					H160::random(),
					H160::random(),
					DefaultBridgeHubEthereumBaseFee::get(),
				);
			assert!(outcome.ensure_complete().is_ok(), "{outcome:?}");
			assert!(frame_system::Pallet::<Runtime>::events().into_iter().any(|record| matches!(
				record.event,
				RuntimeEvent::EthereumOutboundQueue(
					snowbridge_pallet_outbound_queue::Event::MessageQueued { .. }
				)
			)));

			then();
		});
}

#[test]
pub fn signed_asset_hub_user_cannot_forge_asset_hub_agent_origin() {
	let asset_hub_parachain_id = ASSET_HUB_POLKADOT_PARACHAIN_ID;
	let fee_amount = DefaultBridgeHubEthereumBaseFee::get();

	ExtBuilder::<Runtime>::default()
		.with_collators(collator_session_keys().collators())
		.with_session_keys(collator_session_keys().session_keys())
		.with_para_id(BRIDGE_HUB_POLKADOT_PARACHAIN_ID.into())
		.with_tracing()
		.build()
		.execute_with(|| {
			<snowbridge_pallet_system::Pallet<Runtime>>::initialize(
				BRIDGE_HUB_POLKADOT_PARACHAIN_ID.into(),
				asset_hub_parachain_id.into(),
			)
			.unwrap();
			fund_accumulation_account();

			snowbridge_runtime_test_common::initial_fund::<Runtime>(
				asset_hub_parachain_id,
				5_000_000_000_000,
			);

			let fee_asset = Asset { id: AssetId(Here.into()), fun: Fungible(fee_amount) };
			let transfer_asset = Asset {
				id: AssetId(Location::new(
					0,
					[AccountKey20 { network: None, key: H160::random().into() }],
				)),
				fun: Fungible(1_000_000_000),
			};
			let forged_asset_hub_origin = Location::new(1, Parachain(asset_hub_parachain_id));
			let forged_xcm = Xcm(vec![
				WithdrawAsset(Assets::from(vec![fee_asset.clone()])),
				PayFees { asset: fee_asset },
				WithdrawAsset(Assets::from(vec![transfer_asset])),
				AliasOrigin(forged_asset_hub_origin),
				DepositAsset {
					assets: Wild(All),
					beneficiary: Location::new(
						0,
						[AccountKey20 { network: None, key: H160::random().into() }],
					),
				},
				SetTopic([9; 32]),
			]);

			let export_xcm = Xcm(vec![
				WithdrawAsset(Assets::from(vec![Asset {
					id: AssetId(Location::new(1, Here)),
					fun: Fungible(fee_amount),
				}])),
				BuyExecution {
					fees: Asset { id: AssetId(Location::new(1, Here)), fun: Fungible(fee_amount) },
					weight_limit: Unlimited,
				},
				ExportMessage {
					network: Ethereum { chain_id: 1 },
					destination: Here,
					xcm: forged_xcm,
				},
			]);

			let asset_hub_location = Location::new(1, Parachain(asset_hub_parachain_id));
			let mut hash = export_xcm.using_encoded(sp_io::hashing::blake2_256);
			let outcome = xcm_executor::XcmExecutor::<XcmConfig>::prepare_and_execute(
				asset_hub_location,
				export_xcm,
				&mut hash,
				RuntimeHelper::<Runtime, AllPalletsWithoutSystem>::xcm_max_weight(
					XcmReceivedFrom::Sibling,
				),
				Weight::zero(),
			);

			assert!(matches!(
				outcome,
				Outcome::Incomplete {
					error: InstructionError { error: XcmError::Unroutable, .. },
					..
				}
			));
			assert!(snowbridge_pallet_outbound_queue_v2::Messages::<Runtime>::get().is_empty());
		});
}

#[test]
pub fn transfer_token_to_ethereum_works() {
	transfer_token_to_ethereum_is_queued(|| {
		use frame_support::traits::{OnFinalize, OnInitialize};
		use snowbridge_core::ChannelId;
		use sp_runtime::traits::Header;
		type MessageQueue = pallet_message_queue::Pallet<Runtime>;
		type OutboundQueue = snowbridge_pallet_outbound_queue::Pallet<Runtime>;
		type System = frame_system::Pallet<Runtime>;

		// finish the current block
		let block_number = System::block_number();
		MessageQueue::on_finalize(block_number);
		OutboundQueue::on_finalize(block_number);
		System::on_finalize(block_number);

		// start and finish the next one
		let next_block_number = block_number + 1;
		System::set_block_number(next_block_number);
		System::on_initialize(next_block_number);
		OutboundQueue::on_initialize(next_block_number);
		MessageQueue::on_initialize(next_block_number);
		MessageQueue::on_finalize(next_block_number);
		OutboundQueue::on_finalize(next_block_number);
		let included_head = System::finalize();

		// the message is committed and its commitment is in the digest
		let channel_id: ChannelId = ParaId::from(1000).into();
		assert_eq!(snowbridge_pallet_outbound_queue::Nonce::<Runtime>::try_get(channel_id), Ok(1));
		let digest_items = included_head.digest().logs();
		assert!(digest_items.len() == 1 && digest_items[0].as_other().is_some());
	});
}

#[test]
pub fn unpaid_transfer_token_to_ethereum_should_work() {
	snowbridge_runtime_test_common::send_unpaid_transfer_token_message::<Runtime, XcmConfig>(
		1,
		collator_session_keys(),
		1013,
		1000,
		H160::random(),
		H160::random(),
	)
}

#[test]
pub fn transfer_token_to_ethereum_insufficient_fund() {
	snowbridge_runtime_test_common::send_transfer_token_message_failure::<Runtime, XcmConfig>(
		1,
		collator_session_keys(),
		1013,
		1000,
		1_000_000_000,
		H160::random(),
		H160::random(),
		DefaultBridgeHubEthereumBaseFee::get(),
		FailedToTransactAsset("Funds are unavailable"),
	)
}

#[test]
fn change_ethereum_gateway_by_governance_works() {
	change_storage_constant_by_governance_works::<Runtime, EthereumGatewayAddress, H160>(
		collator_session_keys(),
		bp_bridge_hub_polkadot::BRIDGE_HUB_POLKADOT_PARACHAIN_ID,
		Governance::get(),
		|| (EthereumGatewayAddress::key().to_vec(), EthereumGatewayAddress::get()),
		|_| [1; 20].into(),
	)
}

/// Fee is not waived when origin is none.
#[test]
fn test_xcm_fee_manager_from_components_bh_origin_none() {
	assert!(!TestXcmFeeManager::is_waived(None, FeeReason::ChargeFees));
}

/// Fee is not waived when origin is not in waived location.
#[test]
fn test_xcm_fee_manager_from_components_bh_origin_not_in_waived_locations() {
	assert!(!TestXcmFeeManager::is_waived(
		Some(&Location::new(1, [Parachain(1)])),
		FeeReason::DepositReserveAsset
	));
}

/// Fee is waived when origin is in waived location.
#[test]
fn test_xcm_fee_manager_from_components_bh_origin_in_waived_locations() {
	assert!(TestXcmFeeManager::is_waived(
		Some(&Location::new(1, [Parachain(2)])),
		FeeReason::DepositReserveAsset
	));
}

/// Fee is waived when origin is in waived location with Export message, but not to Ethereum.
#[test]
fn test_xcm_fee_manager_from_components_bh_origin_in_waived_locations_with_export_to_polkadot_reason(
) {
	assert!(TestXcmFeeManager::is_waived(
		Some(&Location::new(1, [Parachain(2)])),
		FeeReason::Export { network: Polkadot, destination: Here }
	));
}

/// Fee is not waived when origin is in waived location but exported to Ethereum.
#[test]
fn test_xcm_fee_manager_from_components_bh_in_waived_locations_with_export_to_ethereum_reason() {
	assert!(!TestXcmFeeManager::is_waived(
		Some(&Location::new(1, [Parachain(1)])),
		FeeReason::Export { network: EthereumNetwork::get(), destination: Here }
	));
}

struct MockWaivedLocations;
impl Contains<Location> for MockWaivedLocations {
	fn contains(loc: &Location) -> bool {
		loc == &Location::new(1, [Parachain(2)])
	}
}

struct MockFeeHandler;
impl HandleFee for MockFeeHandler {
	fn handle_fee(
		fee: AssetsInHolding,
		_context: Option<&XcmContext>,
		_reason: FeeReason,
	) -> AssetsInHolding {
		fee
	}
}

type TestXcmFeeManager = XcmFeeManagerFromComponents<MockWaivedLocations, MockFeeHandler>;

#[test]
fn max_message_queue_service_weight_is_more_than_beacon_extrinsic_weights() {
	let max_message_queue_weight = MessageQueueServiceWeight::get();
	let force_checkpoint =
		<Runtime as snowbridge_pallet_ethereum_client::Config>::WeightInfo::force_checkpoint();
	let submit_checkpoint =
		<Runtime as snowbridge_pallet_ethereum_client::Config>::WeightInfo::submit();
	max_message_queue_weight.all_gt(force_checkpoint);
	max_message_queue_weight.all_gt(submit_checkpoint);
}

#[test]
fn ethereum_client_consensus_extrinsics_work() {
	snowbridge_runtime_test_common::ethereum_extrinsic(
		collator_session_keys(),
		1013,
		construct_and_apply_extrinsic,
	);
}

#[test]
fn ethereum_to_polkadot_message_extrinsics_work() {
	snowbridge_runtime_test_common::ethereum_to_polkadot_message_extrinsics_work(
		collator_session_keys(),
		1013,
		construct_and_apply_extrinsic,
	);
}

#[test]
fn ethereum_outbound_queue_processes_messages_before_message_queue_works() {
	transfer_token_to_ethereum_is_queued(|| {
		use sp_runtime::traits::Header;

		let next_block_number = frame_system::Pallet::<Runtime>::block_number() + 1;
		let included_head =
			RuntimeHelper::<Runtime, AllPalletsWithoutSystem>::run_to_block_with_finalize(
				next_block_number,
			);

		// the outbound queue committed the message before the message queue ran out of weight
		assert!(included_head
			.digest()
			.logs()
			.iter()
			.any(|item| matches!(item, sp_runtime::DigestItem::Other(_))));
	});
}

fn construct_extrinsic(
	sender: sp_keyring::Sr25519Keyring,
	call: RuntimeCall,
) -> UncheckedExtrinsic {
	let account_id = AccountId32::from(sender.public());
	let extra: TxExtension = (
		frame_system::AuthorizeCall::<Runtime>::new(),
		frame_system::CheckNonZeroSender::<Runtime>::new(),
		frame_system::CheckSpecVersion::<Runtime>::new(),
		frame_system::CheckTxVersion::<Runtime>::new(),
		frame_system::CheckGenesis::<Runtime>::new(),
		frame_system::CheckEra::<Runtime>::from(Era::immortal()),
		frame_system::CheckNonce::<Runtime>::from(
			frame_system::Pallet::<Runtime>::account(&account_id).nonce,
		),
		frame_system::CheckWeight::<Runtime>::new(),
		pallet_transaction_payment::ChargeTransactionPayment::<Runtime>::from(0),
		BridgeRejectObsoleteHeadersAndMessages,
		(OnBridgeHubPolkadotRefundBridgeHubKusamaMessages::default()),
		frame_metadata_hash_extension::CheckMetadataHash::<Runtime>::new(false),
	)
		.into();
	let payload = SignedPayload::new(call.clone(), extra.clone()).unwrap();
	let signature = payload.using_encoded(|e| sender.sign(e));
	UncheckedExtrinsic::new_signed(call, account_id.into(), Signature::Sr25519(signature), extra)
}

fn construct_and_apply_extrinsic(
	origin: sp_keyring::Sr25519Keyring,
	call: RuntimeCall,
) -> sp_runtime::DispatchOutcome {
	use bridge_hub_polkadot_runtime::{AccumulateForward, Balances, ExistentialDeposit};
	use frame_support::traits::fungible::{Inspect, Mutate};

	// Fees go to the accumulation account, which is funded with the ED on-chain.
	let accumulation_account = AccumulateForward::accumulation_account();
	if Balances::balance(&accumulation_account) == 0 {
		Balances::mint_into(&accumulation_account, ExistentialDeposit::get()).unwrap();
	}
	let xt = construct_extrinsic(origin, call);
	let r = Executive::apply_extrinsic(xt);
	r.unwrap()
}

// Check compatibility for `token_id` stored on ethereum. If this test starts to fail, the [TokenIdOf](https://github.com/paritytech/polkadot-sdk/blob/20510c488198e8ee72b241fd2d0f6d1784982734/bridges/snowbridge/primitives/core/src/location.rs#L38-L43)
// converter should be updated to ensure the generated token ID remains consistent and unchanged.
#[test]
fn check_compatibility_for_token_id_stored_on_ethereum() {
	pub struct RegisterTokenTestCase {
		/// Input: Location of Polkadot-native token relative to BH
		pub native: Location,
		/// Output: Reanchored, canonicalized location
		pub reanchored: Location,
		/// Output: Stable hash of reanchored location
		pub foreign: TokenId,
	}
	let test_cases = [
		// DOT
		RegisterTokenTestCase {
			native: Location::parent(),
			reanchored: Location::new(1, GlobalConsensus(Polkadot)),
			foreign: hex!("4e241583d94b5d48a27a22064cd49b2ed6f5231d2d950e432f9b7c2e0ade52b2")
				.into(),
		},
		// KSM
		RegisterTokenTestCase {
			native: Location::new(2, [GlobalConsensus(Kusama)]),
			reanchored: Location::new(1, [GlobalConsensus(Kusama)]),
			foreign: hex!("03b6054d0c576dd8391e34e1609cf398f68050c23009d19ce93c000922bcd852")
				.into(),
		},
		// PINK
		RegisterTokenTestCase {
			native: Location::new(1, [Parachain(1000), PalletInstance(50), GeneralIndex(23)]),
			reanchored: Location::new(
				1,
				[GlobalConsensus(Polkadot), Parachain(1000), PalletInstance(50), GeneralIndex(23)],
			),
			foreign: hex!("bc8785969587ef3d22739d3385cb519a9e0133dd5da8d320c376772468c19be6")
				.into(),
		},
		// TEER
		RegisterTokenTestCase {
			native: Location::new(1, [Parachain(2039)]),
			reanchored: Location::new(1, [GlobalConsensus(Polkadot), Parachain(2039)]),
			foreign: hex!("3b7f577715347bdcde4739a1bf1a7f1dec71e8ff4dbe23a6a49348ebf920c658")
				.into(),
		},
		// Hydration
		RegisterTokenTestCase {
			native: Location::new(1, [Parachain(2034), GeneralIndex(0)]),
			reanchored: Location::new(
				1,
				[GlobalConsensus(Polkadot), Parachain(2034), GeneralIndex(0)],
			),
			foreign: hex!("d5678e3bb6486c4fef73dc109cf23d5648654edd4b41fb32e1ce9f9a984a3d59")
				.into(),
		},
		// Voucher DOT
		RegisterTokenTestCase {
			native: Location::new(
				1,
				[
					Parachain(2030),
					GeneralKey {
						length: 2,
						data: hex!(
							"0900000000000000000000000000000000000000000000000000000000000000"
						),
					},
				],
			),
			reanchored: Location::new(
				1,
				[
					GlobalConsensus(Polkadot),
					Parachain(2030),
					GeneralKey {
						length: 2,
						data: hex!(
							"0900000000000000000000000000000000000000000000000000000000000000"
						),
					},
				],
			),
			foreign: hex!("e63b941f18079384e8de0a0bd11b3e0043b7bd675a3c4d2167dea38234047e2a")
				.into(),
		},
	];
	for tc in test_cases.iter() {
		ExtBuilder::<Runtime>::default()
			.with_collators(collator_session_keys().collators())
			.with_session_keys(collator_session_keys().session_keys())
			.with_para_id(ParaId::from(BRIDGE_HUB_POLKADOT_PARACHAIN_ID))
			.with_tracing()
			.build()
			.execute_with(|| {
				let ethereum_location = EthereumLocation::get();
				// reanchor to Ethereum context
				let location = tc
					.native
					.clone()
					.reanchored(&ethereum_location, &UniversalLocation::get())
					.unwrap();
				assert_eq!(location, tc.reanchored);

				let token_id = TokenIdOf::convert_location(&location).unwrap();
				assert_eq!(token_id, tc.foreign);
			})
	}
}
