// Copyright (C) Polkadot Fellows.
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

//! Helpers for the runtimes' tests.

use crate::{Config, MigrationStage, Pallet, RcMigrationStage};
use alloc::{vec, vec::Vec};
use codec::Decode;
use frame_support::{
	traits::{Get, Hooks},
	BoundedVec,
};
use frame_system::pallet_prelude::BlockNumberFor;
use migrator_types::{
	MaxPortableProxies, PortableAccount, PortableHold, PortableHoldReason, PortableProxy,
	PortableProxyDelegate, PortableProxyType,
};
use runtime_parachains::{configuration, dmp};
use scale_info::{TypeDef, TypeInfo};
use sp_runtime::{traits::TrailingZeroInput, AccountId32};
use xcm::{latest::prelude::*, VersionedXcm};

/// A call of a runtime, by pallet and call name.
pub type CallName = (&'static str, &'static str);

/// Every call of a runtime, decoded from zero bytes, and the names of those whose arguments do not
/// decode from zeros.
pub fn every_call<Call: TypeInfo + Decode>() -> (Vec<(CallName, Call)>, Vec<CallName>) {
	let TypeDef::Variant(pallets) = Call::type_info().type_def else {
		panic!("the runtime call is an enum")
	};
	let (mut calls, mut skipped) = (vec![], vec![]);
	for pallet in pallets.variants {
		let TypeDef::Variant(variants) = pallet.fields[0].ty.type_info().type_def else {
			panic!("a pallet's calls are an enum")
		};
		for variant in variants.variants {
			// The pallet and call indices, then zeros for the arguments.
			match Call::decode(&mut TrailingZeroInput::new(&[pallet.index, variant.index])) {
				Ok(call) => calls.push(((pallet.name, variant.name), call)),
				Err(_) => skipped.push((pallet.name, variant.name)),
			}
		}
	}
	(calls, skipped)
}

/// Let the relay chain queue downward messages for `para`: give messages a size limit, and make
/// the parachain one it can reach.
///
/// The fewer bytes a message may have, the more messages a queue takes. The limit here leaves
/// room for the thousands a test queues without a parachain to take them.
pub fn open_downward_queue<T: Config>(para: u32) {
	configuration::ActiveConfig::<T>::mutate(|config| config.max_downward_message_size = 4_096);
	dmp::Pallet::<T>::make_parachain_reachable(para);
}

/// The messages the relay chain has queued for `para`, oldest first.
pub fn downward_messages<T: Config>(para: u32) -> Vec<Vec<Instruction<()>>> {
	dmp::Pallet::<T>::dmq_contents_do_not_call_in_consensus(para.into())
		.into_iter()
		.map(|message| {
			let message = VersionedXcm::<()>::decode(&mut &message.msg[..]).expect("an XCM");
			let Xcm(instructions) = message.try_into().expect("in a version this chain reads");
			instructions
		})
		.collect()
}

/// The messages of each kind the data stages send, as the relay chain queues them: encoded, for
/// the receiving chain to decode with its own call type.
pub struct StageMessages {
	/// A batch of accounts, for the Coretime chain.
	pub accounts: Vec<u8>,
	/// A batch of proxy sets, for the Coretime chain.
	pub proxies: Vec<u8>,
	/// A batch of balances, for Asset Hub.
	pub balances: Vec<u8>,
	/// An asset trap, for Asset Hub.
	pub trap: Vec<u8>,
}

/// Send a message of each kind the data stages send, as they do, and return them. Each batch is
/// of `items` items, or of as many as a message takes if `None`. Every item is the heaviest the
/// wire carries: an account with every hold, a full proxy set.
///
/// For the tests that weigh what the relay chain sends the way the receiving chain does. Sets
/// the downward message size limit of the live networks.
pub fn largest_stage_messages<T: Config>(items: Option<u32>) -> StageMessages {
	let (ct, ah) = (T::CtParaId::get(), T::AhParaId::get());
	configuration::ActiveConfig::<T>::mutate(|config| config.max_downward_message_size = 51_200);
	dmp::Pallet::<T>::make_parachain_reachable(ct);
	dmp::Pallet::<T>::make_parachain_reachable(ah);
	let items = items.unwrap_or_else(Pallet::<T>::max_items_per_xcm);
	let who = |i: u32| AccountId32::new([i as u8; 32]);

	let holds = [
		PortableHoldReason::RegistrarDeposit,
		PortableHoldReason::HrmpDeposit,
		PortableHoldReason::ProxyDeposit,
		PortableHoldReason::UnattributedReserve,
	]
	.map(|reason| PortableHold { reason, amount: u128::MAX });
	let accounts = (0..items)
		.map(|i| PortableAccount {
			who: who(i),
			free: u128::MAX,
			holds: BoundedVec::truncate_from(holds.to_vec()),
		})
		.collect();
	Pallet::<T>::send_accounts(accounts).expect("a batch of accounts is sent");

	let delegates: Vec<_> = (0..<MaxPortableProxies as Get<u32>>::get())
		.map(|i| PortableProxyDelegate {
			delegate: who(i),
			proxy_type: PortableProxyType::Any,
			delay: u32::MAX,
		})
		.collect();
	let proxies = (0..items)
		.map(|i| PortableProxy {
			delegator: who(i),
			delegates: BoundedVec::truncate_from(delegates.clone()),
		})
		.collect();
	Pallet::<T>::send_proxies(proxies).expect("a batch of proxy sets is sent");

	let balances = (0..items).map(|i| (who(i), u128::MAX / u128::from(items.max(1)))).collect();
	Pallet::<T>::send_teleport(balances).expect("a batch of balances is sent");

	let claimer = Location::new(
		1,
		[Parachain(u32::MAX), Junction::AccountId32 { network: None, id: [1; 32] }],
	);
	Pallet::<T>::send_trap_on_ah(claimer, u128::MAX).expect("an asset trap is sent");

	let queued = |para: u32| -> Vec<Vec<u8>> {
		dmp::Pallet::<T>::dmq_contents_do_not_call_in_consensus(para.into())
			.into_iter()
			.map(|message| message.msg)
			.collect()
	};
	let [accounts, proxies] = queued(ct).try_into().expect("two messages for the Coretime chain");
	let [balances, trap] = queued(ah).try_into().expect("two messages for Asset Hub");
	StageMessages { accounts, proxies, balances, trap }
}

/// Run the asset trap stage from its start until the machine leaves it.
pub fn run_asset_trap_stage<T: Config>() {
	RcMigrationStage::<T>::put(MigrationStage::MoveAssetTraps { next: 0 });
	let mut block = 0u32;
	while let MigrationStage::MoveAssetTraps { .. } = RcMigrationStage::<T>::get() {
		block += 1;
		assert!(block < 1_000, "the asset trap stage does not end");
		<Pallet<T> as Hooks<BlockNumberFor<T>>>::on_initialize(block.into());
	}
}
