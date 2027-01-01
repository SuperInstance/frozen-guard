# frozen-guard agent contract

## Call

- Build `Expr` with `Expr::bit`, `Expr::negate`, `Expr::and`, `Expr::or`.
- `eval(&expr, encoding) -> bool`
- `check(&expr, bits, oracle) -> Result<Check, String>`
- `max_bit(&expr) -> Option<u8>`
- `bit_named(encoding, names, name) -> Option<bool>`
- `pack_named(names, values) -> Result<u32, String>`

Names are low bit first. `pack_named` builds the encoding. It does not check the predicate. Call `eval` or `check` after packing.

## Success

`Ok(Check { passed: true, vectors, .. })`. `vectors` equals `1 << bits`.

## Failure

| Result | Meaning |
|---|---|
| `check` `Err` | width outside `1..=16`, or a bit index outside the width |
| `check` `Ok` with `passed: false` | first disagreement is `counterexample` |
| `pack_named` `Err` | length mismatch, length outside `1..=16`, empty name, or duplicate name |

## Invariants

- Bit 0 is the least significant bit.
- Names are low bit first: `names[0]` is bit 0.
- The oracle is the reference. The expression is the candidate.
- A failed check is not exported.

## Out of scope

Learning the predicate, proving the policy, and emitting C or Verilog.

## Does not prove

A passing check does not prove that the oracle is the right policy.
