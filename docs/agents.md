# frozen-guard agent contract

## Call

- Build `Expr` with `Expr::bit`, `Expr::negate`, `Expr::and`, `Expr::or`.
- `eval(&expr, encoding) -> bool`
- `check(&expr, bits, oracle) -> Result<Check, String>`
- `max_bit(&expr) -> Option<u8>`

## Success

`Ok(Check { passed: true, vectors, .. })`. `vectors` equals `1 << bits`.

## Failure

| Result | Meaning |
|---|---|
| `Err` | width outside `1..=16`, or a bit index outside the width |
| `Ok` with `passed: false` | first disagreement is `counterexample` |

## Invariants

- Bit 0 is the least significant bit.
- The oracle is the reference. The expression is the candidate.
- A failed check is not exported.

## Out of scope

Learning the predicate, proving the policy, and emitting C or Verilog.
