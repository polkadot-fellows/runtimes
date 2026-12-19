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

//! `Staking` and `StakingOperator` proxies on the chains validators collate on.

use codec::Decode;
use core::fmt::Debug;
use frame_support::{
	assert_noop, assert_ok,
	traits::{fungible::InspectHold, Get, InstanceFilter},
};
use frame_system::RawOrigin;
use pallet_session::{HoldReason, NextKeys};
use parachains_runtimes_test_utils::{
	AccountIdOf, BalanceOf, BasicParachainRuntime, ExtBuilder, RuntimeCallOf, SessionKeysOf,
	ValidatorIdOf,
};
use sp_keystore::{testing::MemoryKeystore, KeystoreExt};
use sp_runtime::{
	traits::{Saturating, StaticLookup, TrailingZeroInput, Zero},
	DispatchError,
};

/// Every `is_superset` edge must be backed by the call filters, otherwise a proxy can escalate
/// itself by adding a "subset" proxy that allows more calls.
pub fn proxy_superset_relation_matches_call_filters<ProxyType, Call>(
	proxy_types: &[ProxyType],
	calls: &[Call],
) where
	ProxyType: InstanceFilter<Call> + Debug,
	Call: Debug,
{
	for sup in proxy_types {
		for sub in proxy_types.iter().filter(|sub| sup.is_superset(sub)) {
			for call in calls.iter().filter(|call| sub.filter(call)) {
				assert!(
					sup.filter(call),
					"{sup:?} is a superset of {sub:?}, but does not allow {call:?}"
				);
			}
		}
	}
}

/// A validator collating on this chain must call `Session::set_keys` here with its stash. The
/// operator running the collator holds the keys, the stash is often cold or a pure proxy. So the
/// stash's `Staking` proxy adds a `StakingOperator` proxy for the operator, who then rotates the
/// keys alone. Neither proxy may do more than that.
///
/// `generate_keys` returns fresh session keys and the proof that `owner` controls them.
pub fn staking_operator_manages_session_keys<Runtime>(
	staking: <Runtime as pallet_proxy::Config>::ProxyType,
	staking_operator: <Runtime as pallet_proxy::Config>::ProxyType,
	generate_keys: impl Fn(&AccountIdOf<Runtime>) -> (SessionKeysOf<Runtime>, Vec<u8>),
) where
	Runtime: BasicParachainRuntime
		+ pallet_session::Config<Currency = pallet_balances::Pallet<Runtime>>
		+ pallet_proxy::Config<RuntimeCall = RuntimeCallOf<Runtime>>
		+ pallet_utility::Config<RuntimeCall = RuntimeCallOf<Runtime>>,
	<Runtime as pallet_balances::Config>::RuntimeHoldReason: From<HoldReason>,
	RuntimeCallOf<Runtime>: From<pallet_session::Call<Runtime>>
		+ From<pallet_proxy::Call<Runtime>>
		+ From<pallet_utility::Call<Runtime>>
		+ From<pallet_balances::Call<Runtime>>,
	AccountIdOf<Runtime>: From<[u8; 32]>,
	ValidatorIdOf<Runtime>: From<AccountIdOf<Runtime>>,
{
	type Balances<R> = pallet_balances::Pallet<R>;
	type Proxy<R> = pallet_proxy::Pallet<R>;
	type System<R> = frame_system::Pallet<R>;
	type ProxyType<R> = <R as pallet_proxy::Config>::ProxyType;

	let stash: AccountIdOf<Runtime> = [1u8; 32].into();
	let controller: AccountIdOf<Runtime> = [2u8; 32].into();
	let operator: AccountIdOf<Runtime> = [3u8; 32].into();
	let hot_key: AccountIdOf<Runtime> = [4u8; 32].into();
	let key_deposit: BalanceOf<Runtime> = <Runtime as pallet_session::Config>::KeyDeposit::get();
	// Enough for the key deposit, proxy deposits and the existential deposit.
	let funds = key_deposit.saturating_mul(1_000u32.into());

	let mut ext = ExtBuilder::<Runtime>::default()
		.with_balances(vec![
			(stash.clone(), funds),
			(controller.clone(), funds),
			(operator.clone(), funds),
		])
		.build();
	ext.register_extension(KeystoreExt::new(MemoryKeystore::new()));

	ext.execute_with(|| {
		let lookup = |who: &AccountIdOf<Runtime>| {
			<Runtime as frame_system::Config>::Lookup::unlookup(who.clone())
		};
		// `Proxy::proxy` succeeds even when the proxied call fails, so check `ProxyExecuted`.
		let proxy = |delegate: &AccountIdOf<Runtime>,
		             call: RuntimeCallOf<Runtime>,
		             expected: Result<(), DispatchError>| {
			assert_ok!(Proxy::<Runtime>::proxy(
				RawOrigin::Signed(delegate.clone()).into(),
				lookup(&stash),
				None,
				Box::new(call.into()),
			));
			System::<Runtime>::assert_last_event(
				<Runtime as pallet_proxy::Config>::RuntimeEvent::from(
					pallet_proxy::Event::ProxyExecuted { result: expected },
				)
				.into(),
			);
		};
		let add_proxy = |delegate: &AccountIdOf<Runtime>, proxy_type: ProxyType<Runtime>| {
			RuntimeCallOf::<Runtime>::from(pallet_proxy::Call::add_proxy {
				delegate: lookup(delegate),
				proxy_type,
				delay: Zero::zero(),
			})
		};
		let remove_proxy = |delegate: &AccountIdOf<Runtime>, proxy_type: ProxyType<Runtime>| {
			RuntimeCallOf::<Runtime>::from(pallet_proxy::Call::remove_proxy {
				delegate: lookup(delegate),
				proxy_type,
				delay: Zero::zero(),
			})
		};
		let is_proxy = |delegate: &AccountIdOf<Runtime>, proxy_type: &ProxyType<Runtime>| {
			pallet_proxy::Proxies::<Runtime>::get(&stash)
				.0
				.iter()
				.any(|def| &def.delegate == delegate && &def.proxy_type == proxy_type)
		};
		// Fresh keys on every call, returned so a step can check they were registered.
		let new_keys = || {
			let (keys, proof) = generate_keys(&stash);
			let call = RuntimeCallOf::<Runtime>::from(pallet_session::Call::set_keys {
				keys: keys.clone(),
				proof,
			});
			(call, keys)
		};
		let set_keys = || new_keys().0;
		let next_keys = || NextKeys::<Runtime>::get(ValidatorIdOf::<Runtime>::from(stash.clone()));
		let batch_all = |calls: Vec<RuntimeCallOf<Runtime>>| {
			RuntimeCallOf::<Runtime>::from(pallet_utility::Call::batch_all {
				calls: calls.into_iter().map(Into::into).collect(),
			})
		};
		let transfer = || {
			RuntimeCallOf::<Runtime>::from(pallet_balances::Call::transfer_keep_alive {
				dest: lookup(&operator),
				value: 1u32.into(),
			})
		};
		let held_for_keys =
			|| Balances::<Runtime>::balance_on_hold(&HoldReason::Keys.into(), &stash);
		let has_keys =
			|| NextKeys::<Runtime>::contains_key(ValidatorIdOf::<Runtime>::from(stash.clone()));
		let filtered: DispatchError = frame_system::Error::<Runtime>::CallFiltered.into();

		// GIVEN a stash with a `Staking` proxy, the key it uses for staking, and an `Any` proxy
		assert_ok!(Proxy::<Runtime>::add_proxy(
			RawOrigin::Signed(stash.clone()).into(),
			lookup(&controller),
			staking.clone(),
			Zero::zero(),
		));
		let any = ProxyType::<Runtime>::default();
		assert_ok!(Proxy::<Runtime>::add_proxy(
			RawOrigin::Signed(stash.clone()).into(),
			lookup(&hot_key),
			any.clone(),
			Zero::zero(),
		));

		// WHEN the `Staking` proxy adds the operator as `StakingOperator`
		// THEN it succeeds, so a cold stash can delegate key management without signing
		proxy(&controller, add_proxy(&operator, staking_operator.clone()), Ok(()));
		assert!(is_proxy(&operator, &staking_operator));

		// WHEN the `Staking` proxy tries to add a `Staking` or a fully permissioned proxy
		// THEN it is filtered, otherwise it could hand out more than it may delegate
		for proxy_type in [staking.clone(), any.clone()] {
			proxy(&controller, add_proxy(&operator, proxy_type.clone()), Err(filtered));
			assert!(!is_proxy(&operator, &proxy_type));
		}

		// WHEN the `Staking` proxy tries to remove a `Staking` or a fully permissioned proxy
		// THEN it is filtered: it may only manage `StakingOperator` proxies
		proxy(&controller, remove_proxy(&controller, staking.clone()), Err(filtered));
		proxy(&controller, remove_proxy(&hot_key, any.clone()), Err(filtered));
		assert!(is_proxy(&controller, &staking));
		assert!(is_proxy(&hot_key, &any));

		// WHEN the operator sets the stash's keys in a batch, as wallets submit them
		let operator_free = Balances::<Runtime>::free_balance(&operator);
		let (call, keys) = new_keys();
		proxy(&operator, batch_all(vec![call]), Ok(()));
		// THEN the keys are registered for the stash and the stash pays the deposit
		assert_eq!(next_keys(), Some(keys));
		assert_eq!(held_for_keys(), key_deposit);
		assert_eq!(Balances::<Runtime>::free_balance(&operator), operator_free);

		// WHEN the operator rotates the keys directly or in the other batch calls
		// THEN it succeeds without a second deposit
		// `batch` and `force_batch` succeed even when the inner call fails, so check the keys.
		let wrappers: [fn(RuntimeCallOf<Runtime>) -> RuntimeCallOf<Runtime>; 3] = [
			|call| call,
			|call| pallet_utility::Call::<Runtime>::batch { calls: vec![call.into()] }.into(),
			|call| pallet_utility::Call::<Runtime>::force_batch { calls: vec![call.into()] }.into(),
		];
		for wrap in wrappers {
			let (call, keys) = new_keys();
			proxy(&operator, wrap(call), Ok(()));
			assert_eq!(next_keys(), Some(keys));
			assert_eq!(held_for_keys(), key_deposit);
		}

		// WHEN the operator moves the stash's funds, directly or hidden in a batch
		// THEN it is filtered and nothing moves: the operator never controls funds
		let stash_free = Balances::<Runtime>::free_balance(&stash);
		proxy(&operator, transfer(), Err(filtered));
		proxy(&operator, batch_all(vec![set_keys(), transfer()]), Err(filtered));
		assert_eq!(Balances::<Runtime>::free_balance(&stash), stash_free);

		// WHEN the operator tries to add any proxy, even one of its own type, or drop all proxies
		// THEN it is filtered: only the stash side manages proxies
		for proxy_type in [staking_operator.clone(), staking.clone(), any.clone()] {
			proxy(&operator, add_proxy(&controller, proxy_type), Err(filtered));
		}
		proxy(&operator, remove_proxy(&controller, staking.clone()), Err(filtered));
		proxy(&operator, remove_proxy(&operator, staking_operator.clone()), Err(filtered));
		assert!(is_proxy(&controller, &staking));
		proxy(
			&operator,
			RuntimeCallOf::<Runtime>::from(pallet_proxy::Call::remove_proxies {}),
			Err(filtered),
		);

		// WHEN the operator purges the stash's keys
		// THEN they are gone and the deposit is back with the stash
		proxy(&operator, pallet_session::Call::purge_keys {}.into(), Ok(()));
		assert!(!has_keys());
		assert!(held_for_keys().is_zero());

		// WHEN the `Staking` proxy removes the operator
		// THEN the operator loses access to the stash
		proxy(&controller, remove_proxy(&operator, staking_operator.clone()), Ok(()));
		assert!(!is_proxy(&operator, &staking_operator));
		assert_noop!(
			Proxy::<Runtime>::proxy(
				RawOrigin::Signed(operator.clone()).into(),
				lookup(&stash),
				None,
				Box::new(set_keys().into()),
			),
			pallet_proxy::Error::<Runtime>::NotProxy
		);
	});
}

/// `Staking` and `StakingOperator` only manage session keys, and `Staking` also appoints the
/// operator. Any wider filter would hand the operator power over the stash. `extra_denied` lists
/// the chain specific calls neither type may make.
pub fn staking_proxies_stay_narrow<Runtime>(
	staking: <Runtime as pallet_proxy::Config>::ProxyType,
	staking_operator: <Runtime as pallet_proxy::Config>::ProxyType,
	extra_denied: &[RuntimeCallOf<Runtime>],
) where
	Runtime: BasicParachainRuntime
		+ pallet_proxy::Config<RuntimeCall = RuntimeCallOf<Runtime>>
		+ pallet_utility::Config<RuntimeCall = RuntimeCallOf<Runtime>>,
	RuntimeCallOf<Runtime>: From<frame_system::Call<Runtime>>
		+ From<pallet_session::Call<Runtime>>
		+ From<pallet_proxy::Call<Runtime>>
		+ From<pallet_utility::Call<Runtime>>
		+ From<pallet_balances::Call<Runtime>>
		+ From<pallet_collator_selection::Call<Runtime>>,
	AccountIdOf<Runtime>: From<[u8; 32]>,
	BalanceOf<Runtime>: From<u32>,
{
	let who = <Runtime as frame_system::Config>::Lookup::unlookup([0u8; 32].into());
	let set_keys = || -> RuntimeCallOf<Runtime> {
		pallet_session::Call::<Runtime>::set_keys {
			keys: SessionKeysOf::<Runtime>::decode(&mut TrailingZeroInput::zeroes())
				.expect("zeroed session keys decode"),
			proof: vec![],
		}
		.into()
	};
	let allowed: Vec<RuntimeCallOf<Runtime>> = vec![
		set_keys(),
		pallet_session::Call::<Runtime>::purge_keys {}.into(),
		pallet_utility::Call::<Runtime>::batch { calls: vec![] }.into(),
		pallet_utility::Call::<Runtime>::batch_all { calls: vec![] }.into(),
		pallet_utility::Call::<Runtime>::force_batch { calls: vec![] }.into(),
	];
	// `register_as_candidate` reserves a bond from the stash. It is why validators do not get a
	// `Collator` proxy.
	let denied: Vec<RuntimeCallOf<Runtime>> = [
		pallet_collator_selection::Call::<Runtime>::register_as_candidate {}.into(),
		pallet_collator_selection::Call::<Runtime>::leave_intent {}.into(),
		pallet_utility::Call::<Runtime>::as_derivative {
			index: 0,
			call: Box::new(set_keys().into()),
		}
		.into(),
		pallet_proxy::Call::<Runtime>::proxy {
			real: who.clone(),
			force_proxy_type: None,
			call: Box::new(set_keys().into()),
		}
		.into(),
		pallet_balances::Call::<Runtime>::transfer_keep_alive {
			dest: who.clone(),
			value: 1u32.into(),
		}
		.into(),
		frame_system::Call::<Runtime>::remark { remark: vec![] }.into(),
	]
	.into_iter()
	.chain(extra_denied.iter().cloned())
	.collect();
	let operator_only_denied: Vec<RuntimeCallOf<Runtime>> = vec![
		pallet_proxy::Call::<Runtime>::add_proxy {
			delegate: who.clone(),
			proxy_type: staking_operator.clone(),
			delay: Zero::zero(),
		}
		.into(),
		pallet_proxy::Call::<Runtime>::remove_proxy {
			delegate: who,
			proxy_type: staking_operator.clone(),
			delay: Zero::zero(),
		}
		.into(),
	];

	for proxy_type in [&staking, &staking_operator] {
		for call in &allowed {
			assert!(proxy_type.filter(call), "{proxy_type:?} must allow {call:?}");
		}
		for call in &denied {
			assert!(!proxy_type.filter(call), "{proxy_type:?} must not allow {call:?}");
		}
	}
	for call in &operator_only_denied {
		assert!(staking.filter(call), "{staking:?} must allow {call:?}");
		assert!(!staking_operator.filter(call), "{staking_operator:?} must not allow {call:?}");
	}
}
