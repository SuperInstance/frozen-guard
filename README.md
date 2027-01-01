# frozen-guard

[Source](https://github.com/SuperInstance/frozen-guard) · [API docs](https://docs.rs/frozen-guard) · [crates.io](https://crates.io/crates/frozen-guard)

`frozen-guard` evaluates a Boolean predicate and checks it against an oracle on every input encoding. The predicate is frozen: the expression does not change during the check. Bit 0 is the least significant bit of the encoding.

A passing check shows that the predicate and the oracle agree on every encoding of the stated width. It does not show that the oracle is the right policy.

## Install

```sh
cargo add frozen-guard
```

Library name: `frozen_guard`.

## Level 1 — evaluate one encoding

```rust
use frozen_guard::{eval, Expr};

// bit0 request, bit1 fix_ok, bit2 depth_ok, bit3 fault
let allow = Expr::and(
    Expr::and(Expr::bit(0), Expr::bit(1)),
    Expr::and(Expr::bit(2), Expr::negate(Expr::bit(3))),
);

let encoding = 0b0111; // request, fix, depth, no fault
assert!(eval(&allow, encoding));
```

`Expr::negate` is the Boolean negation. The method is not named `not`, so it is not confused with `std::ops::Not`.

The same encoding can be built from names. Names are low bit first: `names[0]` is bit 0, the least significant bit. `pack_named` builds the encoding. It does not check the predicate.

```rust
use frozen_guard::{bit_named, eval, pack_named, Expr};

let allow = Expr::and(
    Expr::and(Expr::bit(0), Expr::bit(1)),
    Expr::and(Expr::bit(2), Expr::negate(Expr::bit(3))),
);
let names = ["request", "fix_ok", "depth_ok", "fault"];
let encoding = pack_named(&names, &[true, true, true, false]).unwrap();
assert_eq!(encoding, 0b0111);
assert!(eval(&allow, encoding));
assert_eq!(bit_named(encoding, &names, "fault"), Some(false));
```

`pack_named` returns an error when the name and value slices differ in length, when the length is outside `1..=16`, when a name is empty, or when a name is repeated. A repeated name would make `bit_named` recover only the first copy.

## Level 2 — check every encoding

```rust
use frozen_guard::check;

let result = check(&allow, 4, |encoding| {
    let request = encoding & 1 != 0;
    let fix_ok = encoding & 2 != 0;
    let depth_ok = encoding & 4 != 0;
    let fault = encoding & 8 != 0;
    request && fix_ok && depth_ok && !fault
}).unwrap();

assert!(result.passed);
assert_eq!(result.vectors, 16);
```

Width must be in `1..=16`. A 4-bit check evaluates 16 encodings. A 16-bit check evaluates 65,536 encodings. The first disagreement is stored as `counterexample`, with both the predicate value and the oracle value.

## Level 3 — use the counterexample

If the fault term is omitted, encoding `15` is a counterexample: request, fix, depth, and fault are all true. The loose predicate returns true. The oracle returns false. That single encoding is enough to refuse the predicate.

`check` also rejects a bit index that is outside the width. `Expr::bit(40)` does not panic. `eval` reads a bit index of 32 or more as false, and `check` returns an error if the index is outside the width being checked.

## Level 4 — hand a passing check to an exporter

`const-export` can pack the same predicate into a table. Pass `checked = result.passed`. A failed check must not be exported. The guard crate does not write the table. The exporter does not re-run the oracle.

`prolog-hdl` can lower a hand-written gate program for the same allow rule. That is a separate artifact. Agreement between Icarus simulation and this predicate is a comparison of two implementations. It is not a proof that the policy is correct.

## For agents

1. Build the expression with `bit`, `negate`, `and`, and `or`.
2. Pack named Booleans with `pack_named`. Names are low bit first. `pack_named` builds the encoding. It does not check the predicate.
3. Call `eval` on that encoding, or call `check` with the same width the encoding uses.
4. If `passed` is false, report `counterexample`, `predicate_value`, and `oracle_value`. Do not export.
5. If `check` returns `Err`, the width or a bit index is illegal. If `pack_named` returns `Err`, the names or values are illegal.
6. Read [docs/guide.md](docs/guide.md) and [docs/agents.md](docs/agents.md).

## Related crates

- [`const-export`](https://crates.io/crates/const-export): packs a checked rule into a small Rust or C table
- [`guard-verilog`](https://crates.io/crates/guard-verilog): turns a checked rule into Verilog
- [`clock-step`](https://crates.io/crates/clock-step): takes the rule's answer as its `permit`
- [`closed-kb`](https://crates.io/crates/closed-kb): answers over facts and rules instead of bits

## License

MIT OR Apache-2.0.
