# Tried, signed, handed over

**Code:** `rust/crates/bloom_mill/src/station/proof.rs`, `rust/crates/bloom_mill/src/station/graver.rs`, `rust/crates/bloom_mill/src/station/parlour.rs`,
`rust/crates/bloom_mill/src/station/fixture.rs`, `rust/crates/bloom_mill/src/station/pickup.rs`; whoever tries things: `rust/crates/bloom_mill/src/station/customer.rs`.
**Seen in the game:** nowhere yet; `mill one proof out.png option=picture` draws it.

## The idea
What has been made of somebody in [the great works](great-works.md) is not simply given to people. It is used first, by something that has all the time in the world; then somebody's name is cut into it; and then it lies
behind a little door until whoever has the other half of the ticket comes. These are the machines at the end of the road, and none of them hurts anybody any more. Nobody may laugh here: everybody is polite.

## The machines
| | file | what it does |
|---|---|---|
| **the proof** | `rust/crates/bloom_mill/src/station/proof.rs`, `rust/crates/bloom_mill/src/station/proof_score.rs`, `rust/crates/bloom_mill/src/station/proof_tries.rs`, `rust/crates/bloom_mill/src/station/proof_says.rs` | the inside of a throat of iron, long (`Spec::long` over ten metres: a lane with a target) or short: a thing is shot with, struck with, walked with, asked |
| **the hand that signs** | `rust/crates/bloom_mill/src/station/graver.rs`, `rust/crates/bloom_mill/src/station/graver_score.rs`, `rust/crates/bloom_mill/src/station/graver_letters.rs`, `rust/crates/bloom_mill/src/station/graver_says.rs` | cuts the name of whoever has ordered it (`Job::word`) into a plate, letter by letter, and asks her what she is until she says it |
| **the show house** | `rust/crates/bloom_mill/src/station/parlour.rs` | a stage that turns, with four rooms on it that are in no house; whoever goes home with people as a piece of furniture is tried there |
| **the four at home** | `rust/crates/bloom_mill/src/station/fixture.rs` | the doorward, the night watch, the journeyman, the wireless: one skeleton in four dresses, as machines of their own and as parts of the show house |
| **Pickup** | `rust/crates/bloom_mill/src/station/pickup.rs` | twenty-four little doors, a shop window, a counter: the two halves of a ticket have to fit |

## How it works
**The Customer** (`rust/crates/bloom_mill/src/station/customer.rs`, its arms and gloves in `rust/crates/bloom_mill/src/station/customer_hands.rs`) is a figure of black iron with an egg of steel for a head, a felt hat, a good coat and
grey gloves. It is a part of the machine it stands in. `Acts` is what a score has of it: it walks foot by foot, and a foot that is down stays where it is; it reaches, stoops, lifts its hat; a card rises out of its breast pocket.
What a glove looks like that has hold of something is reckoned from the thing: `Glove::round`, `Glove::under`, `Glove::edge`.

**Handwriting** is one line for each letter (`rust/crates/bloom_mill/src/station/graver_letters.rs`), cut into as many short pieces as the plate has strips; the point of the graver is always where the last piece ends. So a name
grows under it, and nothing is ever drawn that has not been written.

## Do not
* Let the Customer hurry. It is quiet, correct, tireless, and that is what is wrong with it.
* Write two things about one joint of a score out of their order. What is written for a later second is forgotten when something is written for an earlier one.
* Put the numbers of the little doors on paper. They have plates of enamel, and rust only at the screws: people come with a ticket, and have to be able to read them.

## Tests
`cargo test -p bloom_mill graver_letters`: whoever signs can be read. `cargo run --profile quick -p bloom_mill --example mill -- check proof` says what is wrong with one of them.
