# Adding a duplicate key panics

Decided 2026-11-28 by the owner ("panic으로 해"), on Claude's recommendation.

## Decision

- Adding an entry whose key is already present panics inside the skiplist.

## Alternatives

- Return an error, as the original (`false`) and Pebble (`ErrRecordExists`) do.
  The caller cannot undo a partly inserted batch, since later batches' visibility waits on it; it could only stop using the store, which would need a new state.
- Do not check: a duplicate node can break the order invariant.

## Evidence

- Every operation gets its own `seq` (2026-11-29-seq-per-operation.md), so a duplicate comes only from a bug in the store.
- After a panic interrupts a write, later writes and flushes are refused (store.md, Carried over), so no new state is needed.
