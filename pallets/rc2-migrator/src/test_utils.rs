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
use frame_support::traits::Hooks;
use frame_system::pallet_prelude::BlockNumberFor;
use runtime_parachains::{configuration, dmp};
use scale_info::{TypeDef, TypeInfo};
use sp_runtime::traits::TrailingZeroInput;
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
