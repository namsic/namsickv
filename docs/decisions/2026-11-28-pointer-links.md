# Skiplist links are pointers

Decided 2026-11-28 by the owner ("포인터로 해 봐"), after "단순한 구현으로".

## Decision

- A link is a pointer to the next node (`AtomicPtr`), not an offset into the arena.

## Alternatives

- `u32` offsets, as Pebble uses: a link takes half the space.
  Every traversal then needs the arena, each step converts an offset to a pointer in unsafe code, offset 0 has to mean null, and the arena is limited to 4 GiB.

## Evidence

- Pebble resolves offsets against one buffer (`~/dev/pebble/internal/arenaskl/arena.go:115`, `getPointer`).
  Pointer links do not depend on one buffer, which is what lets the arena grow by blocks (2026-12-02-memtable-memory.md).
- The claim made at the time, that Pebble uses offsets because of Go's garbage collector, was not checked in Pebble's code.
- The space saved by offsets was not measured.

## Revisit when

- Link memory is measured to matter.
