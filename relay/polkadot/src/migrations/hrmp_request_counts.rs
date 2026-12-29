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
// along with Polkadot.  If not, see <http://www.gnu.org/licenses/>.

//! Recount the HRMP senders whose counters kept requests to offboarded recipients.

use crate::{
	parachains_hrmp::{HrmpOpenChannelRequestCount, HrmpOpenChannelRequests},
	Runtime,
};
use frame_support::{traits::OnRuntimeUpgrade, weights::Weight};
use polkadot_primitives::Id as ParaId;

const SENDERS: [ParaId; 4] =
	[ParaId::new(2000), ParaId::new(2008), ParaId::new(2025), ParaId::new(2092)];

// Polkadot had 52 pending requests at block 34,270,960. Bound the upgrade work and leave
// all counters untouched if the map has grown past the limit.
const MAX_REQUESTS: usize = 512;

fn recount() -> Option<([u32; SENDERS.len()], u64)> {
	let mut counts = [0; SENDERS.len()];
	let mut reads = 1; // The final next_key call that ends the iteration.
	for (i, channel) in HrmpOpenChannelRequests::<Runtime>::iter_keys().enumerate() {
		if i == MAX_REQUESTS {
			return None;
		}
		reads += 1;
		if let Some(index) = SENDERS.iter().position(|sender| *sender == channel.sender) {
			counts[index] += 1;
		}
	}
	Some((counts, reads))
}

/// Rebuild the four affected counters from the requests present at the upgrade block.
pub struct RepairHrmpRequestCounts;

impl OnRuntimeUpgrade for RepairHrmpRequestCounts {
	fn on_runtime_upgrade() -> Weight {
		let db_weight = <Runtime as frame_system::Config>::DbWeight::get();
		let Some((counts, mut reads)) = recount() else {
			log::error!(target: "runtime::polkadot::migrations", "Skipping HRMP counter repair: more than {MAX_REQUESTS} pending requests");
			return db_weight.reads(MAX_REQUESTS as u64 + 1);
		};
		let mut writes = 0;
		for (sender, count) in SENDERS.into_iter().zip(counts) {
			reads += 1;
			if HrmpOpenChannelRequestCount::<Runtime>::get(sender) == count {
				continue;
			}
			if count == 0 {
				HrmpOpenChannelRequestCount::<Runtime>::remove(sender);
			} else {
				HrmpOpenChannelRequestCount::<Runtime>::insert(sender, count);
			}
			writes += 1;
		}
		db_weight.reads_writes(reads, writes)
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(_: alloc::vec::Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
		let (counts, _) = recount().ok_or("HRMP pending requests exceed the repair scan limit")?;
		frame_support::ensure!(
			SENDERS
				.into_iter()
				.zip(counts)
				.all(|(sender, count)| HrmpOpenChannelRequestCount::<Runtime>::get(sender) == count),
			"HRMP pending request counters do not match the request map"
		);
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::parachains_hrmp::HrmpOpenChannelRequest;
	use codec::Encode;
	use polkadot_primitives::HrmpChannelId;

	fn insert_request(sender: ParaId, recipient: u32, confirmed: bool) {
		HrmpOpenChannelRequests::<Runtime>::insert(
			HrmpChannelId { sender, recipient: recipient.into() },
			HrmpOpenChannelRequest {
				confirmed,
				_age: 0,
				sender_deposit: 1,
				max_message_size: 1,
				max_capacity: 1,
				max_total_size: 1,
			},
		);
	}

	#[test]
	fn recounts_current_requests_and_leaves_other_senders_alone() {
		sp_io::TestExternalities::default().execute_with(|| {
			let [overstated, missing, zero, correct] = SENDERS;
			let unrelated = ParaId::new(2101);
			insert_request(overstated, 1000, false);
			insert_request(overstated, 1001, true);
			insert_request(missing, 1000, false);
			insert_request(correct, 1000, false);
			insert_request(unrelated, 1000, false);
			HrmpOpenChannelRequestCount::<Runtime>::insert(overstated, 3);
			HrmpOpenChannelRequestCount::<Runtime>::insert(zero, 1);
			HrmpOpenChannelRequestCount::<Runtime>::insert(correct, 1);
			HrmpOpenChannelRequestCount::<Runtime>::insert(unrelated, 2);
			let requests = || {
				HrmpOpenChannelRequests::<Runtime>::iter()
					.map(|(id, request)| (id, request.encode()))
					.collect::<Vec<_>>()
			};
			let before = requests();

			#[cfg(feature = "try-runtime")]
			frame_support::assert_ok!(RepairHrmpRequestCounts::try_on_runtime_upgrade(true));
			#[cfg(not(feature = "try-runtime"))]
			RepairHrmpRequestCounts::on_runtime_upgrade();
			RepairHrmpRequestCounts::on_runtime_upgrade();

			assert_eq!(HrmpOpenChannelRequestCount::<Runtime>::get(overstated), 2);
			assert_eq!(HrmpOpenChannelRequestCount::<Runtime>::get(missing), 1);
			assert!(!HrmpOpenChannelRequestCount::<Runtime>::contains_key(zero));
			assert_eq!(HrmpOpenChannelRequestCount::<Runtime>::get(correct), 1);
			assert_eq!(HrmpOpenChannelRequestCount::<Runtime>::get(unrelated), 2);
			assert_eq!(requests(), before);
		});
	}

	#[test]
	fn does_not_write_partial_counts_above_the_scan_limit() {
		sp_io::TestExternalities::default().execute_with(|| {
			let sender = SENDERS[0];
			for i in 0..MAX_REQUESTS as u32 {
				insert_request(ParaId::new(3000 + i), 4000 + i, false);
			}
			HrmpOpenChannelRequestCount::<Runtime>::insert(sender, 1);
			RepairHrmpRequestCounts::on_runtime_upgrade();
			assert!(!HrmpOpenChannelRequestCount::<Runtime>::contains_key(sender));

			insert_request(
				ParaId::new(3000 + MAX_REQUESTS as u32),
				4000 + MAX_REQUESTS as u32,
				false,
			);
			HrmpOpenChannelRequestCount::<Runtime>::insert(sender, 1);
			RepairHrmpRequestCounts::on_runtime_upgrade();
			assert_eq!(HrmpOpenChannelRequestCount::<Runtime>::get(sender), 1);
		});
	}
}
