# Account migration

Every account is withdrawn and split by destination: deposits go to the Coretime chain as holds, free balance is teleported to Asset Hub. The migration ends with zero DOT on the Relay Chain; the few accounts a later stage handles are listed below with that stage.

## What is on the Relay Chain

One row per case; `tests::migrate_one_account_per_case` runs one account per row.

### Balances

Every deposit on the Relay Chain is an unnamed reserve. When the stage starts, the deposits the pallets record are indexed per account (`ExpectedReserves`), and each account's reserve is attributed in the order of the rows below; a reserve that covers less than the records goes to the deposits that continue first.

| Case | Rule |
|------|------|
| Free balance | Burned here, teleported to Asset Hub as free balance of the same account. |
| Registrar deposit, reserved on the para manager (`paras_registrar::Paras`). A record can say more than the manager has reserved. | A `RegistrarDeposit` hold on the Coretime chain, up to what is reserved. A buffer of free balance (`CtFreeBuffer`) goes with it, so the manager can pay fees there; a remainder below the existential deposit follows too instead of being teleported. |
| HRMP channel deposit, reserved on the para sovereign (`hrmp::HrmpChannels`) | An `HrmpDeposit` hold under the para's sibling account, with the same buffer and rounding. A channel with a pending close request, or with a para that is being offboarded, is returning its deposits anyway: refunded, they leave as free balance. |
| HRMP open-channel request deposit, reserved on the sender and, once accepted, the recipient (`hrmp::HrmpOpenChannelRequests`) | Same as a channel deposit, refunded as well when one of its paras is being offboarded. The recipient's is reserved at the active configuration's value and only recorded once the channel opens, so it is indexed at that value. |
| Proxy deposit, reserved on the delegator; a pure proxy's deposit is reserved on the account that created it, and what a later change of its set adds on the pure (`pallet_proxy::Proxies`) | A set with at least one permission that has a meaning on the Coretime chain (the runtime decides which, with `TryFrom<ProxyType> for PortableProxyType`) continues there as a `ProxyDeposit` hold, buffer and rounding as above. A set with none is refunded: it leaves as free balance, reported with `DepositRefunded`. A pure proxy's deposit is refunded where it is reserved: to the pure what the pure reserves of it, the rest to its creator, the `Any` delegate of a delegator that never signed; the pure's entry is recreated without one. On Polkadot nearly every pure's record already says 0 (AHM v1 moved the creators' deposits to Asset Hub), and the few that record a deposit reserve it on the pure. |
| Proxy announcement deposit, reserved on the announcer (`pallet_proxy::Announcements`) | Announcements are not migrated. Refunded, reported with `DepositRefunded`. |
| Multisig operation deposit, reserved on the depositor (`pallet_multisig::Multisigs`) | The operation cannot complete on a retired chain. Refunded, reported with `DepositRefunded`. |
| Reserved balance that no deposit record explains | An `UnattributedReserve` hold on the Coretime chain, parked there for governance to look at. Reported with `UnattributedReserve`. On Polkadot this is about 600 DOT, nearly all on the system paras' sovereigns. |
| Named holds: preimage deposits, and leftovers from pallets that left the Relay Chain in AHM v1 (`DelegatedStaking`) | Preimage deposits are released when the stage starts, through the preimage pallet: nothing dispatches a preimage here after the migration. An unrequested blob is removed, a requested one stays. Any other named hold is released when the account is withdrawn. Both leave as free balance. |
| Locks and freezes | None are expected: the pallets that set them left in AHM v1. A leftover is released when the account is withdrawn and leaves as free balance. |

### Accounts with a rule of their own

| Case | Rule |
|------|------|
| Para sovereign accounts, `para…` | Translated to the para's sibling account, `sibl…`, its address on Asset Hub and the Coretime chain. Otherwise like any account: deposits and the buffer to the Coretime chain, free balance to Asset Hub. |
| Sovereign accounts of system paras | Translated like any para, except Asset Hub's own free balance: translated, it would land on an account nothing on Asset Hub controls, so it goes to `SweepBeneficiary`. |
| Sibling-format accounts, `sibl…` | Pass through: the same bytes are that para's sovereign on Asset Hub. |
| Pure proxies: never signed, and have an `Any` delegate | The whole balance goes to the Coretime chain as free balance: the delegate keeps control only where the definitions are recreated. |
| Accounts another pallet references (validators' session keys) | Drained to a zero-balance shell: the record stays, the balance leaves like any other. Reported with `AccountShellDrained`. |
| The runtime's `SweptAccounts`: its pots | Left for Sweep, which sends each pot's balance to `SweepBeneficiary` on Asset Hub. The list includes pots of pallets that have since been removed or renamed, such as Polkadot's `dap/satl`. Only these accounts are pots, not every `modl...` address: anyone can create an address with that prefix. |
| Accounts below the existential deposit | Not withdrawn here. Sweep Dust burns all of it, deposits included. Dust of at least Asset Hub's existential deposit goes to its owner there; the rest, and a pure proxy's, goes to `SweepBeneficiary`. The account is then removed if at most one provider reference keeps it. One with more providers, or with a consumer or sufficient reference, stays, empty. |
| The migration manager | Pays for the calls that drive the migration. The Reap Manager stage handles its balance after Cool Off. |

Issuance that no account holds is not an account. The stage adds up the free and reserved balance of every account it visits, deferred ones included, before withdrawing it. TI Correction burns what the total issuance at the start of the walk exceeds that sum by (`RcIssuanceAudit`).

An account that cannot be withdrawn is left as it was and reported with `AccountNotWithdrawn`; a rewind to `AccountsInit` retries it. The migration pauses at `AccountsDone` when any account was left, before the proxy stage removes the records a retry reads; `resume_migration` goes on without those accounts.

## On the Coretime chain

`receive_accounts` mints each account and places its holds, each account in a transaction of its own. An account that fails is rolled back and parked in `FailedAccounts`; the rest of the batch continues. `CtMintedTotal` counts what was minted, to reconcile against what the Relay Chain burned.
