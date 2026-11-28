# Rebuilding a key from a skiplist node

Decided 2026-11-28 by the owner ("1a로 해"), on Claude's recommendation.

## Decision

- A node's header holds the `seq` and the kind as a `ValueKind`; the key is rebuilt with `InternalKey::new`.
- There is no trailer type.

## Alternatives

- A `Trailer` type and a constructor that takes one, so that rebuilding skips validation.
  A trailer read back from a node comes out of raw arena memory through an unsafe read, so the type adds no guarantee there: it is the same as an unchecked constructor plus the unsafe code's promise.

## Evidence

- `src/storage/skiplist/arena.rs`: the header fields and the unsafe reads.
- The `ValueKind` stored in the header relies on the unsafe code having written a valid discriminant.
