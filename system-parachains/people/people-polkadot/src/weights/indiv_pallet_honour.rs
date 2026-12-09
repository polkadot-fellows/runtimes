// Copyright (C) Parity Technologies (UK) Ltd.
// This file is part of Individuality.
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

//! TMP WEIGHTS

#![cfg_attr(rustfmt, rustfmt_skip)]
#![allow(unused_parens)]
#![allow(unused_imports)]
#![allow(missing_docs)]

use frame_support::{traits::Get, weights::Weight};
use core::marker::PhantomData;

/// Weight functions for `indiv_pallet_honour`.
pub struct WeightInfo<T>(PhantomData<T>);
impl<T: frame_system::Config> indiv_pallet_honour::WeightInfo for WeightInfo<T> {
	/// Storage: `Timestamp::Now` (r:1 w:0)
	/// Proof: `Timestamp::Now` (`max_values`: Some(1), `max_size`: Some(8), added: 503, mode: `MaxEncodedLen`)
	/// Storage: `Honour::Points` (r:1 w:1)
	/// Proof: `Honour::Points` (`max_values`: None, `max_size`: Some(122), added: 2597, mode: `MaxEncodedLen`)
	/// Storage: `Honour::Tally` (r:2 w:2)
	/// Proof: `Honour::Tally` (`max_values`: None, `max_size`: Some(52), added: 2527, mode: `MaxEncodedLen`)
	/// Storage: `Honour::Votes` (r:1 w:2)
	/// Proof: `Honour::Votes` (`max_values`: None, `max_size`: Some(48), added: 2523, mode: `MaxEncodedLen`)
	fn bestow() -> Weight {
		// Proof Size summary in bytes:
		//  Measured:  `372`
		//  Estimated: `6044`
		// Minimum execution time: 38_558_000 picoseconds.
		Weight::from_parts(40_493_000, 0)
			.saturating_add(Weight::from_parts(0, 6044))
			.saturating_add(T::DbWeight::get().reads(5))
			.saturating_add(T::DbWeight::get().writes(5))
	}
	/// Storage: `Honour::Points` (r:1 w:1)
	/// Proof: `Honour::Points` (`max_values`: None, `max_size`: Some(122), added: 2597, mode: `MaxEncodedLen`)
	/// Storage: `Timestamp::Now` (r:1 w:0)
	/// Proof: `Timestamp::Now` (`max_values`: Some(1), `max_size`: Some(8), added: 503, mode: `MaxEncodedLen`)
	/// Storage: `Honour::Tally` (r:1 w:1)
	/// Proof: `Honour::Tally` (`max_values`: None, `max_size`: Some(52), added: 2527, mode: `MaxEncodedLen`)
	/// Storage: `Honour::Votes` (r:0 w:1)
	/// Proof: `Honour::Votes` (`max_values`: None, `max_size`: Some(48), added: 2523, mode: `MaxEncodedLen`)
	fn clear() -> Weight {
		// Proof Size summary in bytes:
		//  Measured:  `336`
		//  Estimated: `3587`
		// Minimum execution time: 27_566_000 picoseconds.
		Weight::from_parts(28_960_000, 0)
			.saturating_add(Weight::from_parts(0, 3587))
			.saturating_add(T::DbWeight::get().reads(3))
			.saturating_add(T::DbWeight::get().writes(3))
	}
	/// Storage: `Timestamp::Now` (r:1 w:0)
	/// Proof: `Timestamp::Now` (`max_values`: Some(1), `max_size`: Some(8), added: 503, mode: `MaxEncodedLen`)
	/// Storage: `Members::Collections` (r:1 w:0)
	/// Proof: `Members::Collections` (`max_values`: None, `max_size`: Some(646), added: 3121, mode: `MaxEncodedLen`)
	/// Storage: `Members::Root` (r:1 w:0)
	/// Proof: `Members::Root` (`max_values`: None, `max_size`: Some(1192), added: 3667, mode: `MaxEncodedLen`)
	/// Storage: `Honour::Points` (r:1 w:0)
	/// Proof: `Honour::Points` (`max_values`: None, `max_size`: Some(122), added: 2597, mode: `MaxEncodedLen`)
	/// Storage: `Honour::Votes` (r:1 w:0)
	/// Proof: `Honour::Votes` (`max_values`: None, `max_size`: Some(48), added: 2523, mode: `MaxEncodedLen`)
	fn extension_validate() -> Weight {
		// Proof Size summary in bytes:
		//  Measured:  `1646`
		//  Estimated: `4657`
		// Minimum execution time: 30_389_088_000 picoseconds.
		Weight::from_parts(30_629_323_000, 0)
			.saturating_add(Weight::from_parts(0, 4657))
			.saturating_add(T::DbWeight::get().reads(5))
	}
	/// Storage: `Timestamp::Now` (r:1 w:0)
	/// Proof: `Timestamp::Now` (`max_values`: Some(1), `max_size`: Some(8), added: 503, mode: `MaxEncodedLen`)
	/// Storage: `Members::Collections` (r:1 w:0)
	/// Proof: `Members::Collections` (`max_values`: None, `max_size`: Some(646), added: 3121, mode: `MaxEncodedLen`)
	/// Storage: `Members::Root` (r:1 w:0)
	/// Proof: `Members::Root` (`max_values`: None, `max_size`: Some(1192), added: 3667, mode: `MaxEncodedLen`)
	/// Storage: `Honour::Points` (r:1 w:0)
	/// Proof: `Honour::Points` (`max_values`: None, `max_size`: Some(122), added: 2597, mode: `MaxEncodedLen`)
	fn extension_validate_clear() -> Weight {
		// Proof Size summary in bytes:
		//  Measured:  `1797`
		//  Estimated: `4657`
		// Minimum execution time: 28_751_777_000 picoseconds.
		Weight::from_parts(28_975_029_000, 0)
			.saturating_add(Weight::from_parts(0, 4657))
			.saturating_add(T::DbWeight::get().reads(4))
	}
	/// Storage: UNKNOWN KEY `0x316d8a98c655205accc0e15aa7a665574e7b9012096b41c4eb3aaf947f6ea429` (r:1 w:0)
	/// Proof: UNKNOWN KEY `0x316d8a98c655205accc0e15aa7a665574e7b9012096b41c4eb3aaf947f6ea429` (r:1 w:0)
	/// Storage: `Honour::Points` (r:2 w:1)
	/// Proof: `Honour::Points` (`max_values`: None, `max_size`: Some(122), added: 2597, mode: `MaxEncodedLen`)
	fn migrate_v1_step() -> Weight {
		// Proof Size summary in bytes:
		//  Measured:  `242`
		//  Estimated: `6184`
		// Minimum execution time: 13_100_000 picoseconds.
		Weight::from_parts(14_037_000, 0)
			.saturating_add(Weight::from_parts(0, 6184))
			.saturating_add(T::DbWeight::get().reads(3))
			.saturating_add(T::DbWeight::get().writes(1))
	}
}
