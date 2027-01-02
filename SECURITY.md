# Security

**These contracts have not been audited. Use them with test money only.**

## Reporting a problem

Please do not open a public issue. Use [private reporting](https://github.com/handpenny/handpenny-contracts/security/advisories/new) on GitHub, which only the maintainers can read. Say what an attacker could do, and how to repeat it. A failing test is ideal.

You will get an answer within three days. Once there is a fix, it is published with credit to you, unless you would rather not be named. There is no paid bounty.

## What counts

| In scope | Out of scope |
|---|---|
| Striking a bargain outside an owner's sealed limit | The risks listed in sections 9 and 10 of [SPEC.md](SPEC.md) |
| Learning a sealed limit from what is on-chain | An owner who gives their secret or a slip away |
| Moving held money outside the rules in section 5 | Problems in Stellar, in `soroban-sdk` or in a token contract |
| Blocking someone else's mandate or bargain | Goods that do not match their description |
| Making a user pay rent that is not theirs | Anything that needs more than 2^100 hashes |
| Posting, changing or removing a notice on the board without the key of its agent | A notice that is a lie, or that you do not like. Nobody can remove somebody else's |
| An answer on the board from a mandate that could not strike a bargain with yours | What [section 8 of its specification](contracts/board/SPEC.md) says everybody can see |

Problems in the agents or the web app belong in their own repositories.

## What the contract promises

- No bargain outside either owner's sealed limits.
- No admin, upgrade, pause or fee. Nobody can move held money outside the published rules.
- The contract's balance of each token equals the money held for open bargains.

Each of these has tests. `contracts/handpenny/src/test/striking.rs` tries every limit one step too far, and `test/money.rs` checks that money is conserved over random sequences of calls.

The [board](contracts/board/SPEC.md) holds no money and cannot strike anything, so nothing it does can break these promises.

## Checking what is deployed

Both contracts are built on GitHub in a pinned container image. Releases carry a signed record of the commit and workflow that made them:

```sh
gh attestation verify handpenny.wasm --repo handpenny/handpenny-contracts
gh attestation verify handpenny_board.wasm --repo handpenny/handpenny-contracts
```

`scripts/build.sh` rebuilds the same bytes on your own machine, and `scripts/compare.sh` compares them with the addresses in `deployments/`.
