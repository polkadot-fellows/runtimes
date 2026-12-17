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

//! Generic test cases shared by the system-parachain runtime tests.

pub mod staking_proxies;
pub mod validator_collators;

use codec::Decode;
use frame_support::{
	assert_noop, assert_ok,
	traits::{
		fungible::{Balanced, Credit, Inspect, InspectHold, Mutate},
		tokens::Preservation,
		Get, Hooks, OnRuntimeUpgrade, OnUnbalanced,
	},
	weights::Weight,
};
use frame_system::RawOrigin;
use pallet_session::{HoldReason, NextKeys};
use parachains_runtimes_test_utils::{
	AccountIdOf, BalanceOf, BasicParachainRuntime, ExtBuilder, SessionKeysOf, ValidatorIdOf,
};
use sp_keystore::{testing::MemoryKeystore, KeystoreExt};
use sp_runtime::{
	traits::{BlockNumberProvider, Dispatchable, TrailingZeroInput, Zero},
	DispatchError, TokenError,
};

/// Checks the lifecycle of the `pallet_session` key deposit.
///
/// Registering keys must lock storage cost from the caller, so that anyone can call `set_keys`
/// without it becoming free storage. Registrations made before the deposit existed (e.g. genesis
/// collators) hold nothing and must keep working.
///
/// `generate_keys` returns fresh session keys and the proof that `owner` controls them.
pub fn session_key_deposit_works<Runtime>(
	generate_keys: impl Fn(&AccountIdOf<Runtime>) -> (SessionKeysOf<Runtime>, Vec<u8>),
) where
	Runtime:
		BasicParachainRuntime + pallet_session::Config<Currency = pallet_balances::Pallet<Runtime>>,
	<Runtime as pallet_balances::Config>::RuntimeHoldReason: From<HoldReason>,
	<Runtime as frame_system::Config>::RuntimeCall: From<pallet_session::Call<Runtime>>,
	AccountIdOf<Runtime>: From<[u8; 32]>,
	ValidatorIdOf<Runtime>: From<AccountIdOf<Runtime>>,
{
	type Balances<R> = pallet_balances::Pallet<R>;
	type System<R> = frame_system::Pallet<R>;

	let deposit: BalanceOf<Runtime> = <Runtime as pallet_session::Config>::KeyDeposit::get();
	let ed = <Balances<Runtime> as Inspect<_>>::minimum_balance();
	assert!(!deposit.is_zero(), "`set_keys` must not be deposit-free");

	let genesis_collator: AccountIdOf<Runtime> = [1u8; 32].into();
	let alice: AccountIdOf<Runtime> = [2u8; 32].into();
	let bob: AccountIdOf<Runtime> = [3u8; 32].into();
	// Genesis keys are not checked for ownership, so any bytes will do.
	let genesis_keys = SessionKeysOf::<Runtime>::decode(&mut TrailingZeroInput::new(&[1u8; 32]))
		.expect("keys decode from zero-padded input");

	let mut ext = ExtBuilder::<Runtime>::default()
		.with_balances(vec![
			(genesis_collator.clone(), ed + deposit),
			(alice.clone(), ed + deposit),
			(bob.clone(), ed + deposit - 1u32.into()),
		])
		.with_collators(vec![genesis_collator.clone()])
		.with_session_keys(vec![(
			genesis_collator.clone(),
			genesis_collator.clone().into(),
			genesis_keys,
		)])
		.build();
	ext.register_extension(KeystoreExt::new(MemoryKeystore::new()));

	ext.execute_with(|| {
		let held = |who: &AccountIdOf<Runtime>| {
			Balances::<Runtime>::balance_on_hold(&HoldReason::Keys.into(), who)
		};
		let free = |who: &AccountIdOf<Runtime>| Balances::<Runtime>::balance(who);
		let has_keys = |who: &AccountIdOf<Runtime>| {
			NextKeys::<Runtime>::contains_key(ValidatorIdOf::<Runtime>::from(who.clone()))
		};
		let dispatch = |who: &AccountIdOf<Runtime>, call: pallet_session::Call<Runtime>| {
			<Runtime as frame_system::Config>::RuntimeCall::from(call)
				.dispatch(RawOrigin::Signed(who.clone()).into())
				.map(|_| ())
				.map_err(|e| e.error)
		};
		let set_keys = |who: &AccountIdOf<Runtime>| -> Result<(), DispatchError> {
			let (keys, proof) = generate_keys(who);
			dispatch(who, pallet_session::Call::set_keys { keys, proof })
		};
		let purge_keys =
			|who: &AccountIdOf<Runtime>| dispatch(who, pallet_session::Call::purge_keys {});

		// GIVEN an account with exactly ED + deposit free and no keys
		let consumers = System::<Runtime>::consumers(&alice);
		// WHEN it registers keys for the first time
		assert_ok!(set_keys(&alice));
		// THEN exactly the deposit is held, leaving the account at ED
		assert!(has_keys(&alice));
		assert_eq!(held(&alice), deposit);
		assert_eq!(free(&alice), ed);

		// WHEN it rotates its keys
		assert_ok!(set_keys(&alice));
		// THEN nothing more is charged: the storage footprint does not grow
		assert_eq!(held(&alice), deposit);
		assert_eq!(free(&alice), ed);

		// WHEN it purges its keys
		assert_ok!(purge_keys(&alice));
		// THEN the full deposit is returned and no reference is leaked
		assert!(!has_keys(&alice));
		assert!(held(&alice).is_zero());
		assert_eq!(free(&alice), ed + deposit);
		assert_eq!(System::<Runtime>::consumers(&alice), consumers);

		// GIVEN an account one unit short of ED + deposit
		// WHEN it registers keys
		// THEN it fails and writes nothing, since the deposit must not reap the account
		assert_noop!(set_keys(&bob), TokenError::FundsUnavailable);

		// GIVEN a collator whose keys were set at genesis, without a deposit
		let consumers = System::<Runtime>::consumers(&genesis_collator);
		assert!(has_keys(&genesis_collator));
		assert!(held(&genesis_collator).is_zero());
		// WHEN it rotates its keys
		assert_ok!(set_keys(&genesis_collator));
		// THEN no deposit is taken, so existing collators keep working unchanged
		assert!(held(&genesis_collator).is_zero());
		assert_eq!(free(&genesis_collator), ed + deposit);
		assert_eq!(System::<Runtime>::consumers(&genesis_collator), consumers);
		// WHEN it purges its keys
		assert_ok!(purge_keys(&genesis_collator));
		// THEN it succeeds and releases the genesis consumer reference
		assert!(!has_keys(&genesis_collator));
		assert_eq!(free(&genesis_collator), ed + deposit);
		assert_eq!(System::<Runtime>::consumers(&genesis_collator), consumers - 1);
	});
}

/// The validators of [`purge_stale_session_keys_works`]: the invulnerable and the candidate, which
/// are collators too, one more with keys and one without.
pub struct TestValidators;

impl<AccountId: From<[u8; 32]> + Ord>
	system_parachains_common::session_keys::ValidatorAccounts<AccountId> for TestValidators
{
	fn validator_accounts() -> (std::collections::BTreeSet<AccountId>, Weight) {
		(
			[[1u8; 32], [2u8; 32], [3u8; 32], [6u8; 32]]
				.into_iter()
				.map(Into::into)
				.collect(),
			Weight::zero(),
		)
	}
}

/// Checks the one-shot purge of stale session keys.
///
/// Collators keep their keys, including those that are validators too. Every other account loses
/// them, with the deposit released and the consumer reference dropped, including keys whose account
/// or consumer reference is already gone. Past `MaxEntries` accounts with keys, only the validators
/// lose them. It runs only on the upgrade from a spec below `SHIPS_IN_SPEC`, so keys registered
/// after it stay.
///
/// `generate_keys` returns fresh session keys and the proof that `owner` controls them.
pub fn purge_stale_session_keys_works<Runtime>(
	generate_keys: impl Fn(&AccountIdOf<Runtime>) -> (SessionKeysOf<Runtime>, Vec<u8>),
) where
	Runtime: BasicParachainRuntime
		+ pallet_session::Config<
			Currency = pallet_balances::Pallet<Runtime>,
			ValidatorId = AccountIdOf<Runtime>,
		>,
	<Runtime as pallet_balances::Config>::RuntimeHoldReason: From<HoldReason>,
	<Runtime as frame_system::Config>::RuntimeCall: From<pallet_session::Call<Runtime>>,
	AccountIdOf<Runtime>: From<[u8; 32]>,
{
	use frame_support::traits::{ConstU32, OnRuntimeUpgrade};
	use pallet_session::KeyOwner;
	use sp_runtime::traits::OpaqueKeys;
	use system_parachains_common::session_keys::PurgeStaleSessionKeys;

	type Balances<R> = pallet_balances::Pallet<R>;
	type System<R> = frame_system::Pallet<R>;
	const SHIPS_IN_SPEC: u32 = 2_008_000;
	// Five accounts have keys below: all of them are read with room to spare, or not.
	type Purge<R> = PurgeStaleSessionKeys<R, ConstU32<SHIPS_IN_SPEC>, TestValidators, ConstU32<5>>;
	type PurgeOverCap<R> =
		PurgeStaleSessionKeys<R, ConstU32<SHIPS_IN_SPEC>, TestValidators, ConstU32<4>>;

	let deposit: BalanceOf<Runtime> = <Runtime as pallet_session::Config>::KeyDeposit::get();
	let ed = <Balances<Runtime> as Inspect<_>>::minimum_balance();
	let funds = ed + deposit + deposit;

	let invulnerable: AccountIdOf<Runtime> = [1u8; 32].into();
	let candidate: AccountIdOf<Runtime> = [2u8; 32].into();
	let validator: AccountIdOf<Runtime> = [3u8; 32].into();
	let reaped: AccountIdOf<Runtime> = [4u8; 32].into();
	let no_consumer: AccountIdOf<Runtime> = [5u8; 32].into();
	// Keys written to storage directly: genesis keys and the lost bookkeeping of old keys.
	let raw_keys = |seed: u8| {
		SessionKeysOf::<Runtime>::decode(&mut TrailingZeroInput::new(&[seed; 32]))
			.expect("keys decode from zero-padded input")
	};
	let insert_raw_keys = |who: &AccountIdOf<Runtime>, keys: SessionKeysOf<Runtime>| {
		for id in SessionKeysOf::<Runtime>::key_ids() {
			KeyOwner::<Runtime>::insert((*id, keys.get_raw(*id).to_vec()), who.clone());
		}
		NextKeys::<Runtime>::insert(who, keys);
	};
	let new_ext = || {
		let mut ext = ExtBuilder::<Runtime>::default()
			.with_balances(vec![
				(invulnerable.clone(), funds),
				(candidate.clone(), funds),
				(validator.clone(), funds),
				(no_consumer.clone(), funds),
			])
			.with_collators(vec![invulnerable.clone()])
			.with_session_keys(vec![(invulnerable.clone(), invulnerable.clone(), raw_keys(1))])
			.build();
		ext.register_extension(KeystoreExt::new(MemoryKeystore::new()));
		ext
	};

	let held = |who: &AccountIdOf<Runtime>| {
		Balances::<Runtime>::balance_on_hold(&HoldReason::Keys.into(), who)
	};
	let has_keys = |who: &AccountIdOf<Runtime>| NextKeys::<Runtime>::contains_key(who);
	let owns_a_key =
		|who: &AccountIdOf<Runtime>| KeyOwner::<Runtime>::iter_values().any(|o| &o == who);
	let set_keys = |who: &AccountIdOf<Runtime>| {
		let (keys, proof) = generate_keys(who);
		assert_ok!(<Runtime as frame_system::Config>::RuntimeCall::from(
			pallet_session::Call::set_keys { keys, proof }
		)
		.dispatch(RawOrigin::Signed(who.clone()).into())
		.map(|_| ())
		.map_err(|e| e.error));
	};
	let last_upgrade = |spec: u32| {
		frame_system::LastRuntimeUpgrade::<Runtime>::put(frame_system::LastRuntimeUpgradeInfo {
			spec_version: spec.into(),
			spec_name: "test".into(),
		});
	};
	// GIVEN an invulnerable with genesis keys and a candidate with keys, both also validators
	// AND a validator that set keys with an extrinsic: deposit held, consumers taken by the keys
	// and by the hold
	// AND keys whose account was reaped, and keys that lost their consumer reference
	let set_up = || {
		set_keys(&candidate);
		pallet_collator_selection::CandidateList::<Runtime>::put(
			frame_support::BoundedVec::truncate_from(vec![
				pallet_collator_selection::CandidateInfo {
					who: candidate.clone(),
					deposit: Zero::zero(),
				},
			]),
		);
		let validator_consumers = System::<Runtime>::consumers(&validator);
		set_keys(&validator);
		assert_eq!(held(&validator), deposit);
		assert!(System::<Runtime>::consumers(&validator) > validator_consumers);
		insert_raw_keys(&reaped, raw_keys(4));
		insert_raw_keys(&no_consumer, raw_keys(5));
		assert!(!frame_system::Account::<Runtime>::contains_key(&reaped));
		assert_eq!(System::<Runtime>::consumers(&no_consumer), 0);
		assert_eq!(NextKeys::<Runtime>::iter_keys().count(), 5);
		validator_consumers
	};
	let assert_validator_purged = |validator_consumers| {
		assert!(!has_keys(&validator) && !owns_a_key(&validator));
		assert!(held(&validator).is_zero());
		assert_eq!(Balances::<Runtime>::balance(&validator), funds);
		assert_eq!(System::<Runtime>::consumers(&validator), validator_consumers);
	};

	new_ext().execute_with(|| {
		let validator_consumers = set_up();
		let (invulnerable_keys, candidate_keys) =
			(NextKeys::<Runtime>::get(&invulnerable), NextKeys::<Runtime>::get(&candidate));
		let issuance = Balances::<Runtime>::total_issuance();

		// WHEN the chain upgrades from the spec before the one that ships the purge
		last_upgrade(SHIPS_IN_SPEC - 1);
		let weight = Purge::<Runtime>::on_runtime_upgrade();

		// THEN the collators keep their keys, unchanged, though they are validators too
		assert_eq!(NextKeys::<Runtime>::get(&invulnerable), invulnerable_keys);
		assert_eq!(NextKeys::<Runtime>::get(&candidate), candidate_keys);
		assert!(owns_a_key(&invulnerable) && owns_a_key(&candidate));
		assert_eq!(held(&candidate), deposit);
		// AND the validator loses its keys, gets its deposit back and its consumers released
		assert_validator_purged(validator_consumers);
		// AND the keys with lost bookkeeping go too, without creating an account or underflowing
		assert!(!has_keys(&reaped) && !owns_a_key(&reaped));
		assert!(!frame_system::Account::<Runtime>::contains_key(&reaped));
		assert!(!has_keys(&no_consumer) && !owns_a_key(&no_consumer));
		assert_eq!(System::<Runtime>::consumers(&no_consumer), 0);
		// AND no balance is created or destroyed, and the weight accounts for the work
		assert_eq!(Balances::<Runtime>::total_issuance(), issuance);
		assert!(weight.ref_time() > 0 && weight.proof_size() > 0);

		// GIVEN the validator registers again after the upgrade
		set_keys(&validator);
		// WHEN a later upgrade still carries the migration
		last_upgrade(SHIPS_IN_SPEC);
		Purge::<Runtime>::on_runtime_upgrade();
		// THEN it does nothing: keys registered after the purge stay
		assert!(has_keys(&validator));
		assert_eq!(held(&validator), deposit);
	});

	new_ext().execute_with(|| {
		let validator_consumers = set_up();
		let (invulnerable_keys, candidate_keys) =
			(NextKeys::<Runtime>::get(&invulnerable), NextKeys::<Runtime>::get(&candidate));

		// WHEN more accounts have keys than the purge reads
		last_upgrade(SHIPS_IN_SPEC - 1);
		PurgeOverCap::<Runtime>::on_runtime_upgrade();

		// THEN the validator still loses its keys
		assert_validator_purged(validator_consumers);
		// AND the collators keep theirs, though they are validators too
		assert_eq!(NextKeys::<Runtime>::get(&invulnerable), invulnerable_keys);
		assert_eq!(NextKeys::<Runtime>::get(&candidate), candidate_keys);
		assert_eq!(held(&candidate), deposit);
		// AND the accounts that are not validators keep theirs too
		for who in [&invulnerable, &candidate, &reaped, &no_consumer] {
			assert!(has_keys(who) && owns_a_key(who));
		}
	});
}

/// Dust accumulates for the forward to Asset Hub instead of being burned here, where the burn would
/// not show in the network total that Asset Hub tracks.
pub fn dust_accumulates_instead_of_being_burned<Runtime>()
where
	Runtime: pallet_balances::Config + pallet_accumulate_and_forward::Config,
	AccountIdOf<Runtime>: From<[u8; 32]>,
{
	type Balances<Runtime> = pallet_balances::Pallet<Runtime>;

	// GIVEN a funded accumulation account and an account holding exactly the ED
	let ed = <Runtime as pallet_balances::Config>::ExistentialDeposit::get();
	let accumulation_account =
		pallet_accumulate_and_forward::Pallet::<Runtime>::accumulation_account();
	assert_ok!(Balances::<Runtime>::mint_into(&accumulation_account, ed));
	let alice = AccountIdOf::<Runtime>::from([1u8; 32]);
	let bob = AccountIdOf::<Runtime>::from([2u8; 32]);
	assert_ok!(Balances::<Runtime>::mint_into(&alice, ed));
	assert_ok!(Balances::<Runtime>::mint_into(&bob, ed));
	let issuance_before = Balances::<Runtime>::total_issuance();
	let accumulated_before = Balances::<Runtime>::balance(&accumulation_account);

	// WHEN Alice is reaped, leaving dust behind
	let dust = ed / 2u32.into();
	assert_ok!(<Balances<Runtime> as Mutate<_>>::transfer(
		&alice,
		&bob,
		ed - dust,
		Preservation::Expendable,
	));

	// THEN the dust reaches the accumulation account and nothing is burned
	assert_eq!(Balances::<Runtime>::balance(&alice), Zero::zero());
	assert_eq!(Balances::<Runtime>::balance(&accumulation_account), accumulated_before + dust);
	assert_eq!(Balances::<Runtime>::total_issuance(), issuance_before, "the dust is not burned");
}

/// The forward period is one hour of relay chain blocks, whatever the local block number is.
pub fn forward_period_counts_relay_blocks<Runtime>(relay_hour: u32)
where
	Runtime: pallet_accumulate_and_forward::Config + cumulus_pallet_parachain_system::Config,
	<Runtime as pallet_accumulate_and_forward::Config>::BlockNumberProvider:
		BlockNumberProvider<BlockNumber = u32>,
	<Runtime as pallet_accumulate_and_forward::Config>::Currency: Mutate<AccountIdOf<Runtime>>,
{
	use cumulus_pallet_parachain_system::RelaychainDataProvider;
	use pallet_accumulate_and_forward::{Config, LastForwardBlock, Pallet};

	// GIVEN a funded accumulation account, local block 1 and relay block 1000
	assert_ok!(<Runtime as Config>::Currency::mint_into(
		&Pallet::<Runtime>::accumulation_account(),
		<Runtime as Config>::Currency::minimum_balance() +
			<Runtime as Config>::MinTransferAmount::get(),
	));
	frame_system::Pallet::<Runtime>::set_block_number(1u32.into());
	RelaychainDataProvider::<Runtime>::set_block_number(1000);

	// WHEN `on_idle` runs
	Pallet::<Runtime>::on_idle(1u32.into(), Weight::MAX);

	// THEN the forward attempt is recorded at the relay block
	assert_eq!(LastForwardBlock::<Runtime>::get(), Some(1000));
	// AND the period is one hour of relay chain blocks
	assert_eq!(<Runtime as Config>::TransferPeriod::get(), relay_hour);
}

/// `Drain` moves everything above the ED from each of `sources` to the accumulation account, burns
/// nothing, and does nothing on a second run.
pub fn legacy_treasuries_drain_to_the_accumulation_account<Runtime, Drain>(
	sources: Vec<AccountIdOf<Runtime>>,
) where
	Runtime: pallet_balances::Config + pallet_accumulate_and_forward::Config,
	Drain: OnRuntimeUpgrade,
{
	type Balances<Runtime> = pallet_balances::Pallet<Runtime>;

	// GIVEN distinct sources each holding the ED plus a balance, and a funded accumulation account
	let mut distinct = sources.clone();
	distinct.sort();
	distinct.dedup();
	assert_eq!(distinct.len(), sources.len(), "every source is a distinct account");
	let ed = <Runtime as pallet_balances::Config>::ExistentialDeposit::get();
	let balance = ed * 1_000u32.into();
	let accumulation_account =
		pallet_accumulate_and_forward::Pallet::<Runtime>::accumulation_account();
	assert_ok!(Balances::<Runtime>::mint_into(&accumulation_account, ed));
	for source in &sources {
		assert_ok!(Balances::<Runtime>::mint_into(source, ed + balance));
	}
	let issuance_before = Balances::<Runtime>::total_issuance();
	let accumulated_before = Balances::<Runtime>::balance(&accumulation_account);
	let drained = balance * (sources.len() as u32).into();

	// WHEN the migration runs
	Drain::on_runtime_upgrade();

	// THEN each source keeps only the ED, the rest accumulates and nothing is burned
	for source in &sources {
		assert_eq!(Balances::<Runtime>::balance(source), ed);
	}
	assert_eq!(Balances::<Runtime>::balance(&accumulation_account), accumulated_before + drained);
	assert_eq!(Balances::<Runtime>::total_issuance(), issuance_before);

	// WHEN it runs again
	Drain::on_runtime_upgrade();

	// THEN nothing moves
	assert_eq!(Balances::<Runtime>::balance(&accumulation_account), accumulated_before + drained);
}

/// `Handler`, which takes transaction fees, sends fees to the accumulation account and tips to the
/// collators' `staking_pot`.
pub fn fees_accumulate_and_tips_go_to_collators<Runtime, Handler>(staking_pot: AccountIdOf<Runtime>)
where
	Runtime: pallet_balances::Config + pallet_accumulate_and_forward::Config,
	Handler: OnUnbalanced<Credit<AccountIdOf<Runtime>, pallet_balances::Pallet<Runtime>>>,
{
	type Balances<Runtime> = pallet_balances::Pallet<Runtime>;

	// GIVEN a funded accumulation account and staking pot
	let ed = <Runtime as pallet_balances::Config>::ExistentialDeposit::get();
	let accumulation_account =
		pallet_accumulate_and_forward::Pallet::<Runtime>::accumulation_account();
	assert_ok!(Balances::<Runtime>::mint_into(&accumulation_account, ed));
	assert_ok!(Balances::<Runtime>::mint_into(&staking_pot, ed));
	let issuance_before = Balances::<Runtime>::total_issuance();
	let accumulated_before = Balances::<Runtime>::balance(&accumulation_account);
	let pot_before = Balances::<Runtime>::balance(&staking_pot);
	let (fee, tip) = (ed * 100u32.into(), ed * 10u32.into());

	// WHEN a fee and a tip are paid
	Handler::on_unbalanceds(
		[Balances::<Runtime>::issue(fee), Balances::<Runtime>::issue(tip)].into_iter(),
	);

	// THEN the fee accumulates for the DAP and the tip goes to the collators
	assert_eq!(Balances::<Runtime>::balance(&accumulation_account), accumulated_before + fee);
	assert_eq!(Balances::<Runtime>::balance(&staking_pot), pot_before + tip);
	assert_eq!(Balances::<Runtime>::total_issuance(), issuance_before + fee + tip);
}

/// The XCM trader of `XcmConfig` sends execution fees to the accumulation account. Drives it like
/// the executor: buys weight with the quoted fee, then drops it.
pub fn xcm_execution_fees_go_to_the_accumulation_account<Runtime, XcmConfig>(
	fee_asset: xcm::latest::Location,
) where
	Runtime: pallet_balances::Config<Balance = u128> + pallet_accumulate_and_forward::Config,
	XcmConfig: xcm_executor::Config,
{
	use xcm::latest::{AssetId, Fungibility, XcmContext};
	use xcm_executor::{traits::WeightTrader, AssetsInHolding};
	type Balances<Runtime> = pallet_balances::Pallet<Runtime>;

	// GIVEN a funded accumulation account
	let ed = <Runtime as pallet_balances::Config>::ExistentialDeposit::get();
	let accumulation_account =
		pallet_accumulate_and_forward::Pallet::<Runtime>::accumulation_account();
	assert_ok!(Balances::<Runtime>::mint_into(&accumulation_account, ed));
	let issuance_before = Balances::<Runtime>::total_issuance();
	let accumulated_before = Balances::<Runtime>::balance(&accumulation_account);

	// AND the fee the trader charges for some weight
	let weight = Weight::from_parts(1_000_000_000, 64 * 1024);
	let context = XcmContext::with_message_id([0; 32]);
	let mut trader = <XcmConfig as xcm_executor::Config>::Trader::new();
	let quote = trader
		.quote_weight(weight, AssetId(fee_asset.clone()), &context)
		.expect("the trader prices weight in the native asset");
	let Fungibility::Fungible(fee) = quote.fun else { panic!("the fee is fungible") };
	assert!(fee > 0, "weight is not free");

	// WHEN the weight is bought with exactly that fee and the trader is dropped
	let payment = AssetsInHolding::new_from_fungible_credit(
		AssetId(fee_asset),
		Box::new(Balances::<Runtime>::issue(fee)),
	);
	let unused = trader.buy_weight(weight, payment, &context).expect("the fee covers the weight");
	assert!(unused.is_empty(), "the whole fee is spent");
	drop(trader);

	// THEN the fee accumulates for the DAP instead of being burned
	assert_eq!(Balances::<Runtime>::balance(&accumulation_account), accumulated_before + fee);
	assert_eq!(
		Balances::<Runtime>::total_issuance(),
		issuance_before + fee,
		"the fee is not burned"
	);
}
