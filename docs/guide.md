# frozen-guard guide

## Why exhaustive vectors

A Boolean predicate of 4 bits has 16 inputs. Checking all 16 is cheaper than arguing about samples. The check is only as wide as the encoding. If a real input was left out of the bits, the check never saw it.

## Encoding

```text
encoding bit 0 = names[0]
encoding bit 1 = names[1]
```

Names are low bit first: `names[0]` is bit 0, the least significant bit. `pack_named(names, values)` builds that encoding from named Booleans. `bit_named(encoding, names, name)` reads one bit back when you need a label. The expression itself uses numeric indexes.

`pack_named` builds the encoding. It does not check the predicate. After packing, call `eval` or `check` with the numeric expression. A swapped pair of names would pack the wrong bits, so keep one name list for packing and for reading bits back.

`pack_named` requires the two slices to have the same length, and that length must be in `1..=16`. It rejects an empty name and a repeated name. A repeated name would make `bit_named` recover only the first copy.

## Oracle

The oracle is a Rust closure. It is the reference for this check. Write it independently of the expression tree. If both are generated from the same buggy source, agreement proves little.

## Counterexample

The search starts at encoding 0 and stops at the first mismatch. A later mismatch is not reported. Fix the predicate, then run the check again. A pass after the fix means every encoding agrees.

## What to do with a pass

A pass is permission to pack the predicate, simulate a separate gate implementation, or use the predicate as one input to a clocked step. It is not permission to skip wiring, sensor, or actuator checks.
