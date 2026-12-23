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

//! The migration that sets the statement allowance parameters of People Polkadot.
//!
//! [`SetStatementAllowances`] writes the new values to [`pallet_parameters`]. It then replaces the
//! personhood statement allowance of every consumer with the new limit of its credibility.
//!
//! It must run after `indiv_pallet_resources::migration::v2::RecordConsumerAllowances`. That
//! migration records every consumer with the limit that it reads when it runs, which is correct
//! only while the limits hold the values under which the consumers registered. The defaults in
//! [`crate::parameters`] keep those values for the same reason. Nobody may set
//! `LitePersonStatementLimit` or `PersonStatementLimit` on the chain before the upgrade, also for
//! that reason. `pre_upgrade` fails if one of them is set.

use crate::{
	parameters::{dynamic_params::statement_storage, RuntimeParameters},
	AccountId, Resources, Runtime,
};
use codec::{Decode, Encode, MaxEncodedLen};
use frame_support::{
	migrations::{MigrationId, SteppedMigration, SteppedMigrationError},
	traits::{dynamic_params::AggregatedKeyValue, Get, GetStorageVersion},
	weights::{Weight, WeightMeter},
};
use indiv_pallet_resources::{types::Credibility, Consumers, WeightInfo as _};
use indiv_support::statement_allowance::BoundedStatementAllowance;
use pallet_parameters::WeightInfo as _;
use sp_statement_store::{decrease_allowance_by, increase_allowance_by, StatementAllowance};

const LOG_TARGET: &str = "runtime::statement-allowances";

/// The identifier of [`SetStatementAllowances`].
const MIGRATION_ID: &[u8; 36] = b"people-polkadot-statement-allowances";

/// The storage version of `Resources` once `RecordConsumerAllowances` completes.
const RESOURCES_STORAGE_VERSION: u16 = 2;

/// The progress of [`SetStatementAllowances`].
#[derive(Encode, Decode, MaxEncodedLen, Clone, PartialEq, Eq, Debug)]
pub enum Cursor {
	/// The migration sets the parameters.
	Parameters,
	/// The last consumer that the migration visited.
	Consumers(Option<AccountId>),
}

impl Cursor {
	/// The weight of one step at this cursor.
	///
	/// Each weight is the benchmarked weight of a call that does at least the work of the step,
	/// plus the reads that the call does not make. The added reads count reference time only.
	/// Their proof fits in the proof size of the benchmarked weight, which is far above the proof
	/// of the step.
	fn step_weight(&self) -> Weight {
		let db_weight = <Runtime as frame_system::Config>::DbWeight::get();
		match self {
			// `Parameters::set_parameter` reads and writes one parameter. The added read is the
			// storage version of `Resources`.
			Cursor::Parameters =>
				<Runtime as pallet_parameters::Config>::WeightInfo::set_parameter()
					.saturating_mul(SetStatementAllowances::parameters().len() as u64)
					.saturating_add(db_weight.reads(1)),
			// `Resources::demote_auth_expired` reads a consumer, replaces its allowance and writes
			// it. The added reads are the storage version of `Resources` and the next key.
			Cursor::Consumers(_) =>
				<Runtime as indiv_pallet_resources::Config>::WeightInfo::demote_auth_expired()
					.saturating_add(db_weight.reads(2)),
		}
	}
}

/// A consumer before the migration: its account, the allowance that it holds and the allowance
/// that it records.
#[cfg(feature = "try-runtime")]
type ConsumerSnapshot = (AccountId, StatementAllowance, BoundedStatementAllowance);

/// Sets the statement allowance parameters and replaces the personhood statement allowance of
/// every consumer over one or more blocks.
///
/// The parameters get the values of People Paseo Next. A lite or demoted consumer then holds the
/// new `LitePersonStatementLimit` and a person holds the new `PersonStatementLimit`.
///
/// The migration does nothing unless `Resources` is at storage version 2. See the module doc.
pub struct SetStatementAllowances;

impl SetStatementAllowances {
	/// The parameters that the migration sets, with their new values.
	fn parameters() -> [RuntimeParameters; 8] {
		use statement_storage::Parameters;

		let allowance =
			|max_size, max_count| Some(BoundedStatementAllowance { max_size, max_count });
		[
			Parameters::AccountsApiAllowance(
				statement_storage::AccountsApiAllowance,
				allowance(50 * 1024, 2),
			),
			Parameters::NotificationAllowance(
				statement_storage::NotificationAllowance,
				allowance(5 * 1024 / 2, 1),
			),
			Parameters::StmtStoreSlotsPerPeriod(
				statement_storage::StmtStoreSlotsPerPeriod,
				Some(70),
			),
			Parameters::LiteStmtStoreSlotsPerPeriod(
				statement_storage::LiteStmtStoreSlotsPerPeriod,
				Some(50),
			),
			Parameters::NotificationSlotsPerPeriod(
				statement_storage::NotificationSlotsPerPeriod,
				Some(70),
			),
			Parameters::LiteNotificationSlotsPerPeriod(
				statement_storage::LiteNotificationSlotsPerPeriod,
				Some(50),
			),
			Parameters::LitePersonStatementLimit(
				statement_storage::LitePersonStatementLimit,
				allowance(100 * 1024, 50),
			),
			Parameters::PersonStatementLimit(
				statement_storage::PersonStatementLimit,
				allowance(1024 * 1024, 200),
			),
		]
		.map(RuntimeParameters::StatementStorage)
	}

	/// Whether `parameter` is one of the two limits that `RecordConsumerAllowances` records.
	#[cfg(feature = "try-runtime")]
	fn is_person_limit(parameter: &RuntimeParameters) -> bool {
		use statement_storage::Parameters;

		matches!(
			parameter,
			RuntimeParameters::StatementStorage(
				Parameters::LitePersonStatementLimit(..) | Parameters::PersonStatementLimit(..)
			)
		)
	}

	/// Sets every parameter of [`Self::parameters`], whatever its current value.
	fn set_parameters() {
		for parameter in Self::parameters() {
			let (key, value) = parameter.into_parts();
			pallet_parameters::Parameters::<Runtime>::set(key, value);
		}
	}

	/// The personhood statement allowance of a consumer with `credibility` under the current
	/// limits.
	fn credibility_allowance(credibility: &Credibility) -> StatementAllowance {
		match credibility {
			Credibility::Person { demoted: false, .. } =>
				<Runtime as indiv_pallet_resources::Config>::PersonStatementLimit::get(),
			Credibility::Lite | Credibility::Person { demoted: true, .. } =>
				<Runtime as indiv_pallet_resources::Config>::LitePersonStatementLimit::get(),
		}
	}

	/// Replaces the allowance of the consumer that follows `last` and returns its account.
	///
	/// Returns `None` when no consumer follows `last`.
	fn replace_next_consumer_allowance(last: Option<AccountId>) -> Option<AccountId> {
		let mut consumers = match last {
			Some(account) =>
				Consumers::<Runtime>::iter_from(Consumers::<Runtime>::hashed_key_for(account)),
			None => Consumers::<Runtime>::iter(),
		};
		let (account, mut info) = consumers.next()?;
		let allowance = Self::credibility_allowance(&info.credibility);
		let granted = StatementAllowance::from(info.allowance.clone());

		if granted != allowance {
			// It grants before it revokes, because a depleted dimension removes the whole
			// allowance of the account.
			increase_allowance_by(&account, allowance.clone());
			decrease_allowance_by(&account, granted);
			info.allowance = allowance.into();
			Consumers::<Runtime>::insert(&account, info);
		}
		Some(account)
	}
}

impl SteppedMigration for SetStatementAllowances {
	type Cursor = Cursor;
	type Identifier = MigrationId<36>;

	fn id() -> Self::Identifier {
		MigrationId { pallet_id: *MIGRATION_ID, version_from: 0, version_to: 1 }
	}

	fn step(
		cursor: Option<Self::Cursor>,
		meter: &mut WeightMeter,
	) -> Result<Option<Self::Cursor>, SteppedMigrationError> {
		// An error would freeze the chain, so the migration only reports the wrong order.
		if Resources::on_chain_storage_version() != RESOURCES_STORAGE_VERSION {
			log::error!(
				target: LOG_TARGET,
				"`Resources` is not at storage version {RESOURCES_STORAGE_VERSION}, the statement \
				allowances stay unchanged",
			);
			return Ok(None);
		}
		let mut cursor = cursor.unwrap_or(Cursor::Parameters);
		let required = cursor.step_weight();
		if meter.remaining().any_lt(required) {
			return Err(SteppedMigrationError::InsufficientWeight { required });
		}

		loop {
			if meter.try_consume(cursor.step_weight()).is_err() {
				return Ok(Some(cursor));
			}
			cursor = match cursor {
				Cursor::Parameters => {
					Self::set_parameters();
					log::info!(target: LOG_TARGET, "set the statement allowance parameters");
					Cursor::Consumers(None)
				},
				Cursor::Consumers(last) => match Self::replace_next_consumer_allowance(last) {
					Some(account) => Cursor::Consumers(Some(account)),
					None => {
						log::info!(target: LOG_TARGET, "replaced the allowance of all consumers");
						return Ok(None);
					},
				},
			};
		}
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<alloc::vec::Vec<u8>, sp_runtime::TryRuntimeError> {
		use frame_support::ensure;

		ensure!(
			Resources::on_chain_storage_version() == RESOURCES_STORAGE_VERSION,
			"`Resources` must be at storage version 2 when the migration starts"
		);
		// `RecordConsumerAllowances` recorded the limits that it read. A limit that is set on the
		// chain is not the limit under which the consumers registered.
		for parameter in Self::parameters().into_iter().filter(Self::is_person_limit) {
			let (key, _) = parameter.into_parts();
			ensure!(
				!pallet_parameters::Parameters::<Runtime>::contains_key(&key),
				"the person limits must be unset when the migration starts"
			);
		}

		let mut consumers = alloc::vec::Vec::<ConsumerSnapshot>::new();
		for (account, info) in Consumers::<Runtime>::iter() {
			let held = sp_statement_store::get_allowance(&account);
			ensure!(
				held.max_size >= info.allowance.max_size &&
					held.max_count >= info.allowance.max_count,
				"every consumer must hold at least the allowance that it records"
			);
			consumers.push((account, held, info.allowance));
		}
		Ok(consumers.encode())
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: alloc::vec::Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
		use frame_support::ensure;

		let consumers = alloc::vec::Vec::<ConsumerSnapshot>::decode(&mut &state[..])
			.map_err(|_| "the state of `pre_upgrade` must decode")?;

		for parameter in Self::parameters() {
			let (key, value) = parameter.into_parts();
			ensure!(
				pallet_parameters::Parameters::<Runtime>::get(&key) == value,
				"every parameter must hold its new value"
			);
		}

		ensure!(
			Consumers::<Runtime>::iter_keys().count() == consumers.len(),
			"the migration must keep every consumer"
		);
		for (account, held_before, recorded_before) in consumers {
			let info = Consumers::<Runtime>::get(&account)
				.ok_or("the migration must keep every consumer")?;
			ensure!(
				info.allowance == Self::credibility_allowance(&info.credibility).into(),
				"every consumer must record the limit of its credibility"
			);
			// The consumer gives up the allowance that it recorded and receives the one that it
			// records now. Every other allowance of the account stays.
			let held = sp_statement_store::get_allowance(&account);
			ensure!(
				u64::from(held.max_size) + u64::from(recorded_before.max_size) ==
					u64::from(held_before.max_size) + u64::from(info.allowance.max_size) &&
					u64::from(held.max_count) + u64::from(recorded_before.max_count) ==
						u64::from(held_before.max_count) +
							u64::from(info.allowance.max_count),
				"every consumer must exchange exactly its recorded allowance for its new limit"
			);
		}
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::{migrations::MbmMigrations, MbmServiceWeight, RuntimeGenesisConfig, System};
	use frame_support::{migrations::SteppedMigrations, traits::StorageVersion};
	use indiv_pallet_resources::{migration::v2, types::ConsumerInfo};
	use pallet_migrations::WeightInfo as _;
	use sp_runtime::BuildStorage;
	use sp_statement_store::get_allowance;

	/// The value of a limit as `Resources` reads it.
	macro_rules! limit {
		($name:ident) => {
			<<Runtime as indiv_pallet_resources::Config>::$name as Get<_>>::get()
		};
	}

	const OLD_LITE_LIMIT: BoundedStatementAllowance =
		BoundedStatementAllowance { max_size: 50 * 1024, max_count: 15 };
	const OLD_PERSON_LIMIT: BoundedStatementAllowance =
		BoundedStatementAllowance { max_size: 100 * 1024, max_count: 30 };
	const LITE_LIMIT: BoundedStatementAllowance =
		BoundedStatementAllowance { max_size: 100 * 1024, max_count: 50 };
	const PERSON_LIMIT: BoundedStatementAllowance =
		BoundedStatementAllowance { max_size: 1024 * 1024, max_count: 200 };
	/// An allowance that an account holds besides its personhood statement allowance.
	const OTHER_ALLOWANCE: BoundedStatementAllowance =
		BoundedStatementAllowance { max_size: 1024, max_count: 1 };

	fn new_test_ext() -> sp_io::TestExternalities {
		let mut ext = sp_io::TestExternalities::new(
			RuntimeGenesisConfig::default().build_storage().expect("runtime genesis builds"),
		);
		ext.execute_with(|| System::set_block_number(1));
		ext
	}

	fn account(seed: u8) -> AccountId {
		AccountId::new([seed; 32])
	}

	fn person(demoted: bool) -> Credibility {
		Credibility::Person { alias: [1; 32], last_update: 0, demoted }
	}

	/// Registers `account` as a consumer that holds `allowance`.
	fn insert_consumer(
		account: &AccountId,
		credibility: Credibility,
		allowance: BoundedStatementAllowance,
	) {
		increase_allowance_by(account, allowance.clone().into());
		Consumers::<Runtime>::insert(
			account,
			ConsumerInfo {
				identifier_key: [0; 65],
				full_username: None,
				lite_username: Default::default(),
				credibility,
				allowance,
			},
		);
	}

	/// Registers `account` as a lite consumer of storage version 1 of `Resources`.
	fn insert_v1_lite_consumer(account: &AccountId) {
		increase_allowance_by(account, OLD_LITE_LIMIT.into());
		v2::v1::Consumers::<Runtime>::insert(
			account,
			v2::v1::ConsumerInfo {
				identifier_key: [0; 65],
				full_username: None,
				lite_username: Default::default(),
				credibility: Credibility::Lite,
			},
		);
	}

	fn recorded_allowance(account: &AccountId) -> BoundedStatementAllowance {
		Consumers::<Runtime>::get(account).expect("the consumer exists").allowance
	}

	fn held_allowance(account: &AccountId) -> BoundedStatementAllowance {
		get_allowance(account).into()
	}

	fn sum(
		a: BoundedStatementAllowance,
		b: BoundedStatementAllowance,
	) -> BoundedStatementAllowance {
		BoundedStatementAllowance {
			max_size: a.max_size + b.max_size,
			max_count: a.max_count + b.max_count,
		}
	}

	fn set_parameters_count() -> usize {
		pallet_parameters::Parameters::<Runtime>::iter().count()
	}

	fn assert_new_parameters() {
		assert_eq!(
			BoundedStatementAllowance::from(limit!(AccountsApiAllowance)),
			BoundedStatementAllowance { max_size: 50 * 1024, max_count: 2 }
		);
		assert_eq!(
			BoundedStatementAllowance::from(limit!(NotificationAllowance)),
			BoundedStatementAllowance { max_size: 2560, max_count: 1 }
		);
		assert_eq!(limit!(StmtStoreSlotsPerPeriod), 70);
		assert_eq!(limit!(LiteStmtStoreSlotsPerPeriod), 50);
		assert_eq!(limit!(NotificationSlotsPerPeriod), 70);
		assert_eq!(limit!(LiteNotificationSlotsPerPeriod), 50);
		assert_eq!(BoundedStatementAllowance::from(limit!(LitePersonStatementLimit)), LITE_LIMIT);
		assert_eq!(BoundedStatementAllowance::from(limit!(PersonStatementLimit)), PERSON_LIMIT);
		// The migration sets nothing else.
		assert_eq!(set_parameters_count(), 8);
		assert_eq!(limit!(StmtStoreGraceWindow), 24 * 60 * 60);
	}

	/// Runs every migration of the runtime in order, one step per block, as `pallet-migrations`
	/// does.
	fn run_mbms() {
		for index in 0..MbmMigrations::len() {
			#[cfg(feature = "try-runtime")]
			let state = MbmMigrations::nth_pre_upgrade(index)
				.expect("the index is in bounds")
				.expect("the pre-upgrade check passes");

			let mut cursor = None;
			loop {
				System::set_block_number(System::block_number() + 1);
				let mut meter = WeightMeter::with_limit(MbmServiceWeight::get());
				cursor = MbmMigrations::nth_transactional_step(index, cursor, &mut meter)
					.expect("the index is in bounds")
					.expect("the step succeeds");
				if cursor.is_none() {
					break;
				}
			}

			#[cfg(feature = "try-runtime")]
			MbmMigrations::nth_post_upgrade(index, state)
				.expect("the index is in bounds")
				.expect("the post-upgrade check passes");
		}
	}

	#[test]
	fn migration_is_the_last_one_and_follows_resources_v2() {
		let len = MbmMigrations::len();
		assert_eq!(MbmMigrations::nth_id(len - 1), Some(SetStatementAllowances::id().encode()));
		assert_eq!(
			MbmMigrations::nth_id(len - 2),
			Some(v2::RecordConsumerAllowances::<Runtime>::id().encode())
		);
	}

	#[test]
	fn runtime_migrations_set_the_parameters_and_raise_the_lite_people() {
		new_test_ext().execute_with(|| {
			// The state of the live chain: `Resources` at storage version 1, lite consumers with
			// the limit under which they registered, no parameter set.
			StorageVersion::new(1).put::<Resources>();
			let accounts = [account(1), account(2), account(3)];
			for account in &accounts {
				insert_v1_lite_consumer(account);
			}
			increase_allowance_by(&accounts[0], OTHER_ALLOWANCE.into());
			assert_eq!(set_parameters_count(), 0);
			assert_eq!(
				BoundedStatementAllowance::from(limit!(LitePersonStatementLimit)),
				OLD_LITE_LIMIT
			);
			assert_eq!(
				BoundedStatementAllowance::from(limit!(PersonStatementLimit)),
				OLD_PERSON_LIMIT
			);

			run_mbms();

			assert_eq!(Resources::on_chain_storage_version(), 2);
			assert_new_parameters();
			for account in &accounts {
				assert_eq!(recorded_allowance(account), LITE_LIMIT);
			}
			// The other allowance of the first account stays.
			assert_eq!(held_allowance(&accounts[0]), sum(LITE_LIMIT, OTHER_ALLOWANCE));
			assert_eq!(held_allowance(&accounts[1]), LITE_LIMIT);
			assert_eq!(held_allowance(&accounts[2]), LITE_LIMIT);
		});
	}

	#[test]
	fn every_consumer_gets_the_limit_of_its_credibility() {
		new_test_ext().execute_with(|| {
			let (lite, full, demoted, current) = (account(1), account(2), account(3), account(4));
			insert_consumer(&lite, Credibility::Lite, OLD_LITE_LIMIT);
			insert_consumer(&full, person(false), OLD_PERSON_LIMIT);
			insert_consumer(&demoted, person(true), OLD_LITE_LIMIT);
			// A consumer that already holds the new limit.
			insert_consumer(&current, Credibility::Lite, LITE_LIMIT);
			increase_allowance_by(&full, OTHER_ALLOWANCE.into());

			assert_eq!(SetStatementAllowances::step(None, &mut WeightMeter::new()), Ok(None));

			assert_new_parameters();
			assert_eq!(recorded_allowance(&lite), LITE_LIMIT);
			assert_eq!(held_allowance(&lite), LITE_LIMIT);
			assert_eq!(recorded_allowance(&full), PERSON_LIMIT);
			assert_eq!(held_allowance(&full), sum(PERSON_LIMIT, OTHER_ALLOWANCE));
			assert_eq!(recorded_allowance(&demoted), LITE_LIMIT);
			assert_eq!(held_allowance(&demoted), LITE_LIMIT);
			assert_eq!(recorded_allowance(&current), LITE_LIMIT);
			assert_eq!(held_allowance(&current), LITE_LIMIT);
		});
	}

	#[test]
	fn migration_continues_over_several_steps() {
		new_test_ext().execute_with(|| {
			let accounts = [account(1), account(2), account(3)];
			for account in &accounts {
				insert_consumer(account, Credibility::Lite, OLD_LITE_LIMIT);
			}
			let parameters_weight = Cursor::Parameters.step_weight();
			let consumer_weight = Cursor::Consumers(None).step_weight();

			// A meter that is too small for the first step changes nothing.
			let mut meter =
				WeightMeter::with_limit(parameters_weight.saturating_sub(Weight::from_parts(1, 0)));
			assert_eq!(
				SetStatementAllowances::step(None, &mut meter),
				Err(SteppedMigrationError::InsufficientWeight { required: parameters_weight })
			);
			assert_eq!(set_parameters_count(), 0);

			// The first step only has the weight to set the parameters.
			let mut meter = WeightMeter::with_limit(parameters_weight);
			let mut cursor =
				SetStatementAllowances::step(None, &mut meter).expect("the step succeeds");
			assert_eq!(cursor, Some(Cursor::Consumers(None)));
			assert_new_parameters();
			for account in &accounts {
				assert_eq!(held_allowance(account), OLD_LITE_LIMIT);
			}

			// Each later step has the weight for one consumer. The last one finds no consumer.
			let mut steps = 0;
			while cursor.is_some() {
				let mut meter = WeightMeter::with_limit(consumer_weight);
				cursor =
					SetStatementAllowances::step(cursor, &mut meter).expect("the step succeeds");
				steps += 1;
				let raised =
					accounts.iter().filter(|account| held_allowance(account) == LITE_LIMIT).count();
				assert_eq!(raised, steps.min(accounts.len()));
			}
			assert_eq!(steps, accounts.len() + 1);
			for account in &accounts {
				assert_eq!(recorded_allowance(account), LITE_LIMIT);
			}
		});
	}

	#[cfg(feature = "try-runtime")]
	#[test]
	fn hooks_accept_every_kind_of_consumer() {
		new_test_ext().execute_with(|| {
			insert_consumer(&account(1), Credibility::Lite, OLD_LITE_LIMIT);
			insert_consumer(&account(2), person(false), OLD_PERSON_LIMIT);
			insert_consumer(&account(3), person(true), OLD_LITE_LIMIT);
			// A consumer that already holds the new limit.
			insert_consumer(&account(4), Credibility::Lite, LITE_LIMIT);
			increase_allowance_by(account(2), OTHER_ALLOWANCE.into());

			let state =
				SetStatementAllowances::pre_upgrade().expect("the pre-upgrade check passes");
			assert_eq!(SetStatementAllowances::step(None, &mut WeightMeter::new()), Ok(None));
			assert_eq!(SetStatementAllowances::post_upgrade(state), Ok(()));
		});
	}

	#[cfg(feature = "try-runtime")]
	#[test]
	fn pre_upgrade_rejects_a_person_limit_that_is_set() {
		use statement_storage::Parameters;

		// The check does not depend on the value, so the test sets the default one.
		for parameter in [
			Parameters::LitePersonStatementLimit(
				statement_storage::LitePersonStatementLimit,
				Some(OLD_LITE_LIMIT),
			),
			Parameters::PersonStatementLimit(
				statement_storage::PersonStatementLimit,
				Some(OLD_PERSON_LIMIT),
			),
		] {
			new_test_ext().execute_with(|| {
				insert_consumer(&account(1), Credibility::Lite, OLD_LITE_LIMIT);
				assert!(SetStatementAllowances::pre_upgrade().is_ok());

				let (key, value) = RuntimeParameters::StatementStorage(parameter).into_parts();
				pallet_parameters::Parameters::<Runtime>::set(key, value);
				assert!(SetStatementAllowances::pre_upgrade().is_err());
			});
		}
	}

	#[cfg(feature = "try-runtime")]
	#[test]
	fn pre_upgrade_rejects_a_consumer_that_holds_less_than_it_records() {
		for missing in [
			StatementAllowance { max_count: 1, max_size: 0 },
			StatementAllowance { max_count: 0, max_size: 1 },
		] {
			new_test_ext().execute_with(|| {
				let account = account(1);
				insert_consumer(&account, Credibility::Lite, OLD_LITE_LIMIT);
				assert!(SetStatementAllowances::pre_upgrade().is_ok());

				decrease_allowance_by(&account, missing);
				assert!(SetStatementAllowances::pre_upgrade().is_err());
			});
		}
	}

	#[cfg(feature = "try-runtime")]
	#[test]
	fn post_upgrade_rejects_an_allowance_that_is_not_exact() {
		const ONE_STATEMENT: StatementAllowance = StatementAllowance { max_count: 1, max_size: 0 };
		const ONE_BYTE: StatementAllowance = StatementAllowance { max_count: 0, max_size: 1 };

		/// Runs the migration and the post-upgrade check. `change` runs between the two.
		fn post_upgrade_after(
			change: impl FnOnce(&AccountId),
		) -> Result<(), sp_runtime::TryRuntimeError> {
			new_test_ext().execute_with(|| {
				let account = account(1);
				insert_consumer(&account, Credibility::Lite, OLD_LITE_LIMIT);
				let state =
					SetStatementAllowances::pre_upgrade().expect("the pre-upgrade check passes");
				assert_eq!(SetStatementAllowances::step(None, &mut WeightMeter::new()), Ok(None));

				change(&account);
				SetStatementAllowances::post_upgrade(state)
			})
		}

		assert_eq!(post_upgrade_after(|_| ()), Ok(()));
		assert!(
			post_upgrade_after(|account| increase_allowance_by(account, ONE_STATEMENT)).is_err()
		);
		assert!(post_upgrade_after(|account| increase_allowance_by(account, ONE_BYTE)).is_err());
		assert!(
			post_upgrade_after(|account| decrease_allowance_by(account, ONE_STATEMENT)).is_err()
		);
		assert!(post_upgrade_after(|account| decrease_allowance_by(account, ONE_BYTE)).is_err());
	}

	#[test]
	fn migration_does_nothing_before_resources_v2() {
		new_test_ext().execute_with(|| {
			StorageVersion::new(1).put::<Resources>();
			let account = account(1);
			insert_consumer(&account, Credibility::Lite, OLD_LITE_LIMIT);

			assert_eq!(SetStatementAllowances::step(None, &mut WeightMeter::new()), Ok(None));

			assert_eq!(set_parameters_count(), 0);
			assert_eq!(recorded_allowance(&account), OLD_LITE_LIMIT);
			assert_eq!(held_allowance(&account), OLD_LITE_LIMIT);
		});
	}

	#[test]
	fn charged_proof_size_covers_the_recorded_proof() {
		// The chain had 110 consumers when this migration was written.
		for consumers in [0u32, 110, 2_000] {
			let mut ext = new_test_ext();
			ext.execute_with(|| {
				for index in 0..consumers {
					let account = AccountId::new(sp_io::hashing::blake2_256(&index.encode()));
					insert_consumer(&account, Credibility::Lite, OLD_LITE_LIMIT);
				}
			});
			ext.commit_all().expect("the state commits");

			let (charged, proof) = ext.execute_and_prove(|| {
				let mut meter = WeightMeter::new();
				assert_eq!(SetStatementAllowances::step(None, &mut meter), Ok(None));
				// The proof also holds the nodes that the new storage root needs.
				sp_io::storage::root(sp_runtime::StateVersion::V1);
				meter.consumed()
			});

			// The state of the chain is larger than this one, so its proofs are longer. The factor
			// of ten leaves room for that.
			let recorded = proof.encoded_size() as u64;
			assert!(recorded.saturating_mul(10) <= charged.proof_size());
		}
	}

	#[test]
	fn every_step_fits_the_service_weight() {
		// What `pallet-migrations` leaves to the first migration step of a block.
		let available = MbmServiceWeight::get()
			.saturating_sub(<Runtime as pallet_migrations::Config>::WeightInfo::progress_mbms_none())
			.saturating_sub(pallet_migrations::Pallet::<Runtime>::exec_migration_max_weight());

		assert!(Cursor::Parameters.step_weight().all_lte(available));
		assert!(Cursor::Consumers(None).step_weight().all_lte(available));
	}
}
