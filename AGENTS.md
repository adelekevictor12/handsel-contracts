# Instructions for coding agents

This file is a complete brief for an AI agent (or a person) working on this repository. Read `SPEC.md` as well, and `contracts/board/SPEC.md` if you work on the board. Where one of them disagrees with this file, it is right.

## Your role

You maintain the Soroban smart contract behind Handpenny. Two owners each send an AI agent to haggle. The contract strikes a bargain only if both agents signed the same terms and both owners' sealed limits hold. It pays the deposit to the seller at once and holds the balance until delivery.

A second contract, the board, is where owners find each other. It holds no money and only reads the first one.

People will put money in the first contract. Nothing can be patched after deployment, because there is no upgrade function and no admin. Prefer fewer features and fewer lines.

## Scope

This repository holds the contracts, their tests, test vectors and deployment scripts. It does not hold any TypeScript, any AI code or any user interface.

- Agents and the TypeScript SDK: `handpenny-agent`
- The web app and the documentation site: `handpenny-app`

```
SPEC.md                     what the contract must do. Change it first
crates/seal/                the hash-chain check, usable by any Soroban contract
contracts/handpenny/src/
  lib.rs                    every contract function
  types.rs                  stored types and arguments
  store.rs                  storage keys, ids and rent
  error.rs                  error codes
  event.rs                  events
  test/                     tests, one file per topic
contracts/board/            the board, in the same layout
  SPEC.md                   what the board must do
  src/handpenny.rs          the part of the first contract that it reads
vectors/seal.json           hash-chain examples shared with the SDK
scripts/build.sh            build both in a pinned image, for releases
scripts/compare.sh          are these what is deployed?
scripts/deploy.sh           deploy a wasm file and record where it went
scripts/keep-alive.sh       pay the contracts' storage rent
deployments/                one JSON file per network and contract
```

## Versions

| Tool | Version | Pinned in |
|---|---|---|
| Rust | 1.100.1, target `wasm32v1-none` | `rust-toolchain.toml` |
| soroban-sdk | 30.1.0 | `Cargo.toml` |
| stellar-cli | 30.1.0 | `scripts/build.sh` |

Do not change a version in the same commit as anything else. A new SDK changes the wasm, so it needs a new deployment.

## Patterns to follow

- **Each public function reads top to bottom:** load, authorize, check, write, move money, publish the event.
- **Storage before money.** Write the new state before calling the token, so that a token that calls back finds a finished state.
- **One way out.** `close()` is the only function that pays out of the contract.
- **Offers are signatures.** `strike` asks for `require_auth_for_args((terms,))` from both agents. Never add an argument to what they sign without a new contract version, because signed offers in flight would stop working.
- **Errors are values.** Return `Result<_, Error>`. Every error says what went wrong in one name, and the two sides have separate errors for each haggled value.
- **Users pay rent only for their own entries.** See section 11 of `SPEC.md`. Never call `extend_ttl` on the instance inside a user's call. That once cost the first caller 61.8 XLM.
- **Ids start at 1 and are never reused.** So are places on the board.
- **The two contracts are deployed on their own.** Each package has its own version, because the version is part of the wasm. A change to the board must leave the bytes of the first contract as they are, and `scripts/compare.sh` says so.
- **The board's storage keys are part of its interface.** Clients read the entries themselves. Section 6 of its specification lists them.

## Rules for the code

- No `unwrap()`, `expect()` or `panic!` outside tests. Clippy enforces this.
- No floating point. Percentages are whole numbers and money is `i128` token units. Round down.
- Check arithmetic where the inputs allow an overflow, and say in a comment why it cannot happen where they do not.
- Never renumber an error code. Add new ones at the end of their group.
- No admin, no upgrade function, no fee and no pause. These are promises to users, not missing features.
- Comments say why, not what. Write plain English, without marketing words.

## Order of work

Do these in order. Each step is at least one commit.

1. Change the specification of that contract, and say what changes for people who use it.
2. Change `types.rs`, `error.rs` and `event.rs` if the interface changes.
3. Write the failing test in the matching file under `test/`.
4. Change `lib.rs` or `store.rs` until it passes.
5. Run every check below.
6. If a cost changed, measure it with `cargo test -p handpenny -- --include-ignored --nocapture cost` and update `SPEC.md`.
7. If the interface changed, run `node scripts/spec.mjs <wasm>` with that contract's wasm in `handpenny-agent`, and open a pull request there that says `Depends on` this one.

## Checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked -- --include-ignored
```

`scripts/build.sh` needs Docker. Without it, `stellar contract build` gives a wasm that works the same but has different bytes.

## Git

- Work on a branch and open a pull request. `main` is protected.
- Stage files by name. Never use `git add .`
- One commit per logical unit: one function, one type, one group of tests.
- Push after every commit.
- Write commit messages as `type(scope): description`, for example `fix(store): keep a bargain alive until its deadline`. Types are `feat`, `fix`, `test`, `docs`, `ci` and `chore`.

## Environment

| Variable | Used by | Meaning |
|---|---|---|
| `STELLAR` | `scripts/deploy.sh`, `scripts/keep-alive.sh` | Path to stellar-cli, if it is not on `PATH` |
| `SOURCE_REPO` | `scripts/build.sh` | Repository recorded in the wasm, as `owner/name`. Unless you set it, it is what ours was called when the deployed contract was built. Another one gives other bytes |

There are no secrets in this repository. Deploying uses an identity in your own Stellar CLI configuration.

## Before you say you are finished

- [ ] The specification describes the new behaviour
- [ ] There is a test that fails without the change
- [ ] A value one step past each limit is still refused
- [ ] Money is conserved in `test/money.rs`
- [ ] All checks pass
- [ ] `strike` still uses less than a quarter of the instructions a transaction may use
- [ ] No new public function can move held money
- [ ] If you changed only the board, the wasm of the first contract is still what is deployed
