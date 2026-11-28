# Fixed link count

Decided 2026-11-29 by the owner ("고정 링크로 바꿔"), on the owner's own initiative.

## Decision

- Every node holds links for all `MAX_HEIGHT` (12) levels, whatever its height.
- `MAX_HEIGHT` is defined in the skiplist module ("skiplist에 둬").

## Alternatives

- Links only up to the node's height: a node becomes variable-length.
  The header, links, key and value then have to be laid out and aligned by hand, which is what the discussion before this decision was about.

## Evidence

- On 64-bit targets the links take 96 bytes per node.
- With probability 1/4 the expected height is 4/3, so about 85 bytes per node go unused.
  This was not measured against real entry sizes.

## Revisit when

- Issue #1 in namsic/namsickv (links sized to the height) is taken up.
  Under 2026-12-02-memtable-memory.md, height-sized nodes no longer make a reservation pessimistic.
