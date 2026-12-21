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

//! Test cases for the chains where validators collate through `pallet-validator-collators`.

use codec::{Decode, DecodeLimit, Encode};
use cumulus_primitives_core::{
	relay_chain::well_known_keys::ONE_EPOCH_AGO_RANDOMNESS,
	runtime_decl_for_key_to_include_in_relay_proof::KeyToIncludeInRelayProofV1, RelayStorageKey,
	XcmpMessageFormat, XcmpMessageSource,
};
use frame_support::{
	assert_ok,
	dispatch::GetDispatchInfo,
	traits::{
		EnsureOrigin, Get, Hooks, OnFinalize, OnInitialize, OnRuntimeUpgrade, OneSessionHandler,
	},
	weights::Weight,
};
use frame_system::{pallet_prelude::BlockNumberFor, Pallet as System, RawOrigin};
use pallet_session::Pallet as Session;
use pallet_validator_collators::{
	CollatorDraw, DrawnCollators, ExternalValidatorSet, MaxCollators, Pallet as ValidatorCollators,
	PendingRotation, RotationState,
};
use parachains_runtimes_test_utils::{
	AccountIdOf, BasicParachainRuntime, ExtBuilder, RuntimeHelper, SessionKeysOf, ValidatorIdOf,
};
use sp_io::TestExternalities;
use sp_keystore::{testing::MemoryKeystore, KeystoreExt};
use sp_runtime::traits::{Block as BlockT, Dispatchable, TrailingZeroInput, Zero};
use std::collections::BTreeSet;
use xcm::{latest::prelude::*, VersionedXcm, MAX_XCM_DECODE_DEPTH};
use xcm_executor::traits::ConvertLocation;

/// A chain with two invulnerables, which have genesis keys, and `funded`, which can each pay the
/// key deposit.
fn ext_with_two_invulnerables<Runtime>(
	funded: &[AccountIdOf<Runtime>],
) -> (TestExternalities, Vec<AccountIdOf<Runtime>>)
where
	Runtime:
		BasicParachainRuntime + pallet_session::Config<Currency = pallet_balances::Pallet<Runtime>>,
	AccountIdOf<Runtime>: From<[u8; 32]>,
	ValidatorIdOf<Runtime>: From<AccountIdOf<Runtime>>,
{
	let invulnerables: Vec<AccountIdOf<Runtime>> = vec![[4u8; 32].into(), [1u8; 32].into()];
	let ed = <Runtime as pallet_balances::Config>::ExistentialDeposit::get();
	let funds = <Runtime as pallet_session::Config>::KeyDeposit::get() + ed;

	let mut ext = ExtBuilder::<Runtime>::default()
		.with_balances(funded.iter().map(|who| (who.clone(), funds)).collect())
		.with_collators(invulnerables.clone())
		.with_safe_xcm_version(xcm::latest::VERSION)
		// Genesis keys are not checked for ownership.
		.with_session_keys(
			invulnerables
				.iter()
				.zip([1u8, 4u8])
				.map(|(who, seed)| {
					let keys =
						SessionKeysOf::<Runtime>::decode(&mut TrailingZeroInput::new(&[seed; 64]))
							.expect("keys decode from zero-padded input");
					(who.clone(), who.clone().into(), keys)
				})
				.collect(),
		)
		.build();
	ext.register_extension(KeystoreExt::new(MemoryKeystore::new()));
	(ext, invulnerables)
}

/// `generate_keys` returns session keys and their ownership proof, `deliver` hands over a set.
pub fn validators_collate_only_after_governance_raises_the_cap<Runtime, AllPalletsWithoutSystem>(
	generate_keys: impl Fn(&AccountIdOf<Runtime>) -> (SessionKeysOf<Runtime>, Vec<u8>),
	deliver: impl Fn(u32, Vec<AccountIdOf<Runtime>>),
) where
	Runtime: BasicParachainRuntime
		+ pallet_validator_collators::Config
		+ pallet_session::Config<Currency = pallet_balances::Pallet<Runtime>>,
	<Runtime as frame_system::Config>::RuntimeCall:
		From<pallet_session::Call<Runtime>> + From<pallet_validator_collators::Call<Runtime>>,
	AccountIdOf<Runtime>: From<[u8; 32]>,
	ValidatorIdOf<Runtime>: From<AccountIdOf<Runtime>>,
	AllPalletsWithoutSystem:
		OnInitialize<BlockNumberFor<Runtime>> + OnFinalize<BlockNumberFor<Runtime>>,
{
	let with_keys: AccountIdOf<Runtime> = [2u8; 32].into();
	let without_keys: AccountIdOf<Runtime> = [3u8; 32].into();
	let (mut ext, invulnerables) =
		ext_with_two_invulnerables::<Runtime>(core::slice::from_ref(&with_keys));

	ext.execute_with(|| {
		let dispatch = |origin: RawOrigin<AccountIdOf<Runtime>>,
		                call: <Runtime as frame_system::Config>::RuntimeCall| {
			call.dispatch(origin.into()).map(|_| ()).map_err(|e| e.error)
		};
		let (keys, proof) = generate_keys(&with_keys);
		assert_ok!(dispatch(
			RawOrigin::Signed(with_keys.clone()),
			pallet_session::Call::<Runtime>::set_keys { keys, proof }.into()
		));
		let next_two_blocks = || {
			let now: u32 = System::<Runtime>::block_number()
				.try_into()
				.unwrap_or_else(|_| panic!("the block number fits a u32"));
			RuntimeHelper::<Runtime, AllPalletsWithoutSystem>::run_to_block(
				now + 2,
				invulnerables[0].clone(),
			);
		};

		let collator_selection = || {
			pallet_collator_selection::Invulnerables::<Runtime>::get()
				.into_iter()
				.map(ValidatorIdOf::<Runtime>::from)
				.collect::<Vec<_>>()
		};

		// GIVEN no cap, two invulnerables and a validator with keys
		assert!(!MaxCollators::<Runtime>::exists());
		assert_eq!(MaxCollators::<Runtime>::get(), CollatorDraw::None);
		let session_before = Session::<Runtime>::current_index();
		assert_eq!(Session::<Runtime>::validators(), collator_selection());

		// WHEN the validator set of era 1 arrives
		deliver(1, vec![with_keys.clone(), without_keys.clone()]);
		assert_eq!(ExternalValidatorSet::<Runtime>::get().map(|set| set.era), Some(1));
		next_two_blocks();

		// THEN two forced rotations draw no validator and the invulnerables collate unchanged
		assert_eq!(Session::<Runtime>::current_index(), session_before + 2);
		// AND blocks of invulnerables are not counted
		assert_eq!(
			pallet_validator_collators::AuthoredBlocks::<Runtime>::iter_values().sum::<u32>(),
			0
		);
		assert_eq!(PendingRotation::<Runtime>::get(), RotationState::Idle);
		assert_eq!(
			DrawnCollators::<Runtime>::get().map(|drawn| (drawn.era, drawn.collators.len())),
			Some((1, 0))
		);
		assert_eq!(Session::<Runtime>::validators(), collator_selection());

		// WHEN governance removes the cap
		assert_ok!(dispatch(
			RawOrigin::Root,
			pallet_validator_collators::Call::<Runtime>::set_max_collators {
				max: CollatorDraw::All
			}
			.into()
		));
		next_two_blocks();

		// THEN the validator with keys collates in the gap after the last invulnerable
		assert_eq!(Session::<Runtime>::current_index(), session_before + 4);
		let mut expected = collator_selection();
		expected.push(with_keys.clone().into());
		assert_eq!(Session::<Runtime>::validators(), expected);
	});
}

/// Governance stops validator collation with the cap `None`. The two forced rotations take the
/// drawn validators out of the session and later rotations keep them out.
///
/// `generate_keys` and `deliver` are as in
/// [`validators_collate_only_after_governance_raises_the_cap`]. `report` makes a report and tells
/// whether it reached Asset Hub.
pub fn governance_stops_validator_collation<Runtime, AllPalletsWithoutSystem>(
	generate_keys: impl Fn(&AccountIdOf<Runtime>) -> (SessionKeysOf<Runtime>, Vec<u8>),
	deliver: impl Fn(u32, Vec<AccountIdOf<Runtime>>),
	report: impl Fn() -> bool,
) where
	Runtime: BasicParachainRuntime
		+ pallet_validator_collators::Config
		+ pallet_session::Config<Currency = pallet_balances::Pallet<Runtime>>,
	<Runtime as frame_system::Config>::RuntimeCall:
		From<pallet_session::Call<Runtime>> + From<pallet_validator_collators::Call<Runtime>>,
	AccountIdOf<Runtime>: From<[u8; 32]>,
	ValidatorIdOf<Runtime>: From<AccountIdOf<Runtime>>,
	AllPalletsWithoutSystem:
		OnInitialize<BlockNumberFor<Runtime>> + OnFinalize<BlockNumberFor<Runtime>>,
{
	let validator: AccountIdOf<Runtime> = [2u8; 32].into();
	let (mut ext, invulnerables) =
		ext_with_two_invulnerables::<Runtime>(core::slice::from_ref(&validator));

	ext.execute_with(|| {
		let dispatch = |origin: RawOrigin<AccountIdOf<Runtime>>,
		                call: <Runtime as frame_system::Config>::RuntimeCall| {
			call.dispatch(origin.into()).map(|_| ()).map_err(|e| e.error)
		};
		let set_cap = |max| {
			dispatch(
				RawOrigin::Root,
				pallet_validator_collators::Call::<Runtime>::set_max_collators { max }.into(),
			)
		};
		let next_two_blocks = || {
			let now: u32 = System::<Runtime>::block_number()
				.try_into()
				.unwrap_or_else(|_| panic!("the block number fits a u32"));
			RuntimeHelper::<Runtime, AllPalletsWithoutSystem>::run_to_block(
				now + 2,
				invulnerables[0].clone(),
			);
		};
		let collator_selection = || {
			pallet_collator_selection::Invulnerables::<Runtime>::get()
				.into_iter()
				.map(ValidatorIdOf::<Runtime>::from)
				.collect::<Vec<_>>()
		};
		let drawn = || {
			DrawnCollators::<Runtime>::get().map(|drawn| (drawn.era, drawn.collators.into_inner()))
		};
		let author_and_report = || {
			<ValidatorCollators<Runtime> as pallet_authorship::EventHandler<_, _>>::note_author(
				validator.clone(),
			);
			report()
		};

		// GIVEN a cap and a validator with keys, drawn from the set of era 1
		let (keys, proof) = generate_keys(&validator);
		assert_ok!(dispatch(
			RawOrigin::Signed(validator.clone()),
			pallet_session::Call::<Runtime>::set_keys { keys, proof }.into()
		));
		assert_ok!(set_cap(CollatorDraw::UpTo(1)));
		deliver(1, vec![validator.clone()]);
		next_two_blocks();
		assert_eq!(drawn(), Some((1, vec![validator.clone()])));
		// AND it collates in the gap after the last invulnerable and its blocks reach Asset Hub
		let mut with_validator = collator_selection();
		with_validator.push(validator.clone().into());
		assert_eq!(Session::<Runtime>::validators(), with_validator);
		assert!(author_and_report());

		// WHEN governance sets the cap to `None`
		assert_ok!(set_cap(CollatorDraw::None));
		let session = Session::<Runtime>::current_index();
		next_two_blocks();

		// THEN two forced rotations draw no one and leave only the invulnerables in the session
		assert_eq!(Session::<Runtime>::current_index(), session + 2);
		assert_eq!(PendingRotation::<Runtime>::get(), RotationState::Idle);
		assert_eq!(drawn(), Some((1, vec![])));
		assert_eq!(Session::<Runtime>::validators(), collator_selection());
		// AND its blocks no longer reach Asset Hub
		assert!(!author_and_report());

		// WHEN the next two regular rotations come
		Session::<Runtime>::rotate_session();
		Session::<Runtime>::rotate_session();
		// THEN the validator stays out
		assert_eq!(drawn(), Some((1, vec![])));
		assert_eq!(Session::<Runtime>::validators(), collator_selection());
	});
}

/// Drawn validators sit after the invulnerables in the session and in Aura, so no-shows among them
/// leave short gaps instead of one long gap every round. Candidates stay last, followed by no drawn
/// validator.
///
/// `generate_keys` and `deliver` are as in
/// [`validators_collate_only_after_governance_raises_the_cap`].
pub fn drawn_validators_sit_between_the_invulnerables<Runtime, AllPalletsWithoutSystem>(
	generate_keys: impl Fn(&AccountIdOf<Runtime>) -> (SessionKeysOf<Runtime>, Vec<u8>),
	deliver: impl Fn(u32, Vec<AccountIdOf<Runtime>>),
) where
	Runtime: BasicParachainRuntime
		+ pallet_validator_collators::Config
		+ pallet_aura::Config
		+ pallet_session::Config<Currency = pallet_balances::Pallet<Runtime>>,
	<Runtime as frame_system::Config>::RuntimeCall:
		From<pallet_session::Call<Runtime>> + From<pallet_validator_collators::Call<Runtime>>,
	AccountIdOf<Runtime>: From<[u8; 32]>,
	ValidatorIdOf<Runtime>: From<AccountIdOf<Runtime>>,
	AllPalletsWithoutSystem:
		OnInitialize<BlockNumberFor<Runtime>> + OnFinalize<BlockNumberFor<Runtime>>,
{
	let validators: Vec<AccountIdOf<Runtime>> = vec![[2u8; 32].into(), [3u8; 32].into()];
	let candidate: AccountIdOf<Runtime> = [5u8; 32].into();
	let funded = [validators.clone(), vec![candidate.clone()]].concat();
	let (mut ext, invulnerables) = ext_with_two_invulnerables::<Runtime>(&funded);

	ext.execute_with(|| {
		let dispatch = |origin: RawOrigin<AccountIdOf<Runtime>>,
		                call: <Runtime as frame_system::Config>::RuntimeCall| {
			call.dispatch(origin.into()).map(|_| ()).map_err(|e| e.error)
		};

		// GIVEN two invulnerables, a candidate, two validators, all with keys, and a cap of two
		for who in &funded {
			let (keys, proof) = generate_keys(who);
			assert_ok!(dispatch(
				RawOrigin::Signed(who.clone()),
				pallet_session::Call::<Runtime>::set_keys { keys, proof }.into()
			));
		}
		pallet_collator_selection::CandidateList::<Runtime>::put(
			frame_support::BoundedVec::truncate_from(vec![
				pallet_collator_selection::CandidateInfo {
					who: candidate.clone(),
					deposit: Zero::zero(),
				},
			]),
		);
		pallet_collator_selection::DesiredCandidates::<Runtime>::put(1);
		assert_ok!(dispatch(
			RawOrigin::Root,
			pallet_validator_collators::Call::<Runtime>::set_max_collators {
				max: CollatorDraw::UpTo(2)
			}
			.into()
		));

		// WHEN the validator set of era 1 arrives and the two forced rotations enact the draw
		deliver(1, validators.clone());
		let now: u32 = System::<Runtime>::block_number()
			.try_into()
			.unwrap_or_else(|_| panic!("the block number fits a u32"));
		RuntimeHelper::<Runtime, AllPalletsWithoutSystem>::run_to_block(
			now + 2,
			invulnerables[0].clone(),
		);

		// THEN both validators are drawn
		let drawn = DrawnCollators::<Runtime>::get()
			.map(|drawn| drawn.collators.into_inner())
			.unwrap_or_default();
		assert_eq!(
			drawn.iter().cloned().collect::<BTreeSet<_>>(),
			validators.into_iter().collect()
		);
		// AND each follows an invulnerable, the first invulnerable still first
		// AND the candidate comes last, followed across the wrap by the first invulnerable
		let invulnerables = pallet_collator_selection::Invulnerables::<Runtime>::get();
		let expected: Vec<ValidatorIdOf<Runtime>> = vec![
			invulnerables[0].clone().into(),
			drawn[0].clone().into(),
			invulnerables[1].clone().into(),
			drawn[1].clone().into(),
			candidate.into(),
		];
		assert_eq!(Session::<Runtime>::validators(), expected);
		// AND Aura gives out slots in the same order
		let aura = sp_runtime::KeyTypeId(*b"aura");
		let expected_authorities = expected
			.iter()
			.map(|who| {
				pallet_session::NextKeys::<Runtime>::get(who)
					.and_then(|keys| {
						sp_runtime::traits::OpaqueKeys::get::<
							<Runtime as pallet_aura::Config>::AuthorityId,
						>(&keys, aura)
					})
					.expect("every session validator has an Aura key")
			})
			.collect::<Vec<_>>();
		assert_eq!(pallet_aura::Authorities::<Runtime>::get().into_inner(), expected_authorities);
	});
}

/// Each case is a cap and the expected threshold.
pub fn kick_threshold_follows_the_cap<Runtime>(
	session_length: BlockNumberFor<Runtime>,
	cases: &[(CollatorDraw, BlockNumberFor<Runtime>)],
) where
	Runtime: BasicParachainRuntime + pallet_validator_collators::Config,
	ValidatorIdOf<Runtime>: From<AccountIdOf<Runtime>>,
{
	let threshold = || <Runtime as pallet_collator_selection::Config>::KickThreshold::get();

	ExtBuilder::<Runtime>::default().build().execute_with(|| {
		// GIVEN no validator may collate
		// THEN the kick threshold is one session
		assert_eq!(MaxCollators::<Runtime>::get(), CollatorDraw::None);
		assert_eq!(threshold(), session_length);

		for (cap, expected) in cases {
			// GIVEN governance sets a cap
			MaxCollators::<Runtime>::put(*cap);
			// THEN the threshold covers two Aura rounds of the capped validators and all collators
			assert_eq!(threshold(), *expected, "cap {cap:?}");
		}
	});
}

/// Collator selection changes and kicks need the regular rotation.
pub fn regular_rotation_keeps_its_period<Runtime>(period: u32, offset: u32)
where
	Runtime: BasicParachainRuntime + pallet_validator_collators::Config,
	ValidatorIdOf<Runtime>: From<AccountIdOf<Runtime>>,
	BlockNumberFor<Runtime>: From<u32>,
{
	use pallet_session::ShouldEndSession;
	let should_end = |block: u32| {
		<Runtime as pallet_session::Config>::ShouldEndSession::should_end_session(block.into())
	};

	ExtBuilder::<Runtime>::default().build().execute_with(|| {
		// GIVEN no rotation is forced
		assert_eq!(PendingRotation::<Runtime>::get(), RotationState::Idle);
		for session in 1..=3 {
			let end = offset + session * period;
			// WHEN the session period ends
			// THEN the session rotates, not a block earlier or later
			assert!(should_end(end), "block {end}");
			assert!(!should_end(end - 1), "block {}", end - 1);
			assert!(!should_end(end + 1), "block {}", end + 1);
		}
	});
}

/// The Polkadot relay chain's `max_head_data_size`, set by relay governance.
const MAX_HEAD_DATA_SIZE: u32 = 20_480;

pub fn aura_authorities_fit_the_relay_head_data<Runtime>()
where
	Runtime: BasicParachainRuntime + pallet_aura::Config,
	ValidatorIdOf<Runtime>: From<AccountIdOf<Runtime>>,
	AccountIdOf<Runtime>: From<[u8; 32]>,
{
	let max = <Runtime as pallet_aura::Config>::MaxAuthorities::get();
	let entry = |i: u32| {
		let mut bytes = [0u8; 32];
		bytes[..4].copy_from_slice(&i.to_le_bytes());
		let key = <Runtime as pallet_aura::Config>::AuthorityId::decode(&mut &bytes[..])
			.expect("32 bytes decode as an Aura key");
		(AccountIdOf::<Runtime>::from(bytes), key)
	};
	let collators = (0..max + 100).map(entry).collect::<Vec<_>>();

	ExtBuilder::<Runtime>::default().build().execute_with(|| {
		// GIVEN more collators than `MaxAuthorities`
		// WHEN a session enacts them
		let iter = || collators.iter().map(|(who, key)| (who, key.clone()));
		<pallet_aura::Pallet<Runtime> as OneSessionHandler<AccountIdOf<Runtime>>>::on_new_session(
			true,
			iter(),
			iter(),
		);
		// THEN Aura keeps the first `MaxAuthorities`, the invulnerables first
		let authorities = pallet_aura::Authorities::<Runtime>::get();
		assert_eq!(authorities.len() as u32, max);
		assert_eq!(authorities.first(), collators.first().map(|(_, key)| key));
		// AND the header stays under the relay chain's head-data limit
		let header = System::<Runtime>::finalize();
		// Digests and block number of a live header, about 150 bytes, missing from the test block.
		const ALLOWANCE: u32 = 256;
		let size = header.encode().len() as u32 + ALLOWANCE;
		assert!(size <= MAX_HEAD_DATA_SIZE, "a header with {max} authorities is {size} bytes");
	});
}

/// `others` are XCM origin locations that must be rejected.
pub fn only_asset_hub_sets_the_validator_set<Runtime, LocationToAccountId>(
	asset_hub: Location,
	others: Vec<Location>,
) where
	Runtime: pallet_validator_collators::Config,
	<Runtime as frame_system::Config>::RuntimeOrigin: From<pallet_xcm::Origin>
		+ From<cumulus_pallet_xcm::Origin>
		+ From<RawOrigin<AccountIdOf<Runtime>>>,
	LocationToAccountId: ConvertLocation<AccountIdOf<Runtime>>,
{
	let as_xcm = |location: Location| {
		<Runtime as frame_system::Config>::RuntimeOrigin::from(pallet_xcm::Origin::Xcm(location))
	};

	// GIVEN Asset Hub's location as an XCM origin
	// WHEN it sets the validator set THEN it is accepted
	assert!(<Runtime as pallet_validator_collators::Config>::SetOrigin::try_origin(as_xcm(
		asset_hub.clone()
	))
	.is_ok());

	// GIVEN any other origin
	let Some(Parachain(asset_hub_id)) = asset_hub.last() else {
		panic!("Asset Hub is a sibling parachain")
	};
	let sovereign = LocationToAccountId::convert_location(&asset_hub).unwrap();
	let rejected = [
		<Runtime as frame_system::Config>::RuntimeOrigin::from(RawOrigin::Root),
		as_xcm(Location::parent()),
	]
	.into_iter()
	.chain(others.into_iter().map(as_xcm))
	.chain([
		cumulus_pallet_xcm::Origin::SiblingParachain((*asset_hub_id).into()).into(),
		RawOrigin::Signed(sovereign).into(),
	]);
	for origin in rejected {
		// WHEN it sets the validator set THEN it is rejected
		assert!(
			<Runtime as pallet_validator_collators::Config>::SetOrigin::try_origin(origin).is_err()
		);
	}
}

fn set_validators<Runtime: pallet_validator_collators::Config>(
	validators: Vec<AccountIdOf<Runtime>>,
) -> pallet_validator_collators::Call<Runtime> {
	pallet_validator_collators::Call::set_validators {
		era: 1,
		validators: validators
			.into_iter()
			.collect::<BTreeSet<_>>()
			.try_into()
			.unwrap_or_else(|_| panic!("the set fits `MaxValidators`")),
	}
}

/// `rejected_by_call` is a location whose unpaid messages pass the barrier but cannot set the
/// validators.
pub fn asset_hub_message_sets_the_validator_set_unpaid<Runtime, XcmConfig>(
	mut ext: TestExternalities,
	asset_hub: Location,
	rejected_by_call: Location,
) where
	Runtime: pallet_validator_collators::Config,
	XcmConfig: xcm_executor::Config<RuntimeCall = <Runtime as frame_system::Config>::RuntimeCall>,
	<Runtime as frame_system::Config>::RuntimeCall: From<pallet_validator_collators::Call<Runtime>>,
	AccountIdOf<Runtime>: From<[u8; 32]>,
{
	let alice = AccountIdOf::<Runtime>::from([1u8; 32]);
	let execute = |from: Location| {
		let call: <Runtime as frame_system::Config>::RuntimeCall =
			set_validators::<Runtime>(vec![alice.clone()]).into();
		let message: Xcm<<Runtime as frame_system::Config>::RuntimeCall> = Xcm::builder_unsafe()
			.unpaid_execution(Unlimited, None)
			.transact(OriginKind::Xcm, None, call.encode())
			.build();
		let mut id = [0u8; 32];
		xcm_executor::XcmExecutor::<XcmConfig>::prepare_and_execute(
			from,
			message,
			&mut id,
			Weight::MAX,
			// No credit, so only the barrier lets the message through.
			Weight::zero(),
		)
	};
	ext.execute_with(|| {
		// GIVEN the unpaid `Transact` of `set_validators` that Asset Hub sends
		// WHEN another sibling sends it
		// THEN the barrier rejects it
		assert_eq!(
			execute(Location::new(1, Parachain(2000)))
				.ensure_complete()
				.map_err(|e| e.error),
			Err(XcmError::Barrier)
		);
		// WHEN `rejected_by_call` sends it THEN the call rejects its origin
		assert_ok!(execute(rejected_by_call).ensure_complete());
		assert!(ExternalValidatorSet::<Runtime>::get().is_none());

		// WHEN Asset Hub sends it
		// THEN it executes without fees and stores the set
		assert_ok!(execute(asset_hub).ensure_complete());
		assert_eq!(
			ExternalValidatorSet::<Runtime>::get()
				.map(|set| (set.era, set.validators.into_inner().into_iter().collect::<Vec<_>>())),
			Some((1, vec![alice.clone()]))
		);
	});
}

/// Only the stored set's validators are reported.
pub fn report_reaches_asset_hub_as_an_unpaid_transact<Runtime, OutboundMessages>(
	asset_hub: Location,
	encoded_report: impl Fn(&[(AccountIdOf<Runtime>, u32)]) -> Vec<u8>,
) where
	Runtime: BasicParachainRuntime + pallet_validator_collators::Config,
	OutboundMessages: XcmpMessageSource,
	<Runtime as frame_system::Config>::RuntimeEvent:
		From<pallet_validator_collators::Event<Runtime>>,
	<Runtime as frame_system::Config>::RuntimeOrigin: From<pallet_xcm::Origin>,
	ValidatorIdOf<Runtime>: From<AccountIdOf<Runtime>>,
	AccountIdOf<Runtime>: From<[u8; 32]>,
{
	let alice = AccountIdOf::<Runtime>::from([1u8; 32]);
	let outside_the_set = AccountIdOf::<Runtime>::from([9u8; 32]);
	let Some(Parachain(asset_hub_id)) = asset_hub.last().cloned() else {
		panic!("Asset Hub is a sibling parachain")
	};
	ExtBuilder::<Runtime>::default()
		.with_safe_xcm_version(xcm::latest::VERSION)
		.build()
		.execute_with(|| {
			// GIVEN a set with Alice, and blocks of Alice and of a validator outside the set, both
			// drawn when they authored, as after a new set without the second
			cumulus_pallet_parachain_system::Pallet::<Runtime>::open_outbound_hrmp_channel_for_benchmarks_or_tests(
				asset_hub_id.into(),
			);
			assert_ok!(ValidatorCollators::<Runtime>::set_validators(
				pallet_xcm::Origin::Xcm(asset_hub).into(),
				1,
				[alice.clone()]
					.into_iter()
					.collect::<BTreeSet<_>>()
					.try_into()
					.unwrap_or_else(|_| panic!("one validator fits `MaxValidators`")),
			));
			set_drawn::<Runtime>(&[&alice, &outside_the_set]);
			for who in [&alice, &alice, &alice, &outside_the_set] {
				<ValidatorCollators<Runtime> as pallet_authorship::EventHandler<_, _>>::note_author(
					who.clone(),
				);
			}

			// WHEN the report block comes
			let period = pallet_validator_collators::ReportPeriod::<Runtime>::get();
			System::<Runtime>::reset_events();
			ValidatorCollators::<Runtime>::on_poll(
				period,
				&mut frame_support::weights::WeightMeter::new(),
			);

			// THEN only Alice's count is reported
			let reported: <Runtime as frame_system::Config>::RuntimeEvent =
				pallet_validator_collators::Event::<Runtime>::BlocksReported {
					authors: 2,
					reported: 1,
				}
				.into();
			assert!(System::<Runtime>::events().iter().any(|record| record.event == reported));
			// AND it is queued for Asset Hub as an unpaid `Transact`
			let messages = OutboundMessages::take_outbound_messages(usize::MAX, &[]);
			assert_eq!(messages.len(), 1);
			let (destination, page) = &messages[0];
			assert_eq!(*destination, asset_hub_id.into());
			let mut data = &page[..];
			assert_eq!(
				XcmpMessageFormat::decode(&mut data),
				Ok(XcmpMessageFormat::ConcatenatedVersionedXcm)
			);
			let xcm: Xcm<()> =
				VersionedXcm::<()>::decode_with_depth_limit(MAX_XCM_DECODE_DEPTH, &mut data)
					.unwrap()
					.try_into()
					.unwrap();
			let expected_call = encoded_report(&[(alice.clone(), 3)]);
			assert!(matches!(
				xcm.0.as_slice(),
				[
					UnpaidExecution { weight_limit: Unlimited, check_origin: None },
					Transact { origin_kind: OriginKind::Native, call, .. },
					SetTopic(_),
				] if call.encoded() == expected_call.as_slice()
			));
		});
}

/// `service_weight` is the message queue's service weight.
pub fn full_validator_set_fits_the_message_queue<Runtime>(service_weight: Weight)
where
	Runtime: pallet_validator_collators::Config,
	AccountIdOf<Runtime>: From<[u8; 32]>,
{
	// GIVEN the largest validator set Asset Hub sends
	let max = <Runtime as pallet_validator_collators::Config>::MaxValidators::get();
	let call = set_validators::<Runtime>(
		(0..max)
			.map(|i| {
				let mut account = [0u8; 32];
				account[..4].copy_from_slice(&i.to_le_bytes());
				AccountIdOf::<Runtime>::from(account)
			})
			.collect(),
	);
	// WHEN this chain processes it
	// THEN it fits the service weight
	let weight = call.get_dispatch_info().call_weight;
	assert!(service_weight.all_gte(weight), "a set of {max} validators weighs {weight:?}");
}

/// `pallet-validator-collators` reads the epoch randomness from every relay chain state proof.
pub fn relay_proof_request_includes_the_validator_collators_randomness_key<Runtime, Block>()
where
	Block: BlockT,
	Runtime: KeyToIncludeInRelayProofV1<Block>,
{
	// WHEN a collator asks which relay chain keys to prove
	let keys = Runtime::keys_to_prove().keys;
	// THEN the randomness key is requested
	assert!(keys.contains(&RelayStorageKey::Top(ONE_EPOCH_AGO_RANDOMNESS.to_vec())));
}

/// Makes `invulnerable` an invulnerable and `candidates` the candidates of collator selection.
fn set_collator_selection<Runtime: pallet_collator_selection::Config>(
	invulnerable: &AccountIdOf<Runtime>,
	candidates: &[&AccountIdOf<Runtime>],
) {
	pallet_collator_selection::Invulnerables::<Runtime>::put(
		frame_support::BoundedVec::truncate_from(vec![invulnerable.clone()]),
	);
	pallet_collator_selection::CandidateList::<Runtime>::put(
		frame_support::BoundedVec::truncate_from(
			candidates
				.iter()
				.map(|who| pallet_collator_selection::CandidateInfo {
					who: (*who).clone(),
					deposit: Zero::zero(),
				})
				.collect(),
		),
	);
}

/// Stores `drawn` as the validators drawn for era 1, as a rotation does.
fn set_drawn<Runtime: pallet_validator_collators::Config>(drawn: &[&AccountIdOf<Runtime>]) {
	DrawnCollators::<Runtime>::put(pallet_validator_collators::EraCollators {
		era: 1,
		collators: frame_support::BoundedVec::truncate_from(
			drawn.iter().map(|who| (*who).clone()).collect(),
		),
	});
}

/// Sets the last runtime upgrade to `spec_version`.
pub fn set_last_upgrade<Runtime: frame_system::Config>(spec_version: u32) {
	frame_system::LastRuntimeUpgrade::<Runtime>::put(frame_system::LastRuntimeUpgradeInfo {
		spec_version: spec_version.into(),
		spec_name: Default::default(),
	});
}

/// Only drawn validators earn collation points. Invulnerables and candidates collate from their own
/// slot in every era, so an undrawn validator that is also a candidate earns nothing, also when it
/// leaves candidacy before the report. A drawn validator is paid also when it is a candidate.
pub fn only_drawn_collators_earn_points<Runtime, OutboundMessages>(
	asset_hub: Location,
	encoded_report: impl Fn(&[(AccountIdOf<Runtime>, u32)]) -> Vec<u8>,
) where
	Runtime: BasicParachainRuntime + pallet_validator_collators::Config,
	OutboundMessages: XcmpMessageSource,
	<Runtime as frame_system::Config>::RuntimeOrigin: From<pallet_xcm::Origin>,
	ValidatorIdOf<Runtime>: From<AccountIdOf<Runtime>>,
	AccountIdOf<Runtime>: From<[u8; 32]>,
{
	use pallet_validator_collators::AuthoredBlocks;
	let drawn = AccountIdOf::<Runtime>::from([1u8; 32]);
	let drawn_candidate = AccountIdOf::<Runtime>::from([2u8; 32]);
	let undrawn_candidate = AccountIdOf::<Runtime>::from([3u8; 32]);
	let invulnerable = AccountIdOf::<Runtime>::from([4u8; 32]);
	let Some(Parachain(asset_hub_id)) = asset_hub.last().cloned() else {
		panic!("Asset Hub is a sibling parachain")
	};
	let author = author::<Runtime>;
	let report = report::<Runtime>;
	let sent = sent_reports::<OutboundMessages>;
	ExtBuilder::<Runtime>::default()
		.with_safe_xcm_version(xcm::latest::VERSION)
		.build()
		.execute_with(|| {
			cumulus_pallet_parachain_system::Pallet::<Runtime>::open_outbound_hrmp_channel_for_benchmarks_or_tests(
				asset_hub_id.into(),
			);
			// GIVEN a stored set of four validators, two of them drawn after the first report
			// AND one drawn and one undrawn validator are candidates, another is an invulnerable
			assert_ok!(ValidatorCollators::<Runtime>::set_validators(
				pallet_xcm::Origin::Xcm(asset_hub.clone()).into(),
				1,
				[&drawn, &drawn_candidate, &undrawn_candidate, &invulnerable]
					.into_iter()
					.cloned()
					.collect::<BTreeSet<_>>()
					.try_into()
					.unwrap_or_else(|_| panic!("four validators fit `MaxValidators`")),
			));
			set_collator_selection::<Runtime>(&invulnerable, &[&drawn_candidate, &undrawn_candidate]);

			// WHEN set members author blocks before any draw and the report block comes
			author(&drawn, 1);
			author(&undrawn_candidate, 1);
			report();
			// THEN nothing is sent, no draw means no one is paid
			assert!(sent().is_empty());
			assert_eq!(AuthoredBlocks::<Runtime>::iter().count(), 0);

			set_drawn::<Runtime>(&[&drawn, &drawn_candidate]);

			// WHEN the drawn validator and the undrawn collators author blocks and the report
			// block comes
			author(&drawn, 3);
			author(&undrawn_candidate, 2);
			author(&invulnerable, 1);
			report();
			// THEN only the drawn validator's blocks are sent to Asset Hub
			assert_eq!(sent(), vec![encoded_report(&[(drawn.clone(), 3)])]);
			// AND the undrawn counts are gone, not kept for a later report
			assert_eq!(AuthoredBlocks::<Runtime>::iter().count(), 0);

			// WHEN the drawn candidate authors blocks
			author(&drawn_candidate, 2);
			report();
			// THEN they are sent, it is paid as drawn
			assert_eq!(sent(), vec![encoded_report(&[(drawn_candidate.clone(), 2)])]);

			// WHEN the undrawn candidate authors from its candidate slot and leaves candidacy
			// before the report, as a candidacy cycled between two rotations
			author(&undrawn_candidate, 2);
			set_collator_selection::<Runtime>(&invulnerable, &[&drawn_candidate]);
			report();
			// THEN nothing is sent and its counts are gone
			assert!(sent().is_empty());
			assert_eq!(AuthoredBlocks::<Runtime>::iter().count(), 0);
		});
}

/// Counts `blocks` blocks authored by `who`.
fn author<Runtime: pallet_validator_collators::Config>(who: &AccountIdOf<Runtime>, blocks: u32) {
	for _ in 0..blocks {
		<ValidatorCollators<Runtime> as pallet_authorship::EventHandler<_, _>>::note_author(
			who.clone(),
		);
	}
}

/// Runs the report block.
fn report<Runtime: pallet_validator_collators::Config>() {
	ValidatorCollators::<Runtime>::on_poll(
		pallet_validator_collators::ReportPeriod::<Runtime>::get(),
		&mut frame_support::weights::WeightMeter::new(),
	)
}

/// The reports sent, as the encoded calls they carry.
fn sent_reports<OutboundMessages: XcmpMessageSource>() -> Vec<Vec<u8>> {
	OutboundMessages::take_outbound_messages(usize::MAX, &[])
		.into_iter()
		.filter(|(_, page)| page.len() > 1)
		.map(|(_, page)| {
			let mut data = &page[1..];
			let xcm: Xcm<()> =
				VersionedXcm::<()>::decode_with_depth_limit(MAX_XCM_DECODE_DEPTH, &mut data)
					.unwrap()
					.try_into()
					.unwrap();
			match xcm.0.as_slice() {
				[_, Transact { call, .. }, ..] => call.encoded().to_vec(),
				other => panic!("unexpected report {other:?}"),
			}
		})
		.collect()
}

/// Blocks count for the draw they were authored under, since the pallet counts a block only if
/// its author is drawn at that time (<https://github.com/paritytech/polkadot-sdk/pull/14282>).
/// Blocks authored while drawn are credited after a redraw that does not draw the author again,
/// and blocks authored from a candidate slot before the draw are not.
pub fn blocks_count_for_the_draw_they_were_authored_under<Runtime, OutboundMessages>(
	asset_hub: Location,
	encoded_report: impl Fn(&[(AccountIdOf<Runtime>, u32)]) -> Vec<u8>,
) where
	Runtime: BasicParachainRuntime + pallet_validator_collators::Config,
	OutboundMessages: XcmpMessageSource,
	<Runtime as frame_system::Config>::RuntimeOrigin: From<pallet_xcm::Origin>,
	ValidatorIdOf<Runtime>: From<AccountIdOf<Runtime>>,
	AccountIdOf<Runtime>: From<[u8; 32]>,
{
	use pallet_validator_collators::AuthoredBlocks;
	let validator = AccountIdOf::<Runtime>::from([1u8; 32]);
	let candidate = AccountIdOf::<Runtime>::from([2u8; 32]);
	let invulnerable = AccountIdOf::<Runtime>::from([4u8; 32]);
	let Some(Parachain(asset_hub_id)) = asset_hub.last().cloned() else {
		panic!("Asset Hub is a sibling parachain")
	};
	ExtBuilder::<Runtime>::default()
		.with_safe_xcm_version(xcm::latest::VERSION)
		.build()
		.execute_with(|| {
			cumulus_pallet_parachain_system::Pallet::<Runtime>::open_outbound_hrmp_channel_for_benchmarks_or_tests(
				asset_hub_id.into(),
			);
			// GIVEN a stored set of a validator and a candidate, with the validator drawn
			assert_ok!(ValidatorCollators::<Runtime>::set_validators(
				pallet_xcm::Origin::Xcm(asset_hub.clone()).into(),
				1,
				[validator.clone(), candidate.clone()]
					.into_iter()
					.collect::<BTreeSet<_>>()
					.try_into()
					.unwrap_or_else(|_| panic!("two validators fit `MaxValidators`")),
			));
			set_collator_selection::<Runtime>(&invulnerable, &[&candidate]);
			set_drawn::<Runtime>(&[&validator]);
			// AND both author 2 blocks, the validator as drawn and the candidate from its slot
			author::<Runtime>(&validator, 2);
			author::<Runtime>(&candidate, 2);

			// WHEN a redraw draws the candidate instead of the validator before the report block
			set_drawn::<Runtime>(&[&candidate]);
			report::<Runtime>();

			// THEN only the validator's blocks are sent, authored while it was drawn
			assert_eq!(
				sent_reports::<OutboundMessages>(),
				vec![encoded_report(&[(validator.clone(), 2)])]
			);
			// AND the candidate's blocks were never counted
			assert_eq!(AuthoredBlocks::<Runtime>::iter().count(), 0);
		});
}

/// A failed report keeps every count of the stored set for the next report, also of a validator no
/// longer drawn.
pub fn failed_report_keeps_the_counts<Runtime>(asset_hub: Location)
where
	Runtime: BasicParachainRuntime + pallet_validator_collators::Config,
	<Runtime as frame_system::Config>::RuntimeOrigin: From<pallet_xcm::Origin>,
	ValidatorIdOf<Runtime>: From<AccountIdOf<Runtime>>,
	AccountIdOf<Runtime>: From<[u8; 32]>,
{
	use pallet_validator_collators::AuthoredBlocks;
	let drawn = AccountIdOf::<Runtime>::from([1u8; 32]);
	let undrawn = AccountIdOf::<Runtime>::from([2u8; 32]);
	ExtBuilder::<Runtime>::default().build().execute_with(|| {
		// GIVEN no channel to Asset Hub, so the report cannot be sent
		// AND a stored set of two validators that both authored while drawn, one no longer drawn
		assert_ok!(ValidatorCollators::<Runtime>::set_validators(
			pallet_xcm::Origin::Xcm(asset_hub).into(),
			1,
			[drawn.clone(), undrawn.clone()]
				.into_iter()
				.collect::<BTreeSet<_>>()
				.try_into()
				.unwrap_or_else(|_| panic!("two validators fit `MaxValidators`")),
		));
		set_drawn::<Runtime>(&[&drawn, &undrawn]);
		for who in [&drawn, &undrawn] {
			<ValidatorCollators<Runtime> as pallet_authorship::EventHandler<_, _>>::note_author(
				who.clone(),
			);
		}
		set_drawn::<Runtime>(&[&drawn]);

		// WHEN the report block comes
		ValidatorCollators::<Runtime>::on_poll(
			pallet_validator_collators::ReportPeriod::<Runtime>::get(),
			&mut frame_support::weights::WeightMeter::new(),
		);

		// THEN both counts are kept
		let mut kept: Vec<_> = AuthoredBlocks::<Runtime>::iter().collect();
		kept.sort();
		assert_eq!(kept, vec![(drawn, 1), (undrawn, 1)]);
	});
}

/// `Migration` sets the initial cap `max` at the upgrade to `version`, replaces a cap governance
/// set, and draws again from a stored set, so a chain upgraded after Asset Hub does not wait an
/// era.
pub fn set_max_collators_replaces_governance_cap<Runtime, Migration>(
	max: CollatorDraw,
	version: u32,
	asset_hub: Location,
) where
	Runtime: BasicParachainRuntime + pallet_validator_collators::Config,
	Migration: OnRuntimeUpgrade,
	<Runtime as frame_system::Config>::RuntimeOrigin: From<pallet_xcm::Origin>,
	ValidatorIdOf<Runtime>: From<AccountIdOf<Runtime>>,
	AccountIdOf<Runtime>: From<[u8; 32]>,
{
	let alice = AccountIdOf::<Runtime>::from([1u8; 32]);
	ExtBuilder::<Runtime>::default().build().execute_with(|| {
		// GIVEN a stored set, no stored cap and the previous release
		assert_ok!(ValidatorCollators::<Runtime>::set_validators(
			pallet_xcm::Origin::Xcm(asset_hub).into(),
			1,
			[alice]
				.into_iter()
				.collect::<BTreeSet<_>>()
				.try_into()
				.unwrap_or_else(|_| panic!()),
		));
		PendingRotation::<Runtime>::put(RotationState::Idle);
		set_last_upgrade::<Runtime>(version - 1);
		// WHEN the upgrade runs
		Migration::on_runtime_upgrade();
		// THEN the cap is set and the next rotation draws from the stored set
		assert_eq!(MaxCollators::<Runtime>::get(), max);
		assert_eq!(PendingRotation::<Runtime>::get(), RotationState::AwaitingQueue);
	});

	ExtBuilder::<Runtime>::default().build().execute_with(|| {
		// GIVEN governance already set a cap
		MaxCollators::<Runtime>::put(CollatorDraw::UpTo(3));
		set_last_upgrade::<Runtime>(version - 1);
		// WHEN the upgrade runs
		Migration::on_runtime_upgrade();
		// THEN the initial cap replaces it
		assert_eq!(MaxCollators::<Runtime>::get(), max);

		// WHEN the migrations run a second time, as try-runtime does
		System::<Runtime>::reset_events();
		Migration::on_runtime_upgrade();
		// THEN nothing changes, no event is emitted
		assert_eq!(MaxCollators::<Runtime>::get(), max);
		assert!(System::<Runtime>::events().is_empty());
	});

	ExtBuilder::<Runtime>::default().build().execute_with(|| {
		// GIVEN the upgrade already ran
		set_last_upgrade::<Runtime>(version);
		// WHEN the migration runs again
		Migration::on_runtime_upgrade();
		// THEN nothing changes
		assert!(!MaxCollators::<Runtime>::exists());
	});
}

/// `Migration`, run at the upgrade from the release before `version`, stores no cap, so no
/// validator is drawn.
pub fn upgrade_stores_no_cap<Runtime, Migration>(version: u32)
where
	Runtime: BasicParachainRuntime + pallet_validator_collators::Config,
	Migration: OnRuntimeUpgrade,
{
	ExtBuilder::<Runtime>::default().build().execute_with(|| {
		// GIVEN no stored cap and the previous release
		set_last_upgrade::<Runtime>(version - 1);
		// WHEN the upgrade runs
		Migration::on_runtime_upgrade();
		// THEN no cap is stored and none is drawn
		assert!(!MaxCollators::<Runtime>::exists());
		assert_eq!(MaxCollators::<Runtime>::get(), CollatorDraw::None);
	});
}
