# Skiplist and memtable boundary

Decided 2026-11-28 by the owner ("그 기준으로 정해"), on Claude's recommendation.

## Decision

- The skiplist is a data structure: it knows key order, concurrency and memory layout.
  It does not know what `seq` means, snapshots, batches or lifecycles.
- The memtable is one generation of the store's write path.

## Changed since

- 2026-11-29: the memtable's lifecycle no longer includes "flushed" (owner, "바꿔").
- 2026-12-02: the skiplist no longer reports a capacity or a node size; it reports the bytes it holds (2026-12-02-memtable-memory.md).

## Evidence

- The original and Pebble split the same way: Pebble's `arenaskl` against its `memTable` (`~/dev/pebble/mem_table.go`), which owns reservation, writer counting and batch application.
