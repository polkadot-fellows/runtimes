// Copyright (C) Parity Technologies (UK) Ltd.
// SPDX-License-Identifier: Apache-2.0

//! Governance-mutable runtime parameters.

use crate::{ExistentialDeposit, *};
use frame_support::{
	dynamic_params::{dynamic_pallet_params, dynamic_params},
	traits::{ConstU32, EnsureOrigin, EnsureOriginWithArg},
};
use indiv_pallet_resources::types::LongTermStorageAllocation;
use indiv_support::{
	parameters::{AtLeast, AtLeastOne, AtMost, BenchmarkMax, StatementAllowanceGetter},
	statement_allowance::BoundedStatementAllowance,
};
use polkadot_runtime_constants::system_parachain::BULLETIN_ID;
use xcm::latest::prelude::{Location, Parachain};

const SECONDS_PER_DAY: u32 = 24 * 60 * 60;

/// The largest statement-store cleanup batch covered by the current resources weights.
pub const STMT_STORE_CLEANUP_LIMIT_CAP: u32 = 50;

/// The largest long-term-storage cleanup batch covered by the current resources weights.
pub const LONG_TERM_STORAGE_CLEANUP_LIMIT_CAP: u32 = 20;

/// Dynamic runtime parameters configurable on-chain through [`pallet_parameters`].
#[dynamic_params(RuntimeParameters, pallet_parameters::Parameters::<Runtime>)]
pub mod dynamic_params {
	use super::*;

	/// Statement-store quotas and allowances for resources and the game.
	#[dynamic_pallet_params]
	#[codec(index = 0)]
	pub mod statement_storage {
		#[codec(index = 0)]
		pub static AccountsApiAllowance: BoundedStatementAllowance =
			BoundedStatementAllowance { max_size: 500 * 1024, max_count: 2 };
		#[codec(index = 1)]
		pub static StmtStoreSlotsPerPeriod: u32 = 20;
		#[codec(index = 2)]
		pub static LiteStmtStoreSlotsPerPeriod: u32 = 10;
		#[codec(index = 3)]
		pub static StmtStoreCleanupLimit: u32 = 50;
		// Index 4 belonged to the removed `StmtStoreReplacementCooldown`. Do not reuse it.
		#[codec(index = 5)]
		pub static StmtStoreGraceWindow: u32 = 24 * 60 * 60;
		#[codec(index = 6)]
		pub static NotificationAllowance: BoundedStatementAllowance =
			BoundedStatementAllowance { max_size: 10 * 1024, max_count: 1 };
		#[codec(index = 7)]
		pub static NotificationSlotsPerPeriod: u8 = 16;
		#[codec(index = 8)]
		pub static LiteNotificationSlotsPerPeriod: u8 = 8;
		#[codec(index = 10)]
		pub static LitePersonStatementLimit: BoundedStatementAllowance =
			BoundedStatementAllowance { max_size: 50 * 1024, max_count: 15 };
		#[codec(index = 11)]
		pub static PersonStatementLimit: BoundedStatementAllowance =
			BoundedStatementAllowance { max_size: 100 * 1024, max_count: 30 };

		// The game clients use one request and one response statement per peer for WebRTC
		// signalling. A player can connect to up to 10 peers across two rounds, so allow
		// 20 statements of 1 KiB plus a margin of 4 statements and 4 KiB.
		//
		// Android:
		// * Statement size: https://github.com/paritytech/polkadot-android-community/blob/31990f50c9a8abad8cc8fc57f9eb3dcdd8bb0de7/feature/videogame/impl/src/main/java/io/paritytech/polkadotapp/feature_videogame_impl/service/VideoGamePeerChannel.kt#L43
		// * Connected peers: https://github.com/paritytech/polkadot-android-community/blob/31990f50c9a8abad8cc8fc57f9eb3dcdd8bb0de7/feature/videogame/impl/src/main/java/io/paritytech/polkadotapp/feature_videogame_impl/service/VideoGameSessionManager.kt#L152
		// * Channels: https://github.com/paritytech/polkadot-android-community/blob/31990f50c9a8abad8cc8fc57f9eb3dcdd8bb0de7/feature/statement-store/impl/src/main/kotlin/io/paritytech/polkadotapp/feature_statement_store_impl/domain/sessions/codec/StatementChannels.kt#L12-L14
		//
		// iOS uses the 500 KiB chat cap, but its compact SDP and batches of up to 12 ICE
		// candidates are expected to fit in 1 KiB each:
		// * Statement size: https://github.com/paritytech/polkadot-ios-community/blob/78e12f8af0b2cc3a41d683014b00847d78104fc4/polkadot-app/Modules/DIMs/DIM2/Game/GameVideo/GameVideoViewFactory.swift#L117
		// * Signal batches: https://github.com/paritytech/polkadot-ios-community/blob/78e12f8af0b2cc3a41d683014b00847d78104fc4/polkadot-app/Modules/ChatCall/Connection/PeerConnectionSignalBatcher.swift#L13-L39
		// * Connected peers: https://github.com/paritytech/polkadot-ios-community/blob/78e12f8af0b2cc3a41d683014b00847d78104fc4/polkadot-app/Modules/DIMs/DIM2/Game/Services/GameVideo/GameVideoService.swift#L244
		// * Channels: https://github.com/paritytech/polkadot-ios-community/blob/78e12f8af0b2cc3a41d683014b00847d78104fc4/Packages/MessageExchangeKit/Sources/Models/StatementChannelFactory.swift#L15-L23
		/// Per-player statement allowance for the game. Existing grants are updated during
		/// player processing.
		#[codec(index = 12)]
		pub static PlayerStatementLimit: BoundedStatementAllowance =
			BoundedStatementAllowance { max_size: 24 * 1024, max_count: 24 };
	}

	/// Bulletin destination and long-term storage allocation limits.
	#[dynamic_pallet_params]
	#[codec(index = 1)]
	pub mod bulletin_storage {
		#[codec(index = 0)]
		pub static BulletinChainLocation: Location = Location::new(1, [Parachain(BULLETIN_ID)]);
		#[codec(index = 3)]
		pub static LongTermStorageClaimsPerPeriod: u8 = 100;
		#[codec(index = 4)]
		pub static LongTermStorageCleanupLimit: u32 = 20;
		/// Long-term storage granted to a full person by each claim.
		///
		/// Each claim gives 1 MiB of long-term storage to a full person.
		/// The default limit is 100 claims per period.
		/// The claims add together. The maximum is 100 MiB per person per period.
		/// This default supports the reviewed usage model. Governance can increase this value.
		#[codec(index = 5)]
		pub static LongTermStorageAllowanceForPeople: LongTermStorageAllocation =
			LongTermStorageAllocation { transactions: 100, bytes: 1024 * 1024 };
		/// Long-term storage granted to a lite person by each claim.
		///
		/// Each claim gives 100 KiB of long-term storage to a lite person.
		/// The default limit is 100 claims per period.
		/// The claims add together. The maximum is 10 MiB per person per period.
		/// This default supports the reviewed usage model. Governance can increase this value.
		#[codec(index = 6)]
		pub static LongTermStorageAllowanceForLitePeople: LongTermStorageAllocation =
			LongTermStorageAllocation { transactions: 10, bytes: 100 * 1024 };
		#[codec(index = 7)]
		pub static BulletinTransactionStoragePalletIndex: u8 = 40;
	}

	/// Allowances bounding on aliases and identity.
	#[dynamic_pallet_params]
	#[codec(index = 2)]
	pub mod origin_restriction {
		#[codec(index = 0)]
		pub static PeopleIdentityAndAliasAllowanceMax: Balance = UNITS;
		#[codec(index = 1)]
		pub static PeopleIdentityAndAliasAllowanceRecovery: Balance = CENTS;
		#[codec(index = 2)]
		pub static LitePeopleAllowanceMax: Balance = UNITS;
		#[codec(index = 3)]
		pub static LitePeopleAllowanceRecovery: Balance = 3 * MILLICENTS;
		#[codec(index = 4)]
		pub static AccountParticipantAllowanceRecovery: Balance = 3 * MILLICENTS;
	}

	/// Lite-person registration pricing, cap and throttling.
	#[dynamic_pallet_params]
	#[codec(index = 3)]
	pub mod lite_personhood {
		#[codec(index = 0)]
		pub static RegistrationFee: Balance = 75 * UNITS;
		/// Number of lite people from which paid registrations are throttled.
		#[codec(index = 1)]
		pub static PaidRegistrationThreshold: u32 = 2_000;
		/// Length of a paid registration period in seconds.
		#[codec(index = 2)]
		pub static PaidRegistrationPeriod: u32 = SECONDS_PER_DAY;
		/// Number of paid registrations accepted per period once the threshold is reached.
		#[codec(index = 3)]
		pub static PaidRegistrationsPerPeriod: u32 = 10;
		/// Maximum number of lite people, attested and paid together.
		#[codec(index = 4)]
		pub static MaxLitePeople: u32 = 10_000;
	}

	/// Coinage deposits, coin lifetime and free unload token allowances.
	#[dynamic_pallet_params]
	#[codec(index = 4)]
	pub mod coinage {
		/// Load deposit held per loaded recycler key, in DOT.
		#[codec(index = 0)]
		pub static LoadDepositPrice: Balance = UNITS / 10;
		/// Deposit held from the creator of a sponsored instance, in DOT.
		#[codec(index = 1)]
		pub static InstanceCreationDeposit: Balance = 10 * UNITS;
		/// Number of transfers and splits after which a coin must be recycled.
		#[codec(index = 2)]
		pub static MaximumAge: u16 = 16;
		/// Free unload token budget of a person per time period, in DOT.
		#[codec(index = 3)]
		pub static UnloadTokenAllowancePerTimePeriodForPeople: Balance = 20 * UNITS;
		/// Free unload token budget of a lite person per time period, in DOT.
		#[codec(index = 4)]
		pub static UnloadTokenAllowancePerTimePeriodForLitePeople: Balance = 10 * UNITS;
		/// Upper bound on the free unload tokens per time period, whatever the unload fee.
		#[codec(index = 5)]
		pub static MaxFreeUnloadTokensPerTimePeriod: u32 = 1000;
	}
}

pub type AccountsApiAllowance =
	StatementAllowanceGetter<dynamic_params::statement_storage::AccountsApiAllowance>;
pub type NotificationAllowance =
	StatementAllowanceGetter<dynamic_params::statement_storage::NotificationAllowance>;
pub type LitePersonStatementLimit =
	StatementAllowanceGetter<dynamic_params::statement_storage::LitePersonStatementLimit>;
pub type PersonStatementLimit =
	StatementAllowanceGetter<dynamic_params::statement_storage::PersonStatementLimit>;
pub type PlayerStatementLimit =
	StatementAllowanceGetter<dynamic_params::statement_storage::PlayerStatementLimit>;

/// Statement-store slots per period, kept non-zero.
pub type StmtStoreSlotsPerPeriod =
	AtLeastOne<dynamic_params::statement_storage::StmtStoreSlotsPerPeriod>;

/// Lite statement-store slots per period, kept non-zero and within the full-person limit.
pub type LiteStmtStoreSlotsPerPeriod = AtMost<
	AtLeastOne<dynamic_params::statement_storage::LiteStmtStoreSlotsPerPeriod>,
	StmtStoreSlotsPerPeriod,
>;

/// Statement-store cleanup batch size, kept non-zero and within the benchmarked cap.
pub type StmtStoreCleanupLimit = BenchmarkMax<
	AtMost<
		AtLeastOne<dynamic_params::statement_storage::StmtStoreCleanupLimit>,
		ConstU32<STMT_STORE_CLEANUP_LIMIT_CAP>,
	>,
	ConstU32<STMT_STORE_CLEANUP_LIMIT_CAP>,
>;

/// Statement-store grace window, kept non-zero.
pub type StmtStoreGraceWindow = AtLeastOne<dynamic_params::statement_storage::StmtStoreGraceWindow>;

/// Highest valid notification slot identifier per period. Zero is valid.
pub type NotificationSlotsPerPeriod = dynamic_params::statement_storage::NotificationSlotsPerPeriod;

/// Highest valid lite notification slot identifier, kept within the full-person limit.
pub type LiteNotificationSlotsPerPeriod = AtMost<
	dynamic_params::statement_storage::LiteNotificationSlotsPerPeriod,
	NotificationSlotsPerPeriod,
>;

/// Long-term storage claims per period, kept non-zero.
pub type LongTermStorageClaimsPerPeriod =
	AtLeastOne<dynamic_params::bulletin_storage::LongTermStorageClaimsPerPeriod>;

/// Long-term storage cleanup batch size, kept non-zero and within the benchmarked cap.
pub type LongTermStorageCleanupLimit = BenchmarkMax<
	AtMost<
		AtLeastOne<dynamic_params::bulletin_storage::LongTermStorageCleanupLimit>,
		ConstU32<LONG_TERM_STORAGE_CLEANUP_LIMIT_CAP>,
	>,
	ConstU32<LONG_TERM_STORAGE_CLEANUP_LIMIT_CAP>,
>;

pub type LongTermStorageAllowanceForPeople =
	dynamic_params::bulletin_storage::LongTermStorageAllowanceForPeople;
pub type LongTermStorageAllowanceForLitePeople =
	dynamic_params::bulletin_storage::LongTermStorageAllowanceForLitePeople;

pub type PeopleIdentityAndAliasAllowanceMax =
	dynamic_params::origin_restriction::PeopleIdentityAndAliasAllowanceMax;
pub type LitePeopleAllowanceMax = dynamic_params::origin_restriction::LitePeopleAllowanceMax;

/// Recovery rates, kept non-zero.
pub type PeopleIdentityAndAliasAllowanceRecovery = AtLeast<
	dynamic_params::origin_restriction::PeopleIdentityAndAliasAllowanceRecovery,
	frame_support::traits::ConstU128<1>,
>;
pub type LitePeopleAllowanceRecovery = AtLeast<
	dynamic_params::origin_restriction::LitePeopleAllowanceRecovery,
	frame_support::traits::ConstU128<1>,
>;
pub type AccountParticipantAllowanceRecovery = AtLeast<
	dynamic_params::origin_restriction::AccountParticipantAllowanceRecovery,
	frame_support::traits::ConstU128<1>,
>;

pub type LitePersonRegistrationFee =
	AtLeast<dynamic_params::lite_personhood::RegistrationFee, ExistentialDeposit>;

/// Maximum number of lite people. Any value is valid; zero stops every lite registration.
pub type MaxLitePeople = dynamic_params::lite_personhood::MaxLitePeople;

/// Lite people count from which paid registrations are throttled. Any value is valid.
pub type LitePaidRegistrationThreshold = dynamic_params::lite_personhood::PaidRegistrationThreshold;

/// Paid lite registration period. Zero disables the paid registration throttling.
pub type LitePaidRegistrationPeriod = dynamic_params::lite_personhood::PaidRegistrationPeriod;

/// Paid lite registrations per period. Zero stops paid registrations beyond the threshold.
pub type LitePaidRegistrationsPerPeriod =
	dynamic_params::lite_personhood::PaidRegistrationsPerPeriod;

/// Coinage load deposit price, kept non-zero so sponsored loads always take some collateral (the
/// pallet's integrity test requires it).
pub type CoinageLoadDepositPrice =
	AtLeast<dynamic_params::coinage::LoadDepositPrice, frame_support::traits::ConstU128<1>>;
pub type CoinageInstanceCreationDeposit = dynamic_params::coinage::InstanceCreationDeposit;

/// Coinage maximum coin age, kept at 2 or more: a recycler unloaded into coins yields coins of
/// age 1, better to let them be transferred once before they have to be recycled.
pub type CoinageMaximumAge =
	AtLeast<dynamic_params::coinage::MaximumAge, frame_support::traits::ConstU16<2>>;
/// Free unload token allowances and cap. Zero is valid and disables free unload tokens.
pub type CoinageUnloadTokenAllowancePerTimePeriodForPeople =
	dynamic_params::coinage::UnloadTokenAllowancePerTimePeriodForPeople;
pub type CoinageUnloadTokenAllowancePerTimePeriodForLitePeople =
	dynamic_params::coinage::UnloadTokenAllowancePerTimePeriodForLitePeople;
pub type CoinageMaxFreeUnloadTokensPerTimePeriod =
	dynamic_params::coinage::MaxFreeUnloadTokensPerTimePeriod;

/// Routes each parameter key to the origin allowed to set it. Every key is listed so that a new
/// one fails to compile until routed.
pub struct DynamicParameterOrigin;
impl EnsureOriginWithArg<RuntimeOrigin, RuntimeParametersKey> for DynamicParameterOrigin {
	type Success = ();

	fn try_origin(
		origin: RuntimeOrigin,
		key: &RuntimeParametersKey,
	) -> Result<Self::Success, RuntimeOrigin> {
		use dynamic_params::{
			bulletin_storage::ParametersKey as BulletinStorageKey,
			coinage::ParametersKey as CoinageKey,
			lite_personhood::ParametersKey as LitePersonhoodKey,
			origin_restriction::ParametersKey as OriginRestrictionKey,
			statement_storage::ParametersKey as StatementStorageKey,
		};

		match key {
			// Quotas, allowances and housekeeping.
			RuntimeParametersKey::StatementStorage(
				StatementStorageKey::AccountsApiAllowance(_) |
				StatementStorageKey::NotificationAllowance(_) |
				StatementStorageKey::StmtStoreSlotsPerPeriod(_) |
				StatementStorageKey::LiteStmtStoreSlotsPerPeriod(_) |
				StatementStorageKey::StmtStoreCleanupLimit(_) |
				StatementStorageKey::StmtStoreGraceWindow(_) |
				StatementStorageKey::NotificationSlotsPerPeriod(_) |
				StatementStorageKey::LiteNotificationSlotsPerPeriod(_) |
				StatementStorageKey::LitePersonStatementLimit(_) |
				StatementStorageKey::PersonStatementLimit(_) |
				StatementStorageKey::PlayerStatementLimit(_),
			) |
			RuntimeParametersKey::BulletinStorage(
				BulletinStorageKey::LongTermStorageClaimsPerPeriod(_) |
				BulletinStorageKey::LongTermStorageCleanupLimit(_) |
				BulletinStorageKey::LongTermStorageAllowanceForPeople(_) |
				BulletinStorageKey::LongTermStorageAllowanceForLitePeople(_),
			) |
			RuntimeParametersKey::OriginRestriction(
				OriginRestrictionKey::PeopleIdentityAndAliasAllowanceMax(_) |
				OriginRestrictionKey::PeopleIdentityAndAliasAllowanceRecovery(_) |
				OriginRestrictionKey::LitePeopleAllowanceMax(_) |
				OriginRestrictionKey::LitePeopleAllowanceRecovery(_) |
				OriginRestrictionKey::AccountParticipantAllowanceRecovery(_),
			) |
			RuntimeParametersKey::LitePersonhood(
				LitePersonhoodKey::RegistrationFee(_) |
				LitePersonhoodKey::PaidRegistrationThreshold(_) |
				LitePersonhoodKey::PaidRegistrationPeriod(_) |
				LitePersonhoodKey::PaidRegistrationsPerPeriod(_) |
				LitePersonhoodKey::MaxLitePeople(_),
			) => <RootOrTechnicalMaintenance as EnsureOrigin<RuntimeOrigin>>::ensure_origin(
				origin.clone(),
			)
			.map(|_| ()),
			// Where the chain sends data, the coinage settings, what score pays out in, and which
			// account funds airdrop prizes.
			RuntimeParametersKey::BulletinStorage(
				BulletinStorageKey::BulletinChainLocation(_) |
				BulletinStorageKey::BulletinTransactionStoragePalletIndex(_),
			) |
			RuntimeParametersKey::Coinage(
				CoinageKey::LoadDepositPrice(_) |
				CoinageKey::InstanceCreationDeposit(_) |
				CoinageKey::MaximumAge(_) |
				CoinageKey::UnloadTokenAllowancePerTimePeriodForPeople(_) |
				CoinageKey::UnloadTokenAllowancePerTimePeriodForLitePeople(_) |
				CoinageKey::MaxFreeUnloadTokensPerTimePeriod(_),
			) => frame_system::ensure_root(origin.clone()),
		}
		.map_err(|_| origin)
	}

	#[cfg(feature = "runtime-benchmarks")]
	fn try_successful_origin(_key: &RuntimeParametersKey) -> Result<RuntimeOrigin, ()> {
		Ok(RuntimeOrigin::root())
	}
}

impl pallet_parameters::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type RuntimeParameters = RuntimeParameters;
	type AdminOrigin = DynamicParameterOrigin;
	type WeightInfo = weights::pallet_parameters::WeightInfo<Runtime>;
}

#[cfg(feature = "runtime-benchmarks")]
impl Default for RuntimeParameters {
	fn default() -> Self {
		RuntimeParameters::StatementStorage(
			dynamic_params::statement_storage::Parameters::StmtStoreSlotsPerPeriod(
				dynamic_params::statement_storage::StmtStoreSlotsPerPeriod,
				None,
			),
		)
	}
}
