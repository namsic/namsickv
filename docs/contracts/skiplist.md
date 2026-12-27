# Skiplist contract

Items under "Contract" are what the store above relies on; changing one changes its callers.
An item followed by a "Decision:" line was decided by the owner; the file it names holds the reasons.

## Contract

- Entries are kept in `InternalKey` order.
  Nothing is removed or rewritten; the whole skiplist is dropped at once.
- Adding an entry is one call. It may run on many threads at once, and reads run concurrently with it.
  Decision: `../decisions/2026-11-28-concurrent-writes.md`.
- Adding an entry whose key is already present panics.
  Decision: `../decisions/2026-11-28-duplicate-key-panic.md`.
- Adding an entry whose user key or value is 4 GiB or longer panics; untested, since the input does not fit in memory.
- Adding an entry never fails for lack of room; the skiplist's memory grows as entries are added.
  Decision: `../decisions/2026-12-02-memtable-memory.md`.
- The skiplist reports how many bytes of memory it holds.
  Decision: `../decisions/2026-12-02-memtable-memory.md`.
- An iterator starts either at the first entry or at the first entry whose user key is at least a given user key, and moves forward only.
  Decision: `../decisions/2026-11-28-key-order-and-encoding.md`.
- An iterator never yields an entry that is not fully written.
- Whether an entry added after an iterator was created becomes visible to it is unspecified.
- No test runs threads, and no written reasoning backs the two concurrency items (concurrent adds and reads; no partly written entry is yielded).

## Implementation decisions

The owner decided these; the code shows how they are met.

- Arena blocks and counting held bytes: `../decisions/2026-12-02-memtable-memory.md`.
- Links for all 12 levels in every node: `../decisions/2026-11-29-fixed-link-count.md`.
- Links are pointers: `../decisions/2026-11-28-pointer-links.md`.
- A node's key is rebuilt from the header's `seq` and kind: `../decisions/2026-11-28-key-from-node-header.md`.
- Height: `../decisions/2026-11-28-skiplist-height.md`.
- The `SAFETY` comments were removed for how Claude handled them, not because the owner judged them unnecessary.

## References

- `~/dev/pebble/internal/arenaskl/node.go`, `skl.go`, `iterator.go`, `arena.go`
- `~/dev/pebble/merging_iter.go`, `mem_table.go`
