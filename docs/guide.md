# frozen-guard guide

## Why exhaustive vectors

A Boolean predicate of 4 bits has 16 inputs. Checking all 16 is cheaper than arguing about samples. The check is only as wide as the encoding. If a real input was left out of the bits, the check never saw it.

## Encoding

```text
encoding bit 0 = names[0]
encoding bit 1 = names[1]
```

`bit_named(encoding, names, name)` reads one bit back when you need a label. The expression itself uses numeric indexes.

## Oracle

The oracle is a Rust closure. It is the reference for this check. Write it independently of the expression tree. If both are generated from the same buggy source, agreement proves little.

## Counterexample

The search starts at encoding 0 and stops at the first mismatch. A later mismatch is not reported. Fix the predicate, then run the check again. A pass after the fix means every encoding agrees.

## What to do with a pass

A pass is permission to pack the predicate, simulate a separate gate implementation, or use the predicate as one input to a clocked step. It is not permission to skip wiring, sensor, or actuator checks.
