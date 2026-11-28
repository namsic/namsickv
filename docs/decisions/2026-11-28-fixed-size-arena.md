# Fixed-size arena

Decided 2026-11-28 by the owner ("고정 크기로 해", then "panic으로 해"), on Claude's recommendation.
Superseded by 2026-12-02-memtable-memory.md.

## Decision

- The arena is one buffer of fixed size and never grows.
- The caller reserves room for a batch before adding it; an add that does not fit panics.

## Alternatives as presented

- Growing slabs (the original): presented as having no memory upper bound.
  That was wrong: the original's decision 2026-10-11 rolls the memtable at a 4 MiB trigger (`~/dev/namsickv/main/docs/decisions/2026-10-11-automatic-memtable-flush.md:12`).
  The comparison also counted the original's slab retirement problem (`~/dev/namsickv/tasks/storage.md:3`) and its unused `approx_memory_usage`.
- Fixed buffer with reservation (Pebble `memTable.prepare`).

## Why it was superseded

- Its premise, that a growing arena has no bound, was wrong.
