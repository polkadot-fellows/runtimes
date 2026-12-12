// Copyright (C) Parity Technologies (UK) Ltd.
// SPDX-License-Identifier: Apache-2.0

//! Remove the two named lookups left behind by tasks lost before polkadot-sdk#7790.

use crate::{BlockNumber, Runtime};
use frame_support::{traits::OnRuntimeUpgrade, weights::Weight};
use hex_literal::hex;
use pallet_scheduler::{Agenda, Lookup};

/// Named tasks whose agenda slots were already empty at finalized block 10,313,720.
const STALE_LOOKUPS: [([u8; 32], (BlockNumber, u32)); 2] = [
	(hex!("e492436ec0a0e5c41512d77b22bffad5c121081ad7ac6e51f751b867fc8c3181"), (5_837_435, 0)),
	(hex!("2b3f31ce18f6c674672d779600b06bd41a848e42405a2241bf98c04203b92a6a"), (5_842_897, 0)),
];

fn agenda_slot_is_empty(when: BlockNumber, index: u32) -> bool {
	Agenda::<Runtime>::get(when)
		.get(index as usize)
		.and_then(Option::as_ref)
		.is_none()
}

/// Clears each lookup only if it still points to its original, empty agenda slot.
pub struct RemoveStaleSchedulerLookups;

impl OnRuntimeUpgrade for RemoveStaleSchedulerLookups {
	fn on_runtime_upgrade() -> Weight {
		let mut reads = STALE_LOOKUPS.len() as u64;
		let mut writes = 0;
		for (name, (when, index)) in STALE_LOOKUPS {
			if Lookup::<Runtime>::get(name) != Some((when, index)) {
				continue;
			}
			reads += 1;
			if agenda_slot_is_empty(when, index) {
				Lookup::<Runtime>::remove(name);
				writes += 1;
			}
		}
		<Runtime as frame_system::Config>::DbWeight::get().reads_writes(reads, writes)
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(_: alloc::vec::Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
		for (name, (when, index)) in STALE_LOOKUPS {
			frame_support::ensure!(
				Lookup::<Runtime>::get(name) != Some((when, index)) ||
					!agenda_slot_is_empty(when, index),
				"A known stale Scheduler lookup remains"
			);
		}
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::{RuntimeCall, RuntimeOrigin, Scheduler};
	use frame_support::assert_ok;

	fn schedule(name: [u8; 32], when: BlockNumber) {
		assert_ok!(Scheduler::schedule_named(
			RuntimeOrigin::root(),
			name,
			when,
			None,
			0,
			Box::new(RuntimeCall::System(frame_system::Call::remark { remark: vec![] })),
		));
	}

	#[test]
	fn removes_only_the_stale_lookups() {
		sp_io::TestExternalities::default().execute_with(|| {
			for (name, address) in STALE_LOOKUPS {
				Lookup::<Runtime>::insert(name, address);
			}
			let live = [7; 32];
			schedule(live, 10);
			let agenda = Agenda::<Runtime>::get(10);

			#[cfg(feature = "try-runtime")]
			assert_ok!(RemoveStaleSchedulerLookups::try_on_runtime_upgrade(true));
			#[cfg(not(feature = "try-runtime"))]
			RemoveStaleSchedulerLookups::on_runtime_upgrade();
			RemoveStaleSchedulerLookups::on_runtime_upgrade();

			for (name, _) in STALE_LOOKUPS {
				assert_eq!(Lookup::<Runtime>::get(name), None);
			}
			assert_eq!(Lookup::<Runtime>::get(live), Some((10, 0)));
			assert_eq!(Agenda::<Runtime>::get(10), agenda);
		});
	}

	#[test]
	fn preserves_moved_lookups_and_occupied_slots() {
		sp_io::TestExternalities::default().execute_with(|| {
			let [(moved, _), (occupied, (when, index))] = STALE_LOOKUPS;
			schedule(moved, 10);
			schedule(occupied, when);

			RemoveStaleSchedulerLookups::on_runtime_upgrade();

			assert_eq!(Lookup::<Runtime>::get(moved), Some((10, 0)));
			assert_eq!(Lookup::<Runtime>::get(occupied), Some((when, index)));
		});
	}
}
