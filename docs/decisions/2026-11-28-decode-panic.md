# Decoding a malformed key panics

Decided 2026-11-28 by the owner ("panic으로"), after Claude argued for returning an error.

## Decision

- `decode` panics on bytes that are too short or carry an unknown kind.

## Alternatives

- Return an error so the caller can decide what corruption means: an error can be turned into a panic, but not the reverse.
  That only matters if corrupt bytes can reach `decode`.

## Evidence

- The table has to detect corruption and frame each key exactly before decoding (store.md, Open).
  Then malformed bytes reach `decode` only through a framing bug.
- Pebble checksums every block.

## Revisit when

- The table design lets unchecked bytes reach `decode`.
