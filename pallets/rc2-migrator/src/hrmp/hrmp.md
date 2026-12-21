# HRMP migration

HRMP stays on the Relay Chain; after the migration only its deposits are held elsewhere, on the Coretime chain by `pallet-hrmp-para`. This stage sends every deposit the Relay Chain records, one record per channel or open request with what each side pays, so that `pallet-hrmp-para` holds what the records say. The balance itself travelled with the accounts stage, as an `HrmpDeposit` hold on the para's sibling account.

The `HrmpOngoing` blocks walk the open requests, then the channels, from a cursor (`HrmpKey`).

| Case | Sent |
|------|------|
| Open request (`HrmpOpenChannelRequests`) | The sender's recorded deposit, and once confirmed the recipient's: the configured value, unless a system para is involved. |
| Open channel (`HrmpChannels`) | Each side's recorded deposit; a system para's is zero. |
| Channel with a pending close request, or channel or open request of a para being offboarded | Nothing: the accounts stage refunded its deposits. |
| Channel or open request where neither side pays | Nothing. |

The amounts are the ones the accounts stage indexed the reserves with, so the `HrmpDeposit` holds cover them.

## Session boundaries

`hrmp` opens, closes and cleans up channels at session boundaries only. The migration should avoid crossing a session boundary, but the risk is limited, only release of `hrmp` deposit may be missed and stay held on the Coretime chain, which governance can later free.

## On the Coretime chain

`receive_hrmp_deposits` takes each record in its own transaction and, for each side that pays, hands it to `pallet-hrmp-para` (`ReceiveMigratedDeposits`), which moves the balance from the para's `HrmpDeposit` hold to its own so that the side holds its amount. Free balance is never touched: if the `HrmpDeposit` hold is short, the side holds what there is and the shortfall is reported as a defect. A failure is rolled back and logged, the batch continues; governance can reconcile after the migration. Since a side is set rather than added to, a deposit delivered twice, after a rewind, is correctly held once, and what a side holds in excess goes back under the `HrmpDeposit` hold.
