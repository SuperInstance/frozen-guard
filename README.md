# frozen-guard

A written Boolean predicate over a fixed number of input bits.

`check` evaluates every encoding from `0` to `2^bits - 1` and compares the predicate with an oracle. The first disagreement is the counterexample.

The predicate is an expression tree: a bit, `negate`, `and`, or `or`. The input width is at most 16, so the exhaustive check stays small. `check` rejects a bit index that is outside that width.

A passing check shows that the predicate matches the oracle on every encoding. It does not show that the oracle is the right policy, or that the bits are the real system state.
