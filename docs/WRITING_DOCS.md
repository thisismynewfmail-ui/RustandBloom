# Adding to this documentation

A system without a page will be broken by the next person who touches it, who is usually you.

## When

* **A new file** in `rust/crates/bloom_core/src`: name it, by its path, on some page. A test fails until
  you do.
* **A new system** (something with its own idea): its own page in `docs/systems/`, and a link in
  `docs/README.md`. The same test checks the link.
* **A change to how something is extended:** the recipe on its page, in the same commit.

## How

Copy this:

```markdown
# What it is, in plain words

**Code:** `life/thing.rs`; what is drawn, `godot/scripts/thing.gd`.
**Seen in the game:** F2, page *Mind*.

## The idea
One paragraph. What would somebody have to know to guess the rest?

## How it works
The path from cause to effect, naming the functions along it. Tables for tables.

## Adding to it
Numbered steps, one recipe for each thing people will want to add. Say what must be at the end.

## Do not
What looks reasonable and breaks things, and why.

## Tests
What to run, and what it proves.
```

* Write paths as they are under `rust/crates/bloom_core/src` (`life/law.rs`), or in full from the top of the
  repository (`godot/scripts/player.gd`). A test checks that every one of them exists.
* Explain **why**. What the code does, the code says.
* Do not paste code that will change. Name the function.
* Run every command before you write it down. Several tests at once go after two dashes:
  `cargo test -p bloom_core -- life::med life::law`.
* The files themselves begin with a paragraph (`//!`) saying what they are for. Keep it true; pages and
  headers should not contradict one another.
* Plain words. The house style is a person explaining something to another over a workbench.

## The test

`cargo test -p bloom_core docs`:

* every source file of the core and of the bridge is named on some page;
* every file named on a page is there;
* every page can be reached from `docs/README.md`;
* every link leads somewhere.
