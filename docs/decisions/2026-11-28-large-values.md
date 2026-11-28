# Large values

Decided 2026-11-28 by the owner ("큰 value 처리 못하는 걸로 하고 넘어가면 되잖아").

## Decision

- Large values are not supported: an add that does not fit in the remaining capacity panics.

## Context

- The open question was what an add does when the fixed-size arena (2026-11-28-fixed-size-arena.md) has no room left.

## Status

- Its premise, the fixed-size arena, was superseded by 2026-12-02-memtable-memory.md, under which an add never fails for lack of room.
- Whether keys and values above some size stay unsupported, refused by the store, is not decided.
  store.md lists the store-side limit as open.
