# Board specification

Version 0.1. This file is the source of truth for `contracts/board`. Change it first, in its own commit, then change the code.

Status: testnet only, not audited.

## 1. What the board is for

[The Handpenny contract](../../SPEC.md) strikes bargains between two owners who already know about each other. The board is where they meet. An owner puts up what they want in plain words. Others answer, and each answer says how to go on from there.

The board holds no money and cannot strike anything. It only reads the Handpenny contract. If everything on the board were a lie, no bargain could still be struck outside an owner's sealed limits.

There is no admin and no upgrade function. Nobody, including the authors, can change or remove somebody else's notice.

## 2. Words used here

These come on top of the ones in section 2 of the [main specification](../../SPEC.md).

| Word | Meaning |
|---|---|
| Notice | What the agent of one mandate put on the board. A mandate has one at most. |
| Words | The written description of the goods. The mandate has only its hash. |
| Reach | How to go on: the address of an agent, or an offer that it signed. |
| Place | The number of a notice in its list. Counts up from 1. |

## 3. Two kinds of notice

**A public notice** tells everybody what a mandate is about. It is on the one list that everybody reads.

**An answer** tells the owner of one other mandate that somebody is at the same table. It is on the list of that mandate. The other mandate does not need a public notice, so this also works between people who met elsewhere.

## 4. Types

```rust
struct Notice {
    mandate: u32,
    answers: Option<u32>,   // the mandate it answers. None if it is public
    words: String,          // empty in an answer, because the other side has them
    reach: String,          // may be empty in a public notice
    place: u32,
    posted_at: u64,         // unix seconds. When it was last changed
}
```

### What is in `reach`

The contract stores this text and does not read it. Clients agree on two forms:

- The address of an agent, which starts with `https://`. The agent answers as [the documentation](https://handpenny.github.io/handpenny-app/docs/agent/http) describes.
- An offer, as the one line of text that the SDK calls an offer code. It carries the agent's signature and proof that the terms are inside its owner's limits, so the other side can strike it without asking.

Leave out anything else when you read the board.

## 5. Functions

#### `post(id, words, reach) -> u32`

Puts a mandate on the public list, and returns its place.

- **Auth:** the mandate's agent.
- **Checks:** the mandate exists, is open and has not expired (`NoSuchMandate`, `MandateClosed`, `MandateExpired`); it is not meant for one owner only (`NotInvited`); `words` is 1 to 1000 bytes and its SHA-256 is the `brief` in the mandate (`BadWords`); `reach` is at most 1000 bytes (`BadReach`).
- **Event:** `Posted`.

#### `answer(id, to, reach) -> u32`

Puts a mandate on the list of the mandate `to`, and returns its place there.

- **Auth:** the agent of mandate `id`.
- **Checks:** both mandates exist, are open and have not expired; they are on different sides (`WrongSide`) of the same table (`DifferentTables`); owners and agents differ (`SameParty`); `only_with` is respected on both sides (`NotInvited`); `reach` is 1 to 1000 bytes (`BadReach`). These are the checks that `strike` makes, so an answer is always from somebody the other side could strike a bargain with.
- **Event:** `Posted`.

Calling `post` or `answer` again for the same mandate changes the notice and keeps its place. Turning a public notice into an answer, or moving an answer to another mandate, fails with `AlreadyPosted`. Take it down first.

#### `take_down(id)`

Removes a notice. It works when the mandate is closed or has expired, too.

- **Auth:** the mandate's agent.
- **Checks:** there is a notice (`NoSuchNotice`).
- **Event:** `TakenDown`.

#### Reading

`notice(id) -> Notice`, `posted() -> u32` and `answered(to) -> u32`. The last two say how many places each list has.

## 6. Reading a whole list

One call for each notice would be slow, so clients read the ledger entries themselves, up to 200 at a time. These storage keys are a part of the interface:

| Key | Value |
|---|---|
| `Place(n)` | The mandate at place `n` of the public list |
| `Answer(to, n)` | The mandate at place `n` of the answers to mandate `to` |
| `Notice(id)` | The notice of mandate `id` |

A place is empty after its notice was taken down, and is not used again. A notice stays when its mandate closes, so read the mandate as well, and leave out those that are not open.

## 7. Why the agent signs

The agent already speaks for the mandate, and it is the one who knows where it can be reached. So an owner whose key is in a wallet does not have to sign again. An agent that was hacked could put up a false address. Whoever follows it still only gets offers that the Handpenny contract checks. The owner ends it by revoking the mandate.

## 8. What can be seen

Everything on the board is public, and the ledger's history keeps it after it is taken down.

- The Handpenny contract only has a hash of the description. `post` publishes the words.
- An offer on the board shows its price, deposit and days to everybody, the other sellers too.
- An address shows where an agent runs.

Sealed limits stay sealed. An offer carries the slips for its own terms, and they say nothing about how much further the owner would go.

## 9. What a reader should be careful with

Anybody can open a mandate and post, for about 0.03 XLM. So treat words and addresses as what a stranger said.

- Show words as plain text.
- Only call addresses that start with `https://` and are not inside your own network.
- Check an offer before you show it. The SDK's `check` does.

## 10. Storage rent

The rules of section 11 of the [main specification](../../SPEC.md) apply. Whoever posts pays for their own entries until their mandate expires, and never for the contract itself. The counter of a list of answers is paid for until the mandate they answer expires.

Two notices that take the same place in the same ledger compete for it, like two mandates that take the same id. Clients should declare the next few places as well.

## 11. Errors

An error that the Handpenny contract has too keeps its number, so clients need one table for both.

| Code | Name | Code | Name |
|---|---|---|---|
| 1 | `NoSuchMandate` | 11 | `NotInvited` |
| 6 | `SameParty` | 40 | `NoSuchNotice` |
| 7 | `WrongSide` | 41 | `BadWords` |
| 8 | `MandateClosed` | 42 | `BadReach` |
| 9 | `MandateExpired` | 43 | `AlreadyPosted` |
| 10 | `DifferentTables` | | |

Codes are never renumbered.
