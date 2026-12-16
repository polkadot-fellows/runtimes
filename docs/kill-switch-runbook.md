# Kill switch runbook (Asset Hub Polkadot and Kusama)

What to do when something on Asset Hub Polkadot gets paused through the kill switch
(`pallet-kill-switch`), who does what, and how long each step is expected to take. Asset Hub
Kusama works the same way, except for where the origins come from, see
[Asset Hub Kusama](#asset-hub-kusama).

> Draft. The Fellowship and fix times below come from past fix referenda.

## What can be paused

These groups:

| Group            | What it stops                                                     |
| ---------------- | ----------------------------------------------------------------- |
| `PsmMint`        | minting through the PSM, redeeming keeps working                  |
| `PsmRedeem`      | redeeming through the PSM                                         |
| `Swaps`          | asset conversion swaps and liquidity changes, Snowbridge tips     |
| `AssetTransfers` | transfers of local and foreign assets and LP tokens, new XCM aliases |
| `XcmTransfers`   | outgoing XCM transfers, new XCM aliases                           |
| `Staking`        | staking and pool payouts, bonding, unbonding and withdrawals      |

`Swaps`, `AssetTransfers` and `XcmTransfers` also pause local XCM `execute`, since it can do
the same things. Pause `PsmMint` first: it stops new supply and leaves holders a way out.

PSMs also have their own circuit breaker, `Psm::set_asset_status`, set per collateral by that
PSM's emergency admin. For a problem with one collateral: pause `PsmMint` first, since it's fast
and covers every PSM, then have the emergency admin set `MintingDisabled` on the bad collateral,
then lift the pause so the other collaterals work again. Today there's one PSM, dotUSD's: its
full admin is Root and its emergency admin is the ProsperityEmergency track, and its collateral is
USDT (as of December 2026). Each PSM picks its own admins though, and asset owners can create
PSMs without permission, so for those governance has no breaker and the kill switch is the only
lever. Check who a PSM's emergency admin is before relying on it.

`Staking` only delays things: unbonding takes 28 days anyway and rewards stay claimable for 84
eras. But a pause of N days loses the unclaimed rewards of every era that was older than 84 − N
eras when it started, so keep it short. Slashes still apply during a `Staking` pause, and
`apply_slash` can never be paused: staking applies slashes in its era hook anyway, and unapplied
slashes block every staker's withdrawals.

DOT isn't in any group. Pausing DOT transfers would all but freeze the chain, so it's a decision
for the Fellowship or Root, call by call. During an `XcmTransfers` pause DOT can't leave over XCM,
and `execute` is paused by three groups, but local DOT transfers keep working.

A group only covers the calls in it. Liquidity calls can send assets to another account, so to
stop all movement through the pools, pause `Swaps` and `AssetTransfers` together.

Every level can also pause a single call on its own, which is the most targeted pause, including a
call that's in no group, so an incident outside the groups can be paused too. A call counts the
cooldowns of the groups it's in, so a group on cooldown can't be paused call by call.

Some calls can never be paused: governance, the kill switch itself, XCM `send`, and calls that
other system chains drive over XCM. The full lists are `never_pausable_pallets()` and
`never_pausable_calls()` in `system-parachains/asset-hubs/asset-hub-polkadot/src/kill_switch.rs`.

Paused calls are blocked for signed extrinsics and for XCM `Transact`. These paths keep working
during a pause:

- the precompiles, called directly or from a contract
- incoming XCM that deposits, withdraws or swaps assets (`ExchangeAsset`), including XCM from
  another chain acting as a local account through an alias that account set up earlier
- swaps used to pay transaction fees in a pool asset

If the problem can be reached through one of them, a pause alone won't stop it. Raise it with the
Fellowship right away. Anything only Root can do goes through a Fellowship whitelist and the
Whitelisted Caller track, which takes about 2 days even under pressure (see below).

## Who can do what

Only governance can pause. Each origin is a level with its own limit:

| Level | Who                                            | Pauses for | Can lift          |
| ----- | ---------------------------------------------- | ---------- | ----------------- |
| 1     | the Fellowship's bots on Collectives           | 1 hour     | no                |
| 2     | Fellowship responders, about 15% of rank 3+    | 12 hours   | no                |
| 3     | Fellowship confirm track, about 45% of rank 3+ | 2 days     | no                |
| 4     | the Fellowship (its voice from Collectives)    | 7 days     | up to level 4     |
| 255   | Root                                           | until lifted | anything        |

- **Raising.** A pause can only be taken over by a higher level, which moves its end to that
  level's limit from now, never earlier. So every level acts on a pause at most once, and nobody
  can keep a pause going by running the same step again. Levels can be skipped. The Fellowship
  is the exception: it can renew its own pause for another 7 days, for a fix that takes longer.
- **Cooldown.** When a pause runs out by itself, the levels up to the highest one it reached
  can't pause the same target again for 7 days. A higher level still can. When a pause is lifted
  with `unpause`, the levels below whoever lifted it can't pause it again for 7 days either, so
  the bots and fast tracks can't go against the Fellowship's decision. A group's cooldown also
  covers pausing its calls one by one. It doesn't cover another group that shares a call with it:
  `PolkadotXcm::execute` is in `Swaps`, `AssetTransfers` and `XcmTransfers`, so a cooldown on one
  of them doesn't stop the others from pausing `execute` again.
- **The Fellowship's own pause runs out too.** If nobody renews it in time, the Fellowship is on
  cooldown for that target as well, and only Root can pause it again for 7 days.
- **Lifting.** The bots and the fast tracks can't lift anything. The Fellowship can lift any pause
  except one Root started.

The limits and the cooldown are parameters only Root can set. Setting a level's limit to 0 turns
that level off.

The bots and the two fast tracks come from new tracks on Collectives that aren't there yet. Until
they land, only the Fellowship and Root can pause.

## Expected reaction times

| Who                     | Step                                                     | Expected time        |
| ----------------------- | -------------------------------------------------------- | -------------------- |
| bots (8 of them)        | spot the issue and pause for an hour                     | minutes              |
| responders (5 fellows)  | take it to 12 hours                                      | under an hour to hours |
| confirm (15 fellows)    | take it to 2 days                                        | hours                |
| Fellowship              | take it to 7 days, or lift it                            | ~1 to 1.5 days       |
| Fellowship / Parity     | write and release the fix                                | depends on the bug   |
| governance              | fix release to live on-chain                             | ~2 days, 72h target  |

Every runtime fix goes through a Fellowship whitelist (Fellows track on Collectives) and the
Whitelisted Caller track on Polkadot, voted side by side. Getting both up after a release takes
minutes to an hour, and enactment after the votes about ten minutes. The public vote is the
bottleneck, because its support threshold only drops to normal turnout around day four or five,
so a fast fix needs a lot of DOT voting early. A plain Root referendum is far too slow for this:
the only one that passed this year took about a month.

Past urgent fixes, from submission to executed:

| Fix                     | Polkadot (Whitelisted Caller) | Collectives (Fellowship whitelist) |
| ----------------------- | ----------------------------- | ---------------------------------- |
| v2.0.7                  | 46.6h (#1840)                 | 44.8h (#476)                       |
| June fix                | 63.6h (#1914)                 | 33.8h (#569)                       |
| 2.5.1                   | 38.9h (#1960)                 | 14.2h (#665)                       |
| dotUSD supply fix       | 52.4h (#1961)                 | 32.8h (#668)                       |

Routine upgrades take closer to five or six days, since nobody pushes turnout.

So a real bug needs a pause of however long the fix takes to write, plus about 2 to 4 days to get
it live. The fast tracks cover the first two days, the Fellowship the next seven. Anything longer
needs Root, which can ride along with the fix.

## Before pausing

- **Scheduled enactments.** A referendum that's enacted with a non-Root origin fails if its call
  is paused at that moment, and the scheduler doesn't retry it. Check what's scheduled before
  pausing a call that a referendum is about to use.
- **Snowbridge registration.** Registering a token is two `Transact`s, `ForeignAssets::create`
  and then `ForeignAssets::set_reserves`. Pausing one of them breaks registrations halfway. The
  fix is to lift the pause and register again.
- **Multi-block migrations.** Pauses only end in the block hook, which doesn't run during a
  multi-block migration. A pause can outlast its limit for that long.
- **Upgrades.** Don't move a pallet into `never_pausable_pallets()` while one of its calls is
  paused. tx-pause then refuses to unpause it and only a storage write can clear it.

## When a pause happens

1. **Check it.** Look at the `Paused` or `Raised` event: what was paused, by which level, and
   until when. Find the issue it's reacting to and confirm the paused calls are the right ones.
2. **Real bug.** Keep it paused. Take it up a level before it runs out, and start the Fellowship
   vote early, since it takes about a day and the 45% track only gives two. Prepare the fix. If
   the fix takes more than seven days, the Fellowship renews its pause, or a Root pause goes in
   the same proposal as the fix. **The renewal has to be enacted before the seven days are up.**
   One enacted after fails with `CoolingDown`, and then only Root can pause it again. Start the
   renewal vote by day five. Once the fix is live, lift the pause with `unpause`, and only clear
   the cooldown with `clear_cooldown` once the checks the bots watch are back to normal. A fix
   doesn't always fix the state right away, and while a check is still failing, the bots would
   just pause again.
3. **False positive.** The Fellowship lifts it with `unpause`. Nothing to refund, there are no
   deposits. The bots and fast tracks can't pause it again for 7 days, so if it comes back, it's
   the Fellowship's call. Once it's clear the alarm was false, the Fellowship can call
   `clear_cooldown`, so the bots and fast tracks can react to the next real incident.
4. **Not sure yet.** Let it run out. The calls work again and the cooldown keeps the same levels
   from pausing it again for 7 days. If it only got as far as the fast tracks, the Fellowship
   decides if it comes back. If it was the Fellowship's own pause, only Root can bring it back.

Cooldowns are per target. A call lifted on its own can still be paused again through a group it's
in, and the same calls can be held by a group and by single-call pauses at once. When Root lifts
something, it should lift the group and its single calls together in one batch.

## Asset Hub Kusama

Asset Hub Kusama has the same kill switch, with the same levels, limits and cooldown. The rest of
this runbook applies to it too, except where this section says otherwise. What's different is
where the origins come from.

Every level up to the Fellowship has two sources: the Kusama Fellowship on the Kusama relay chain,
and the Polkadot Fellowship on Polkadot Collectives, over the bridge. Both speak for the same level.

| Level | Who                                                              | Pauses for   | Can lift      |
| ----- | ---------------------------------------------------------------- | ------------ | ------------- |
| 1     | the bots track of either Fellowship                              | 1 hour       | no            |
| 2     | the responders track of either Fellowship, about 15% of rank 3+  | 12 hours     | no            |
| 3     | the confirm track of either Fellowship, about 45% of rank 3+     | 2 days       | no            |
| 4     | the voice of either Fellowship                                   | 7 days       | up to level 4 |
| 255   | Root, Kusama OpenGov on Asset Hub Kusama                         | until lifted | anything      |

The Kusama Fellowship's tracks are on the Kusama relay chain, with the same IDs (41, 42, 43),
thresholds and limits as the Polkadot Fellowship's on Collectives. Only rank 3+ can open referenda
on them, as on Collectives. Its referendum sends `pause` to Asset Hub Kusama from
`[Plurality { id: Index(4), part: Voice }, GeneralIndex(level)]`, the same body index as on
Polkadot. A Fellow points their bot at the bots track with a `Track(41)` proxy on the relay chain,
which can only open, vote on and place the decision deposit for referenda on that track.

The Polkadot Fellowship's tracks are the same ones as for Asset Hub Polkadot. Their message goes
from Collectives to Asset Hub Polkadot, which forwards it over the bridge with its origin kept
(`InitiateTransfer` with `preserve_origin`), and Asset Hub Kusama dispatches `pause` as that track.

**First come, first served.** Whichever Fellowship's referendum lands first pauses. The other
one's at the same level then fails with `AlreadyPaused`, which is fine: the target is paused. A
higher level from either Fellowship raises it. Levels and cooldowns are per target, not per
Fellowship: when a Kusama bot pause runs out, the Polkadot bots can't pause that target on Kusama
for 7 days either.

The groups are `Swaps`, `AssetTransfers`, `XcmTransfers` and `Staking`, as on Asset Hub Polkadot.
Kusama has no PSM and no Snowbridge tips, so there's no `PsmMint` or `PsmRedeem`, and `Swaps` is
just the pools and `execute`. A group encodes the same on both Asset Hubs. The calls that can never
be paused are in `never_pausable_pallets()` in
`system-parachains/asset-hubs/asset-hub-kusama/src/kill_switch.rs`. They also include `Claims`,
which takes unsigned transactions, and `RemoteProxyRelayChain`, which is a proxy wrapper.

A `Staking` pause costs more on Kusama. Its eras are 6 hours, not a day: unbonding takes 28 eras,
7 days, and rewards stay claimable for 84 eras, 21 days. The `Staking` note above counts an era
as a day. On Kusama a pause of N days loses the unclaimed rewards of every era that was older
than 84 − 4N eras when it started, so a Fellowship pause of 7 days can cost 28 eras of rewards.
Keep a `Staking` pause on Kusama as short as possible.

- **One proposal per chain.** A pause on one Asset Hub doesn't touch the other. A bot that sees an
  incident on Kusama opens its own referendum with the Kusama message, and pauses, cooldowns and
  `clear_cooldown` are kept on each chain separately.
- **The bridge adds delay.** A pause on Kusama lands a bit after the track's referendum is enacted,
  and its limit counts from when it lands.
- **When the bridge is down,** only the Kusama Fellowship's tracks and voice and Root can act on
  Kusama. The Polkadot Fellowship's tracks and voice reach Kusama over the bridge. A message stuck
  in the bridge queue may still land later, and then it pauses for its full limit from that moment,
  or fails as already paused if a Kusama track got there first. The Kusama Fellowship's voice can
  renew the Polkadot Fellowship's pause, since both are level 4. Its votes have taken up to six
  days, so if a pause has to outlast its seven days, start the renewal vote on day one, not day
  five, and prepare a Root pause through Kusama OpenGov in parallel in case the renewal doesn't
  make it in time.
- **Bridge incidents.** If the incident is in the bridge itself, don't count on the Polkadot
  Fellowship for Kusama. Use the Kusama Fellowship's tracks, or Root.
- **Who votes on the Kusama tracks.** As of December 2026 the Kusama Fellowship has 17 members of
  rank 3+, so the bots track takes 5 of them, the responders 3 and the confirm track 8. Only 4
  people are rank 3+ in both Fellowships, so the Kusama bots track needs Kusama Fellows running
  bots of their own. Few Kusama Fellows vote: its recent whitelists took two to six days. Until its
  members line up with the Polkadot Fellowship's, expect the Polkadot tracks to be first most of
  the time, and the Kusama tracks to be the fallback when the bridge can't be used.
- **Until AHM v2.** The Kusama Fellowship's tracks and voice live on the relay chain, and AHM v2
  turns them off: from the start of Kusama's migration, the relay chain filters its Fellowship
  referenda and XCM `send`. From then on, only the Polkadot Fellowship over the bridge and Root
  can act on Kusama.
- **Asset Hub Polkadot's own pauses.** Asset Hub Polkadot must keep forwarding the tracks'
  messages to Kusama. Any future pause of incoming or outgoing XCM on Asset Hub Polkadot has to let
  them through, or a pause there would cut Kusama off from the tracks.

## Fellowship commitments

> Proposed. To be agreed by the whole Fellowship through a referendum on the Members track, with
> a remark pointing at this version of the text. Until then, this is only a proposal.

When something on Asset Hub Polkadot is paused through the kill switch, the Fellowship commits
to the following.

**Look at it within the hour the bots give.** Someone in the Fellowship checks what was paused
and why, says so in the Fellowship channel, and links the issue being reacted to. If it's real,
the fast tracks take it from there.

**Start a Fellowship vote before the fast tracks run out.** The vote either keeps it paused for
the next seven days or lifts it. Past emergency whitelists took 14 to 45 hours, so it has to
start early in the 45% track's two days. If the fix isn't live by day five, start the renewal, so
it's enacted before the seven days run out.

**Get the fix live on-chain within 72 hours of its release, 96 at the latest,** if the pause was
for a real bug. What counts is the fix being live, not just voted on. The clock starts at the
release: how long it takes to write the fix depends on the bug, and nobody can put a number on
that.

These are targets, not guarantees. The 96 hours leaves about a day for a slower vote or a missing
large voter.

**On Asset Hub Kusama,** the first two commitments hold the same way, whichever Fellowship's track
paused: a pause on Kusama gets looked at within the hour and gets a Fellowship vote before the fast
tracks run out. The 72 hour target for the fix doesn't apply. On Kusama the fix goes through
Kusama's own governance, and the Fellowship gets it live as soon as it can.
