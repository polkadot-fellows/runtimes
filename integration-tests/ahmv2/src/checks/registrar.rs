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

//! Checks of the registrar stage.

use crate::{
	checks::{ParaMigrationCheck, RcMigrationCheck},
	mock::{network, AssetHubPara, CoretimePara},
};
use migrator_types::translate_destination;
use polkadot_runtime_common::paras_registrar;
use sp_runtime::AccountId32;

type Rc = network::relay::Runtime;
type Ct = network::ct::Runtime;

/// Each `paras_registrar` record before the migration: para id, manager on the Coretime chain and
/// deposit.
pub type RcParasPre = Vec<(u32, AccountId32, u128)>;

/// Every `paras_registrar` record leaves the Relay Chain and arrives on the Coretime chain.
pub struct RegistrarChecker;

impl RcMigrationCheck for RegistrarChecker {
	type RcPrePayload = RcParasPre;
	type RcPostPayload = ();

	fn pre_check() -> Self::RcPrePayload {
		let paras: RcParasPre = paras_registrar::Paras::<Rc>::iter()
			.map(|(id, info)| (id.into(), translate_destination(&info.manager), info.deposit))
			.collect();
		assert!(!paras.is_empty(), "the snapshot has no paras to check");
		paras
	}

	fn post_check(_: &Self::RcPrePayload) -> Self::RcPostPayload {
		assert_eq!(paras_registrar::Paras::<Rc>::iter().count(), 0, "paras left behind");
	}
}

impl ParaMigrationCheck<CoretimePara> for RegistrarChecker {
	type RcPrePayload = RcParasPre;
	type RcPostPayload = ();
	type PrePayload = ();

	fn pre_check(_: &Self::RcPrePayload) -> Self::PrePayload {}

	// TODO(ahm-v2): check the paras in `RegistrarPara` once it is in the runtime. Until then the
	// registrar refuses every para, so each one is parked as it arrived.
	fn post_check(rc_pre: &Self::RcPrePayload, _: &Self::RcPostPayload, _: Self::PrePayload) {
		for (para_id, manager, deposit) in rc_pre {
			let parked = pallet_ct_migrator::FailedParas::<Ct>::get(para_id)
				.unwrap_or_else(|| panic!("para {para_id} did not arrive"));
			assert_eq!((&parked.manager, parked.deposit), (manager, *deposit), "para {para_id}");
		}
		assert_eq!(pallet_ct_migrator::FailedParas::<Ct>::iter().count(), rc_pre.len());
	}
}

impl ParaMigrationCheck<AssetHubPara> for RegistrarChecker {
	type RcPrePayload = RcParasPre;
	type RcPostPayload = ();
	type PrePayload = ();

	fn pre_check(_: &Self::RcPrePayload) -> Self::PrePayload {}

	fn post_check(_: &Self::RcPrePayload, _: &Self::RcPostPayload, _: Self::PrePayload) {}
}
