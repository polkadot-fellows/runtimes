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

use super::{
	assets::hollar::HollarFromHydration, AccountId, AccumulateForward, AllPalletsWithSystem,
	AssetRate, Assets as AssetsPallet, Balance, Balances, CollatorSelection,
	DotWeightToFee as WeightToFee, ParachainInfo, ParachainSystem, PolkadotXcm, Runtime,
	RuntimeCall, RuntimeEvent, RuntimeHoldReason, RuntimeOrigin, XcmpQueue,
};
use crate::{TransactionByteFee, CENTS};
use assets_common::matching::RemoteAssetFromLocation;
use cumulus_primitives_utility::TakeFirstAssetTrader;
use frame_support::{
	parameter_types,
	traits::{
		fungible::HoldConsideration,
		tokens::{
			imbalance::{ResolveAssetTo, ResolveTo},
			ConversionToAssetBalance,
		},
		ConstU32, Contains, Equals, Everything, LinearStoragePrice, Nothing,
	},
};
use frame_system::EnsureRoot;
use pallet_xcm::{AuthorizedAliasers, XcmPassthrough};
use parachains_common::{
	xcm_config::{
		AliasAccountId32FromSiblingSystemChain, AllSiblingSystemParachains,
		AssetFeeAsExistentialDepositMultiplier, ConcreteAssetFromSystem,
		ParentRelayOrSiblingParachains, RelayOrOtherSystemParachains,
	},
	TREASURY_PALLET_ID,
};
use polkadot_parachain_primitives::primitives::Sibling;
use polkadot_runtime_constants::{fellowship::IsFellowshipVoice, system_parachain};
use sp_runtime::traits::AccountIdConversion;
use xcm::latest::prelude::*;
use xcm_builder::{
	AccountId32Aliases, AliasChildLocation, AliasOriginRootUsingFilter,
	AllowExplicitUnpaidExecutionFrom, AllowKnownQueryResponses, AllowSubscriptionsFrom,
	AllowTopLevelPaidExecutionFrom, DenyReserveTransferToRelayChain, DenyThenTry,
	DescribeAllTerminal, DescribeFamily, DescribeTerminus, EnsureXcmOrigin,
	FrameTransactionalProcessor, FungibleAdapter, FungiblesAdapter, HashedDescription, IsConcrete,
	LocationAsSuperuser, NoChecking, ParentIsPreset, RelayChainAsNative, SendXcmFeeToAccount,
	SiblingParachainAsNative, SiblingParachainConvertsVia, SignedAccountId32AsNative,
	SignedToAccountId32, SovereignSignedViaLocation, StartsWith, TakeWeightCredit,
	TrailingSetTopicAsId, UsingComponents, WeightInfoBounds, WithComputedOrigin, WithUniqueTopic,
	XcmFeeManagerFromComponents,
};
use xcm_executor::{
	traits::{AssetExchange, ConvertLocation},
	AssetsInHolding, XcmExecutor,
};

pub use system_parachains_constants::polkadot::locations::{
	AssetHubLocation, AssetHubPlurality, RelayChainLocation,
};

parameter_types! {
	pub const RootLocation: Location = Location::here();
	pub const RelayLocation: Location = Location::parent();
	pub const RelayNetwork: Option<NetworkId> = Some(NetworkId::Polkadot);
	pub RelayChainOrigin: RuntimeOrigin = cumulus_pallet_xcm::Origin::Relay.into();
	pub UniversalLocation: InteriorLocation =
		[GlobalConsensus(RelayNetwork::get().unwrap()), Parachain(ParachainInfo::parachain_id().into())].into();
	pub const MaxInstructions: u32 = 100;
	pub const MaxAssetsIntoHolding: u32 = 64;
	pub FellowshipLocation: Location = Location::new(1, Parachain(system_parachain::COLLECTIVES_ID));
	/// The asset ID for the asset that we use to pay for message delivery fees. Just DOT.
	pub FeeAssetId: AssetId = AssetId(RelayLocation::get());
	/// The base fee for the message delivery fees.
	pub const BaseDeliveryFee: u128 = CENTS.saturating_mul(3);
	// TODO: replace this with DAP account (for collecting fees) #1137
	pub TreasuryAccount: AccountId = TREASURY_PALLET_ID.into_account_truncating();
	pub CheckingAccount: AccountId = PolkadotXcm::check_account();
	pub RelayTreasuryLocation: Location =
		(Parent, PalletInstance(polkadot_runtime_constants::TREASURY_PALLET_ID)).into();
	// TODO: replace this with DAP account (for collecting fees) #1137
	pub RelayTreasuryPalletAccount: AccountId =
		LocationToAccountId::convert_location(&RelayTreasuryLocation::get())
			.unwrap_or(TreasuryAccount::get());
	// TODO: replace this with DAP account (for collecting fees) #1137
	pub StakingPot: AccountId = CollatorSelection::account_id();
	pub AccumulateForwardLocation: Location =
		AccountId32 { network: None, id: AccumulateForward::accumulation_account().into() }.into();
}

pub type PriceForParentDelivery = polkadot_runtime_common::xcm_sender::ExponentialPrice<
	FeeAssetId,
	BaseDeliveryFee,
	TransactionByteFee,
	ParachainSystem,
>;

pub type PriceForSiblingParachainDelivery = polkadot_runtime_common::xcm_sender::ExponentialPrice<
	FeeAssetId,
	BaseDeliveryFee,
	TransactionByteFee,
	XcmpQueue,
>;

/// Type for specifying how a `Location` can be converted into an `AccountId`.
///
/// This is used when determining ownership of accounts for asset transacting and when attempting to
/// use XCM `Transact` in order to determine the dispatch Origin.
pub type LocationToAccountId = (
	// The parent (Relay-chain) origin converts to the parent `AccountId`.
	ParentIsPreset<AccountId>,
	// Sibling parachain origins convert to AccountId via the `ParaId::into`.
	SiblingParachainConvertsVia<Sibling, AccountId>,
	// Straight up local `AccountId32` origins just alias directly to `AccountId`.
	AccountId32Aliases<RelayNetwork, AccountId>,
	// Here/local root location to `AccountId`.
	HashedDescription<AccountId, DescribeTerminus>,
	// Foreign locations alias into accounts according to a hash of their standard description.
	HashedDescription<AccountId, DescribeFamily<DescribeAllTerminal>>,
);

/// Means for transacting the native currency on this chain.
pub type FungibleTransactor = FungibleAdapter<
	// Use this implementation of `fungible::*`.
	Balances,
	// Use this currency when it is a fungible asset matching the given location or name:
	IsConcrete<RelayLocation>,
	// Convert an XCM `Location` into a local account ID:
	LocationToAccountId,
	// Our chain's account ID type (we can't get away without mentioning it explicitly):
	AccountId,
	// We don't track any teleports of `Balances`.
	(),
>;

/// Matches every asset that comes from outside, i.e. everything held in the `Assets` pallet.
pub type ForeignAssetsMatcher =
	assets_common::ForeignAssetsConvertedConcreteId<(), Balance, Location>;

/// Means for transacting other fungible tokens on this chain.
pub type FungiblesTransactor = FungiblesAdapter<
	// Use this implementation of `fungibles::*`.
	AssetsPallet,
	// Match everything that comes from outside.
	ForeignAssetsMatcher,
	// Convert an XCM `Location` into a local account ID.
	LocationToAccountId,
	// Our chain's account ID type (we can't get away without mentioning it explicitly):
	AccountId,
	// No checking.
	NoChecking,
	// We still need to specify the checking account.
	CheckingAccount,
>;

/// This is the type we use to convert an (incoming) XCM origin into a local `Origin` instance,
/// ready for dispatching a transaction with XCM's `Transact`.
///
/// There is an `OriginKind` that can bias the kind of local `Origin` it will become.
pub type XcmOriginToTransactDispatchOrigin = (
	// Sovereign account converter; this attempts to derive an `AccountId` from the origin location
	// using `LocationToAccountId` and then turn that into the usual `Signed` origin. Useful for
	// foreign chains who want to have a local sovereign account on this chain that they control.
	SovereignSignedViaLocation<LocationToAccountId, RuntimeOrigin>,
	// Native converter for Relay-chain (Parent) location; will convert to a `Relay` origin when
	// recognized.
	RelayChainAsNative<RelayChainOrigin, RuntimeOrigin>,
	// Native converter for sibling Parachains; will convert to a `SiblingPara` origin when
	// recognized.
	SiblingParachainAsNative<cumulus_pallet_xcm::Origin, RuntimeOrigin>,
	// AssetHub or Relay can execute as root (based on: https://github.com/polkadot-fellows/runtimes/issues/651).
	// This will allow them to issue a transaction from the Root origin.
	LocationAsSuperuser<(Equals<RelayChainLocation>, Equals<AssetHubLocation>), RuntimeOrigin>,
	// Native signed account converter; this just converts an `AccountId32` origin into a normal
	// `RuntimeOrigin::Signed` origin of the same 32-byte value.
	SignedAccountId32AsNative<RelayNetwork, RuntimeOrigin>,
	// XCM origins can be represented natively under the XCM pallet's `Xcm` origin.
	XcmPassthrough<RuntimeOrigin>,
);

pub struct LocalPlurality;
impl Contains<Location> for LocalPlurality {
	fn contains(location: &Location) -> bool {
		matches!(location.unpack(), (0, [Plurality { .. }]))
	}
}

pub struct ParentOrParentsPlurality;
impl Contains<Location> for ParentOrParentsPlurality {
	fn contains(location: &Location) -> bool {
		matches!(location.unpack(), (1, []) | (1, [Plurality { .. }]))
	}
}

/// A location matching the Core Technical Fellowship.
pub type FellowsPlurality = IsFellowshipVoice<FellowshipLocation>;

pub type Barrier = TrailingSetTopicAsId<
	DenyThenTry<
		DenyReserveTransferToRelayChain,
		(
			// Allow local users to buy weight credit.
			TakeWeightCredit,
			// Expected responses are OK.
			AllowKnownQueryResponses<PolkadotXcm>,
			WithComputedOrigin<
				(
					// If the message is one that immediately attempts to pay for execution, then
					// allow it.
					AllowTopLevelPaidExecutionFrom<Everything>,
					// Parent and its pluralities (i.e. governance bodies) get free execution.
					AllowExplicitUnpaidExecutionFrom<
						(
							ParentOrParentsPlurality,
							FellowsPlurality,
							Equals<RelayTreasuryLocation>,
							Equals<AssetHubLocation>,
							AssetHubPlurality,
						),
						// Barriers run before any fee is taken: this must stay computation-only.
						// Do not pass `TrustedAliasers` here.
						CheapTrustedAliasers,
					>,
					// Subscriptions for version tracking are OK.
					AllowSubscriptionsFrom<ParentRelayOrSiblingParachains>,
				),
				UniversalLocation,
				ConstU32<8>,
			>,
		),
	>,
>;

/// Locations that will not be charged fees in the executor, neither for execution nor delivery. We
/// only waive fees for system functions, which these locations represent.
pub type WaivedLocations = (
	Equals<RootLocation>,
	RelayOrOtherSystemParachains<AllSiblingSystemParachains, Runtime>,
	Equals<RelayTreasuryLocation>,
	FellowsPlurality,
	LocalPlurality,
	// Forwards of accumulated dust and identity slashes to the DAP.
	Equals<AccumulateForwardLocation>,
);

/// Aliasing rules that are pure computation, so the `AllowExplicitUnpaidExecutionFrom` barrier can
/// evaluate them before any fee is charged.
///
/// Do not add storage-reading filters here: the barrier calls this once per `AliasOrigin` (up to 5)
/// on keys the message chooses, and may then reject the message without taking a fee. That is why
/// `AuthorizedAliasers` belongs to [`TrustedAliasers`] alone.
///
/// - Allow any origin to alias into a child sub-location (equivalent to DescendOrigin),
/// - Allow same accounts to alias into each other across system chains,
/// - Allow AssetHub root to alias into anything.
pub type CheapTrustedAliasers = (
	AliasChildLocation,
	AliasAccountId32FromSiblingSystemChain,
	AliasOriginRootUsingFilter<AssetHubLocation, Everything>,
);

/// Defines origin aliasing rules for this chain, used by `xcm_executor::Config::Aliasers` at
/// execution time: everything in [`CheapTrustedAliasers`], plus origins explicitly authorized by
/// the alias target location.
pub type TrustedAliasers = (CheapTrustedAliasers, AuthorizedAliasers<Runtime>);

/// The asset transactors responsible for handling assets in XCM.
pub type AssetTransactors = (FungibleTransactor, FungiblesTransactor);

pub type WeightToNativeFee = WeightToFee<Runtime>;

/// Prices weight in any asset that governance registered a rate for in `pallet-asset-rate`.
///
/// The weight is first priced in DOT, then converted to the asset at the registered rate. Assets
/// without a rate are rejected, which makes the trader fall through to the next component.
pub type WeightToAssetRateFee =
	AssetFeeAsExistentialDepositMultiplier<Runtime, WeightToNativeFee, AssetRate, ()>;

/// Buys XCM execution weight with any asset governance registered a rate for, taking it in kind
/// at that rate.
///
/// The fee is deposited *in that asset* into [`StakingPot`], and a deposit that fails is burned
/// rather than refunded. `pallet-assets` refuses to open an account for an asset that is not
/// `is_sufficient` in an account with no provider reference, and refuses any deposit below the
/// asset's `min_balance`. So a rated asset must be registered `is_sufficient = true` with a
/// `min_balance` no larger than the smallest fee, or [`StakingPot`] must be given the asset — or
/// the existential deposit in DOT — before the rate is registered.
pub type AssetRateTrader = TakeFirstAssetTrader<
	AccountId,
	WeightToAssetRateFee,
	ForeignAssetsMatcher,
	AssetsPallet,
	ResolveAssetTo<StakingPot, AssetsPallet>,
>;

/// All ways of paying for execution fees via XCM: DOT, or any asset with a rate registered in
/// `pallet-asset-rate` (HOLLAR being the first such asset).
pub type Traders = (
	UsingComponents<
		WeightToNativeFee,
		RelayLocation,
		AccountId,
		Balances,
		ResolveTo<StakingPot, Balances>,
	>,
	AssetRateTrader,
);

/// Lets delivery fees, which are priced in DOT, be paid in any asset governance registered a rate
/// for in `pallet-asset-rate`, at that rate.
///
/// Like [`AssetRateTrader`], the fee is taken in kind instead of being swapped: `exchange_asset`
/// hands the given asset back as is once it covers the rated price of the wanted DOT, and the
/// `FeeManager` deposits it into [`RelayTreasuryPalletAccount`]. So only minimal exchanges are
/// supported, and an `ExchangeAsset` instruction routed here leaves the holding unchanged.
pub struct AssetRateFeeExchanger;

impl AssetRateFeeExchanger {
	/// The amount of the rated `asset` that is worth `dot`.
	fn rated_price(asset: &AssetId, dot: &Asset) -> Option<u128> {
		let relay_location = RelayLocation::get();
		let Asset { id: AssetId(dot_id), fun: Fungible(amount) } = dot else { return None };
		if *dot_id != relay_location || asset.0 == relay_location {
			return None;
		}
		AssetRate::to_asset_balance(*amount, asset.0.clone()).ok()
	}
}

impl AssetExchange for AssetRateFeeExchanger {
	fn exchange_asset(
		_origin: Option<&Location>,
		give: AssetsInHolding,
		want: &Assets,
		maximal: bool,
	) -> Result<AssetsInHolding, AssetsInHolding> {
		let covers_price = !maximal &&
			give.len() == 1 &&
			match (give.fungible_assets_iter().next(), want.inner().as_slice()) {
				(Some(Asset { id, fun: Fungible(given) }), [wanted]) =>
					Self::rated_price(&id, wanted).is_some_and(|price| given >= price),
				_ => false,
			};
		if covers_price {
			Ok(give)
		} else {
			Err(give)
		}
	}

	fn quote_exchange_price(give: &Assets, want: &Assets, maximal: bool) -> Option<Assets> {
		let (rated, dot) = match (give.inner().as_slice(), want.inner().as_slice(), maximal) {
			// How much of the rated asset buys the wanted DOT.
			([rated], [dot], false) => (rated, dot),
			// How much of the rated asset the given DOT is worth.
			([dot], [rated], true) => (rated, dot),
			_ => return None,
		};
		Self::rated_price(&rated.id, dot).map(|price| (rated.id.clone(), price).into())
	}
}

/// Reserve transfers this chain accepts:
///
/// - HOLLAR from Hydration, which issues it; and
/// - assets *native to Asset Hub* — the ones its trust backed `Assets` and pool instances issue —
///   sent from Asset Hub.
///
/// Broad-ish reserve trust is still paired with a narrow registry: `pallet-assets` here has
/// `CreateOrigin = EnsureNever`, so an incoming asset is only ever credited if root already
/// registered it locally.
pub type TrustedReserves =
	(HollarFromHydration, RemoteAssetFromLocation<StartsWith<AssetHubLocation>, AssetHubLocation>);

pub struct XcmConfig;
impl xcm_executor::Config for XcmConfig {
	type RuntimeCall = RuntimeCall;
	type XcmSender = XcmRouter;
	type AssetTransactor = AssetTransactors;
	type OriginConverter = XcmOriginToTransactDispatchOrigin;
	type IsReserve = TrustedReserves;
	/// Only allow teleportation of DOT.
	type IsTeleporter = ConcreteAssetFromSystem<RelayLocation>;
	type UniversalLocation = UniversalLocation;
	type Barrier = Barrier;
	type Weigher = WeightInfoBounds<
		crate::weights::xcm::PeoplePolkadotXcmWeight<RuntimeCall>,
		RuntimeCall,
		MaxInstructions,
	>;
	type Trader = Traders;
	type ResponseHandler = PolkadotXcm;
	type AssetTrap = PolkadotXcm;
	type SubscriptionService = PolkadotXcm;
	type PalletInstancesInfo = AllPalletsWithSystem;
	type MaxAssetsIntoHolding = MaxAssetsIntoHolding;
	type AssetLocker = ();
	type AssetExchanger = AssetRateFeeExchanger;
	type FeeManager = XcmFeeManagerFromComponents<
		WaivedLocations,
		SendXcmFeeToAccount<AssetTransactors, RelayTreasuryPalletAccount>,
	>;
	type MessageExporter = ();
	type UniversalAliases = Nothing;
	type CallDispatcher = RuntimeCall;
	type SafeCallFilter = Everything;
	type Aliasers = TrustedAliasers;
	type TransactionalProcessor = FrameTransactionalProcessor;
	type HrmpNewChannelOpenRequestHandler = ();
	type HrmpChannelAcceptedHandler = ();
	type HrmpChannelClosingHandler = ();
	type XcmRecorder = PolkadotXcm;
	type XcmEventEmitter = PolkadotXcm;
}

/// Converts a local signed origin into an XCM `Location`. Forms the basis for local origins
/// sending/executing XCMs.
pub type LocalSignedOriginToLocation = SignedToAccountId32<RuntimeOrigin, AccountId, RelayNetwork>;

/// The means for routing XCM messages which are not for local execution into the right message
/// queues.
pub type XcmRouter = WithUniqueTopic<(
	// Two routers - use UMP to communicate with the relay chain:
	cumulus_primitives_utility::ParentAsUmp<ParachainSystem, PolkadotXcm, PriceForParentDelivery>,
	// ..and XCMP to communicate with the sibling chains.
	XcmpQueue,
)>;

parameter_types! {
	pub const DepositPerItem: Balance = crate::system_para_deposit(1, 0);
	pub const DepositPerByte: Balance = crate::system_para_deposit(0, 1);
	pub const AuthorizeAliasHoldReason: RuntimeHoldReason =
		RuntimeHoldReason::PolkadotXcm(pallet_xcm::HoldReason::AuthorizeAlias);
}

impl pallet_xcm::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	// Any local signed origin can send XCM messages.
	type SendXcmOrigin = EnsureXcmOrigin<RuntimeOrigin, LocalSignedOriginToLocation>;
	type XcmRouter = XcmRouter;
	// Any local signed origin can execute XCM messages.
	type ExecuteXcmOrigin = EnsureXcmOrigin<RuntimeOrigin, LocalSignedOriginToLocation>;
	type XcmExecuteFilter = Everything;
	type XcmExecutor = XcmExecutor<XcmConfig>;
	type XcmTeleportFilter = Everything;
	type XcmReserveTransferFilter = Nothing; // This parachain is not meant as a reserve location.
	type Weigher = WeightInfoBounds<
		crate::weights::xcm::PeoplePolkadotXcmWeight<RuntimeCall>,
		RuntimeCall,
		MaxInstructions,
	>;
	type UniversalLocation = UniversalLocation;
	type RuntimeOrigin = RuntimeOrigin;
	type RuntimeCall = RuntimeCall;
	const VERSION_DISCOVERY_QUEUE_SIZE: u32 = 100;
	type AdvertisedXcmVersion = pallet_xcm::CurrentXcmVersion;
	type Currency = Balances;
	type CurrencyMatcher = ();
	type TrustedLockers = ();
	type SovereignAccountOf = LocationToAccountId;
	type MaxLockers = ConstU32<8>;
	type WeightInfo = crate::weights::pallet_xcm::WeightInfo<Runtime>;
	type AdminOrigin = EnsureRoot<AccountId>;
	type MaxRemoteLockConsumers = ConstU32<0>;
	type RemoteLockConsumerIdentifier = ();
	// xcm_executor::Config::Aliasers includes pallet_xcm::AuthorizedAliasers.
	type AuthorizedAliasConsideration = HoldConsideration<
		AccountId,
		Balances,
		AuthorizeAliasHoldReason,
		LinearStoragePrice<DepositPerItem, DepositPerByte, Balance>,
	>;
}

impl cumulus_pallet_xcm::Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type XcmExecutor = XcmExecutor<XcmConfig>;
}

/// Simple conversion of `u32` into an `AssetId` for use in benchmarking.
pub struct XcmBenchmarkHelper;
#[cfg(feature = "runtime-benchmarks")]
impl pallet_assets::BenchmarkHelper<Location, ()> for XcmBenchmarkHelper {
	fn create_asset_id_parameter(id: u32) -> Location {
		Location::new(1, Parachain(id))
	}
	fn create_reserve_id_parameter(_id: u32) {}
}

#[test]
fn treasury_pallet_account_not_none() {
	assert_eq!(
		RelayTreasuryPalletAccount::get(),
		LocationToAccountId::convert_location(&RelayTreasuryLocation::get()).unwrap()
	)
}
