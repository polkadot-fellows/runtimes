// Copyright (C) Parity Technologies and the various Polkadot contributors, see Contributions.md
// for a list of specific contributors.
// SPDX-License-Identifier: Apache-2.0

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use crate::{coretime::BrokerPalletId, xcm_config::LocationToAccountId, *};
use cumulus_pallet_parachain_system::ValidationData;
use cumulus_primitives_core::PersistedValidationData;
use frame_support::{
	assert_err, assert_ok,
	traits::{
		fungible::{Inspect, Mutate},
		OnInitialize,
	},
};
use pallet_broker::{ConfigRecordOf, SaleInfo};
use parachains_runtimes_test_utils::{ExtBuilder, GovernanceOrigin};
use sp_core::crypto::Ss58Codec;
use sp_runtime::{traits::AccountIdConversion, Either};
use xcm_runtime_apis::conversions::LocationToAccountHelper;

const ALICE: [u8; 32] = [1u8; 32];

// We track the relay chain block number via the RelayChainDataProvider, but `set_block_number` is
// not currently available in tests (only runtime-benchmarks).
// See https://github.com/paritytech/polkadot-sdk/pull/8537
fn set_relay_block_number(b: BlockNumber) {
	let mut validation_data = ValidationData::<Runtime>::get().unwrap_or_else(||
			// PersistedValidationData does not impl default in non-std
			PersistedValidationData {
				parent_head: vec![].into(),
				relay_parent_number: Default::default(),
				max_pov_size: Default::default(),
				relay_parent_storage_root: Default::default(),
			});
	validation_data.relay_parent_number = b;
	ValidationData::<Runtime>::put(validation_data)
}

fn advance_to(b: BlockNumber) {
	while System::block_number() < b {
		let block_number = System::block_number() + 1;
		System::set_block_number(block_number);
		set_relay_block_number(block_number);
		Broker::on_initialize(block_number);
	}
}

#[test]
fn bulk_revenue_is_accumulated() {
	ExtBuilder::<Runtime>::default()
		.with_collators(vec![AccountId::from(ALICE)])
		.with_session_keys(vec![(
			AccountId::from(ALICE),
			AccountId::from(ALICE),
			SessionKeys { aura: AuraId::from(sp_core::sr25519::Public::from_raw(ALICE)) },
		)])
		.build()
		.execute_with(|| {
			// Configure broker and start sales
			let config = ConfigRecordOf::<Runtime> {
				advance_notice: 1,
				interlude_length: 1,
				leadin_length: 2,
				region_length: 1,
				ideal_bulk_proportion: Perbill::from_percent(100),
				limit_cores_offered: None,
				renewal_bump: Perbill::from_percent(3),
				contribution_timeout: 1,
			};
			assert_ok!(Broker::configure(RuntimeOrigin::root(), config.clone()));
			assert_ok!(Broker::start_sales(RuntimeOrigin::root(), UNITS, 1));

			let sale_start = SaleInfo::<Runtime>::get().unwrap().sale_start;
			advance_to(sale_start + config.interlude_length);

			// Check and set initial balances. The accumulation account must hold its ED before the
			// upgrade, or inflows below ED are burnt.
			let broker_account = BrokerPalletId::get().into_account_truncating();
			let accumulation_account = AccumulateForward::accumulation_account();
			assert_ok!(Balances::mint_into(&accumulation_account, ExistentialDeposit::get()));
			assert_ok!(Balances::mint_into(&AccountId::from(ALICE), 200 * UNITS));
			let alice_balance_before = Balances::balance(&AccountId::from(ALICE));
			let broker_balance_before = Balances::balance(&broker_account);
			let issuance_before = Balances::total_issuance();

			// Purchase coretime.
			assert_ok!(Broker::purchase(
				RuntimeOrigin::signed(AccountId::from(ALICE)),
				100 * UNITS
			));

			// Alice decreases.
			let price = alice_balance_before - Balances::balance(&AccountId::from(ALICE));
			assert!(price > 0);
			// The accumulation account gets the funds.
			assert_eq!(Balances::balance(&accumulation_account), ExistentialDeposit::get() + price);
			// Broker pallet account does not increase.
			assert_eq!(Balances::balance(&broker_account), broker_balance_before);
			// Nothing is burnt.
			assert_eq!(Balances::total_issuance(), issuance_before);
		});
}

#[test]
fn location_conversion_works() {
	let alice_32 =
		AccountId32 { network: None, id: polkadot_core_primitives::AccountId::from(ALICE).into() };
	let bob_20 = AccountKey20 { network: None, key: [123u8; 20] };

	// the purpose of hardcoded values is to catch an unintended location conversion logic change.
	struct TestCase {
		description: &'static str,
		location: Location,
		expected_account_id_str: &'static str,
	}

	let test_cases = vec![
		// DescribeTerminus
		TestCase {
			description: "DescribeTerminus Parent",
			location: Location::new(1, Here),
			expected_account_id_str: "5Dt6dpkWPwLaH4BBCKJwjiWrFVAGyYk3tLUabvyn4v7KtESG",
		},
		TestCase {
			description: "DescribeTerminus Sibling",
			location: Location::new(1, [Parachain(1111)]),
			expected_account_id_str: "5Eg2fnssmmJnF3z1iZ1NouAuzciDaaDQH7qURAy3w15jULDk",
		},
		// DescribePalletTerminal
		TestCase {
			description: "DescribePalletTerminal Parent",
			location: Location::new(1, [PalletInstance(50)]),
			expected_account_id_str: "5CnwemvaAXkWFVwibiCvf2EjqwiqBi29S5cLLydZLEaEw6jZ",
		},
		TestCase {
			description: "DescribePalletTerminal Sibling",
			location: Location::new(1, [Parachain(1111), PalletInstance(50)]),
			expected_account_id_str: "5GFBgPjpEQPdaxEnFirUoa51u5erVx84twYxJVuBRAT2UP2g",
		},
		// DescribeAccountId32Terminal
		TestCase {
			description: "DescribeAccountId32Terminal Parent",
			location: Location::new(1, [alice_32]),
			expected_account_id_str: "5DN5SGsuUG7PAqFL47J9meViwdnk9AdeSWKFkcHC45hEzVz4",
		},
		TestCase {
			description: "DescribeAccountId32Terminal Sibling",
			location: Location::new(1, [Parachain(1111), alice_32]),
			expected_account_id_str: "5DGRXLYwWGce7wvm14vX1Ms4Vf118FSWQbJkyQigY2pfm6bg",
		},
		// DescribeAccountKey20Terminal
		TestCase {
			description: "DescribeAccountKey20Terminal Parent",
			location: Location::new(1, [bob_20]),
			expected_account_id_str: "5CJeW9bdeos6EmaEofTUiNrvyVobMBfWbdQvhTe6UciGjH2n",
		},
		TestCase {
			description: "DescribeAccountKey20Terminal Sibling",
			location: Location::new(1, [Parachain(1111), bob_20]),
			expected_account_id_str: "5CE6V5AKH8H4rg2aq5KMbvaVUDMumHKVPPQEEDMHPy3GmJQp",
		},
		// DescribeTreasuryVoiceTerminal
		TestCase {
			description: "DescribeTreasuryVoiceTerminal Parent",
			location: Location::new(1, [Plurality { id: BodyId::Treasury, part: BodyPart::Voice }]),
			expected_account_id_str: "5CUjnE2vgcUCuhxPwFoQ5r7p1DkhujgvMNDHaF2bLqRp4D5F",
		},
		TestCase {
			description: "DescribeTreasuryVoiceTerminal Sibling",
			location: Location::new(
				1,
				[Parachain(1111), Plurality { id: BodyId::Treasury, part: BodyPart::Voice }],
			),
			expected_account_id_str: "5G6TDwaVgbWmhqRUKjBhRRnH4ry9L9cjRymUEmiRsLbSE4gB",
		},
		// DescribeBodyTerminal
		TestCase {
			description: "DescribeBodyTerminal Parent",
			location: Location::new(1, [Plurality { id: BodyId::Unit, part: BodyPart::Voice }]),
			expected_account_id_str: "5EBRMTBkDisEXsaN283SRbzx9Xf2PXwUxxFCJohSGo4jYe6B",
		},
		TestCase {
			description: "DescribeBodyTerminal Sibling",
			location: Location::new(
				1,
				[Parachain(1111), Plurality { id: BodyId::Unit, part: BodyPart::Voice }],
			),
			expected_account_id_str: "5DBoExvojy8tYnHgLL97phNH975CyT45PWTZEeGoBZfAyRMH",
		},
	];

	for tc in test_cases {
		let expected = polkadot_core_primitives::AccountId::from_string(tc.expected_account_id_str)
			.expect("Invalid AccountId string");

		let got = LocationToAccountHelper::<polkadot_core_primitives::AccountId, LocationToAccountId>::convert_location(
			tc.location.into(),
		)
			.unwrap();

		assert_eq!(got, expected, "{}", tc.description);
	}
}

#[test]
fn xcm_payment_api_works() {
	parachains_runtimes_test_utils::test_cases::xcm_payment_api_with_native_token_works::<
		Runtime,
		RuntimeCall,
		RuntimeOrigin,
		Block,
		WeightToFee<Runtime>,
	>();
}

#[test]
fn governance_authorize_upgrade_works() {
	use polkadot_runtime_constants::system_parachain::COLLECTIVES_ID;

	// no - random non-system para
	assert_err!(
		parachains_runtimes_test_utils::test_cases::can_governance_authorize_upgrade::<
			Runtime,
			RuntimeOrigin,
		>(GovernanceOrigin::Location(Location::new(1, Parachain(12334)))),
		Either::Right(InstructionError { index: 0, error: XcmError::Barrier })
	);
	// no - random system para
	assert_err!(
		parachains_runtimes_test_utils::test_cases::can_governance_authorize_upgrade::<
			Runtime,
			RuntimeOrigin,
		>(GovernanceOrigin::Location(Location::new(1, Parachain(1765)))),
		Either::Right(InstructionError { index: 0, error: XcmError::Barrier })
	);

	// no - Collectives
	assert_err!(
		parachains_runtimes_test_utils::test_cases::can_governance_authorize_upgrade::<
			Runtime,
			RuntimeOrigin,
		>(GovernanceOrigin::Location(Location::new(1, Parachain(COLLECTIVES_ID)))),
		Either::Right(InstructionError { index: 0, error: XcmError::Barrier })
	);
	// no - Collectives Voice of Fellows plurality
	assert_err!(
		parachains_runtimes_test_utils::test_cases::can_governance_authorize_upgrade::<
			Runtime,
			RuntimeOrigin,
		>(GovernanceOrigin::LocationAndDescendOrigin(
			Location::new(1, Parachain(COLLECTIVES_ID)),
			Plurality { id: BodyId::Technical, part: BodyPart::Voice }.into()
		)),
		Either::Right(InstructionError { index: 2, error: XcmError::BadOrigin })
	);

	// ok - relaychain
	assert_ok!(parachains_runtimes_test_utils::test_cases::can_governance_authorize_upgrade::<
		Runtime,
		RuntimeOrigin,
	>(GovernanceOrigin::Location(RelayChainLocation::get())));

	// ok - AssetHub
	assert_ok!(parachains_runtimes_test_utils::test_cases::can_governance_authorize_upgrade::<
		Runtime,
		RuntimeOrigin,
	>(GovernanceOrigin::Location(AssetHubLocation::get())));
}

#[test]
fn session_key_deposit_works() {
	system_parachains_test_utils::session_key_deposit_works::<Runtime>(|owner| {
		let generated = SessionKeys::generate(&owner.encode(), None);
		(generated.keys, generated.proof.encode())
	});
}

#[test]
fn dust_accumulates_instead_of_being_burned() {
	ExtBuilder::<Runtime>::default().build().execute_with(
		system_parachains_test_utils::dust_accumulates_instead_of_being_burned::<Runtime>,
	);
}

#[test]
fn legacy_treasuries_drain_to_the_accumulation_account() {
	use crate::migrations::{LegacyRelayTreasuryAccount, LegacyTreasuryAccount, Unreleased};
	ExtBuilder::<Runtime>::default().build().execute_with(|| {
		system_parachains_test_utils::legacy_treasuries_drain_to_the_accumulation_account::<
			Runtime,
			Unreleased,
		>(vec![LegacyTreasuryAccount::get(), LegacyRelayTreasuryAccount::get()])
	});
}

#[test]
fn fees_accumulate_and_tips_go_to_collators() {
	ExtBuilder::<Runtime>::default().build().execute_with(|| {
		system_parachains_test_utils::fees_accumulate_and_tips_go_to_collators::<
			Runtime,
			crate::DealWithFeesAccumulate,
		>(crate::xcm_config::StakingPot::get())
	});
}

#[test]
fn xcm_execution_fees_go_to_the_accumulation_account() {
	ExtBuilder::<Runtime>::default().build().execute_with(|| {
		system_parachains_test_utils::xcm_execution_fees_go_to_the_accumulation_account::<
			Runtime,
			crate::xcm_config::XcmConfig,
		>(crate::xcm_config::DotRelayLocation::get())
	});
}

#[test]
fn forward_period_counts_relay_blocks() {
	ExtBuilder::<Runtime>::default().build().execute_with(|| {
		system_parachains_test_utils::forward_period_counts_relay_blocks::<Runtime>(
			polkadot_runtime_constants::time::HOURS,
		)
	});
}

/// The Relay Chain's HRMP channel deposits, held on this chain once the AHM v2 migration is done.
#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
mod hrmp_deposits {
	use crate::{xcm_config::LocationToAccountId, *};
	use cumulus_primitives_core::UpwardMessageSender;
	use frame_support::{
		assert_ok,
		traits::{
			fungible::{InspectHold, Mutate},
			PalletInfoAccess,
		},
	};
	use hrmp_primitives::{
		ChannelId, DepositError, DepositSide, MessageToPara, MessageToParaV1, MessageToRelay,
		MessageToRelayV1, ParaId,
	};
	use pallet_hrmp_para::SendToRelay;
	use parachains_runtimes_test_utils::ExtBuilder;
	use polkadot_runtime_constants::{
		currency::UNITS, system_parachain::coretime::HRMP_PARA_PALLET_INDEX,
		HRMP_RELAY_PALLET_INDEX,
	};
	use sp_runtime::traits::{Convert, Dispatchable};
	use xcm_executor::traits::ConvertLocation;

	const SENDER: ParaId = 2000;
	const RECIPIENT: ParaId = 2001;
	const CHANNEL: ChannelId = ChannelId { sender: SENDER, recipient: RECIPIENT };

	/// What `para` holds for its channels.
	fn held(para: ParaId) -> u128 {
		let reason = RuntimeHoldReason::HrmpPara(pallet_hrmp_para::HoldReason::ChannelDeposit);
		Balances::balance_on_hold(&reason, &SiblingAccountOf::convert(para))
	}

	/// Run `f` on a chain whose router takes messages for the Relay Chain: it knows which XCM
	/// version the Relay Chain speaks, and how large an upward message may be.
	fn with_upward_queue<R>(f: impl FnOnce() -> R) -> R {
		ExtBuilder::<Runtime>::default()
			.with_safe_xcm_version(XCM_VERSION)
			.build()
			.execute_with(|| {
				<ParachainSystem as UpwardMessageSender>::ensure_successful_delivery();
				f()
			})
	}

	/// The Relay Chain's request to set the sender's deposit to `amount`, as it dispatches it.
	fn set_sender_deposit(id: u64, amount: u128) {
		let call = RuntimeCall::HrmpPara(pallet_hrmp_para::Call::receive {
			message: MessageToPara::V1(MessageToParaV1::SetDeposits {
				id,
				channel: CHANNEL,
				sender: Some(amount),
				recipient: None,
			}),
		});
		assert_ok!(call.dispatch(RuntimeOrigin::root()));
	}

	/// The answers this chain queued for the Relay Chain, oldest first.
	fn answers() -> Vec<MessageToRelay> {
		cumulus_pallet_parachain_system::PendingUpwardMessages::<Runtime>::get()
			.into_iter()
			.map(|bytes| {
				let xcm = xcm::VersionedXcm::<()>::decode(&mut &bytes[..]).unwrap();
				let xcm: Xcm<()> = xcm.try_into().unwrap();
				let Some(Transact { origin_kind, call, .. }) =
					xcm.0.iter().find(|i| matches!(i, Transact { .. }))
				else {
					panic!("no `Transact` in {xcm:?}")
				};
				assert_eq!(*origin_kind, OriginKind::Native);
				// The call is the pallet index, the index of `receive` and the message.
				let call = call.encoded();
				assert_eq!(
					call[..2],
					[HRMP_RELAY_PALLET_INDEX, pallet_hrmp_relay::RECEIVE_CALL_INDEX]
				);
				MessageToRelay::decode(&mut &call[2..]).unwrap()
			})
			.collect()
	}

	#[test]
	fn the_pallet_index_is_the_one_the_relay_chain_encodes() {
		// The Relay Chain encodes its calls to this pallet with the constant.
		assert_eq!(<HrmpPara as PalletInfoAccess>::index(), HRMP_PARA_PALLET_INDEX as usize);
		// `receive` is at the index the pallet announces.
		let call = RuntimeCall::HrmpPara(pallet_hrmp_para::Call::receive {
			message: MessageToPara::V1(MessageToParaV1::Release {
				channel: CHANNEL,
				sender: true,
				recipient: true,
			}),
		});
		assert_eq!(
			call.encode()[..2],
			[HRMP_PARA_PALLET_INDEX, pallet_hrmp_para::RECEIVE_CALL_INDEX]
		);
	}

	/// The account the deposits are held on is the one XCM gives the para, and the one the
	/// migration lands its balance on.
	#[test]
	fn a_para_pays_from_its_sibling_account() {
		for para in [1000, SENDER, 3456] {
			assert_eq!(
				Some(SiblingAccountOf::convert(para)),
				LocationToAccountId::convert_location(&Location::new(1, [Parachain(para)])),
			);
		}
	}

	#[test]
	fn the_answer_is_a_native_transact_of_receive() {
		with_upward_queue(|| {
			let message = MessageToRelay::V1(MessageToRelayV1::DepositsSet {
				id: 7,
				result: Err(DepositError::InsufficientFunds),
			});
			assert_ok!(HrmpToRelay::send(message.clone()));
			assert_eq!(answers(), vec![message]);
		});
	}

	#[test]
	fn a_deposit_is_held_on_the_sibling_account_and_answered() {
		with_upward_queue(|| {
			// GIVEN the sender's sibling account has funds.
			assert_ok!(Balances::mint_into(&SiblingAccountOf::convert(SENDER), 10 * UNITS));

			// WHEN the Relay Chain asks for the sender's deposit. THEN it is held and the answer
			// says so.
			set_sender_deposit(1, 3 * UNITS);
			assert_eq!(held(SENDER), 3 * UNITS);
			assert_eq!(
				pallet_hrmp_para::Deposits::<Runtime>::get((CHANNEL, DepositSide::Sender))
					.map(|d| d.amount),
				Some(3 * UNITS)
			);

			// WHEN it asks for more than the account has. THEN nothing changes and the answer is
			// a refusal.
			set_sender_deposit(2, 100 * UNITS);
			assert_eq!(held(SENDER), 3 * UNITS);

			// WHEN it gives the deposit back. THEN it is released, and not answered.
			let release = RuntimeCall::HrmpPara(pallet_hrmp_para::Call::receive {
				message: MessageToPara::V1(MessageToParaV1::Release {
					channel: CHANNEL,
					sender: true,
					recipient: true,
				}),
			});
			assert_ok!(release.dispatch(RuntimeOrigin::root()));
			assert_eq!(held(SENDER), 0);

			assert_eq!(
				answers(),
				vec![
					MessageToRelay::V1(MessageToRelayV1::DepositsSet { id: 1, result: Ok(()) }),
					MessageToRelay::V1(MessageToRelayV1::DepositsSet {
						id: 2,
						result: Err(DepositError::InsufficientFunds)
					}),
				]
			);
		});
	}
}

/// `pallet_xcm`'s trap account migration funds the trap account and keeps old traps claimable.
#[test]
fn pallet_xcm_trap_account_migration_works() {
	parachains_runtimes_test_utils::test_cases::pallet_xcm_trap_account_migration_works::<Runtime>(
		Default::default(),
		polkadot_runtime_constants::system_parachain::BROKER_ID,
	)
}
