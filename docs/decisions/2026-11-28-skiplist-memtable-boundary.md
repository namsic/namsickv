# Skiplist and memtable boundary

Decided 2026-11-28 by the owner ("그 기준으로 정해"), on Claude's recommendation.

## Decision

- The skiplist is a data structure: it knows key order, concurrency and memory layout.
  It does not know what `seq` means, snapshots, batches or lifecycles.
- The memtable is one generation of the store's write path.

## Changed since

- 2026-11-29: the memtable's lifecycle no longer includes "flushed" (owner, "바꿔").
- 2026-12-02: the skiplist no longer reports a capacity or a node size; it reports the bytes it holds (2026-12-02-memtable-memory.md).
- 2026-12-12: the store, not the memtable, counts the adds under way (owner, "seq랑 참조 한 번에 처리하는건 store 책임인데, Writer는 memtable이 따로 빼준다고?", then "옮기고").
  Pebble's `memTable` takes its writer reference where it reserves room for the batch (`~/dev/pebble/mem_table.go:199-206`); this memtable reserves nothing (2026-12-02-memtable-memory.md).
- 2026-12-12: the memtable has no lookup by key; `Storage::get` filters by visibility what the memtable's `seek` yields (owner, "옮겨").
  Claude proposed it because nothing decided gives the memtable read work, and what a read sees is the store's (store.md, Memtable and Concurrent writes).
  LevelDB's memtable has a `Get` ([memtable.h](https://raw.githubusercontent.com/google/leveldb/main/db/memtable.h)); Pebble's has none, and its `DB.Get` seeks the iterator a scan uses (`~/dev/pebble/get.go:30-42`).
- 2026-12-19: there is no memtable layer; the store holds skiplists and adds a batch's operations itself (owner, "결국 memtable은 하는것도 없잖아", then "memtable 층 빼").
  The layer had kept only turning a batch into keys with `seq`s; its held bytes, iteration and seek passed the skiplist's through.
  The skiplist side of this decision stands: it still does not know what `seq` means, batches or lifecycles.
  memtable.md was folded into store.md, Memtable.

## Evidence

- The original and Pebble split the same way: Pebble's `arenaskl` against its `memTable` (`~/dev/pebble/mem_table.go`), which owns reservation, writer counting and batch application.
