// Copyright (C) Parity Technologies (UK) Ltd.
// SPDX-License-Identifier: Apache-2.0

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// 	http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! `remove_empty_holds` against a state snapshot.

use crate::*;
use frame_support::dispatch::Pays;
use remote_externalities::{Builder, Mode, OfflineConfig};
use std::{collections::BTreeMap, env::var};

/// Removes all empty entries and leaves the others untouched.
#[tokio::test]
async fn remove_empty_holds_on_snapshot() {
	let Some(state_snapshot) = var("SNAP").map(|s| s.into()).ok() else {
		return;
	};
	let mut ext = Builder::<Block>::default()
		.mode(Mode::Offline(OfflineConfig { state_snapshot }))
		.build()
		.await
		.unwrap();

	ext.execute_with(|| {
		let (empty, held): (BTreeMap<_, _>, BTreeMap<_, _>) =
			pallet_balances::Holds::<Runtime>::iter().partition(|(_, holds)| holds.is_empty());
		let empty: Vec<_> = empty.into_keys().collect();

		for chunk in empty.chunks(1000) {
			let info = pallet_ah_ops::Pallet::<Runtime>::remove_empty_holds(
				RuntimeOrigin::signed([7u8; 32].into()),
				chunk.to_vec(),
			)
			.unwrap();
			assert_eq!(info.pays_fee, Pays::No);
		}

		assert_eq!(pallet_balances::Holds::<Runtime>::iter().collect::<BTreeMap<_, _>>(), held);
	});
}
