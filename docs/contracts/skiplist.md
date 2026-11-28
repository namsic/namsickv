# Skiplist contract

Items under "Contract" are what the store above relies on; changing one changes its callers.
Items under "Implementation" are how the current code meets the contract; they can change without changing callers.
An item followed by a "Decision:" line was decided by the owner; the file it names holds the reasons.

## Contract

- Entries are kept in `InternalKey` order.
  Nothing is removed or rewritten; the whole skiplist is dropped at once.
  Test: `iter_yields_every_entry_in_key_order`.
- Adding an entry is one call. It may run on many threads at once, and reads run concurrently with it.
  No test; see "Testing".
  Decision: `../decisions/2026-11-28-concurrent-writes.md`.
- Adding an entry whose key is already present panics.
  Decision: `../decisions/2026-11-28-duplicate-key-panic.md`.
- Adding an entry whose user key or value is 4 GiB or longer panics.
  No test: the input does not fit in the memory of the machine it was written on.
  The owner chose to panic where the length is stored (2026-12-05: "바꿔"); before, it panicked by chance when the bytes were copied.
- Adding an entry never fails for lack of room; the skiplist's memory grows as entries are added.
  Test: `add_many_and_large_entries_keeps_them_all`.
  Decision: `../decisions/2026-12-02-memtable-memory.md`.
- The skiplist reports how many bytes of memory it holds.
  Test: `held_bytes_covers_every_entry_added`.
  Decision: `../decisions/2026-12-02-memtable-memory.md`.
- An iterator starts either at the first entry or at the first entry whose user key is at least a given user key, and moves forward only.
  Tests: `iter_yields_every_entry_in_key_order`, `seek_starts_at_first_user_key_at_least_target`.
  Decision: `../decisions/2026-11-28-key-order-and-encoding.md`.
- An iterator never yields an entry that is not fully written.
  No test; see "Testing".
- Whether an entry added after an iterator was created becomes visible to it is unspecified.

## Implementation

### Adding entries

- An add draws the node's height, allocates the node from the arena, fills it and links it.
- An add searches by the whole key.

### Nodes and memory

- The arena hands out space by bumping an offset in its current block, and adds a block when that one is full; a node never moves.
  A block is 512 KiB; a node larger than a quarter block gets a block of its own, and the current block stays.
  The bytes held are the sum of the blocks' sizes, provisionally.
  Decision: `../decisions/2026-12-02-memtable-memory.md`.
- A node is a header followed by the user key's bytes and the value's bytes.
  The header holds links for all 12 levels, the node's height, the `seq`, the kind as a `ValueKind`, and the lengths of the user key and the value as `u32` each.
  Decision: `../decisions/2026-11-29-fixed-link-count.md`.
- Links are pointers to nodes.
  Decision: `../decisions/2026-11-28-pointer-links.md`.
- A node's key is rebuilt with `InternalKey::new` from the header's `seq` and kind.
  There is no trailer type.
  Decision: `../decisions/2026-11-28-key-from-node-header.md`.
- A node rises one more level with probability 1/4, up to 12 levels, and every search starts from the top level.
  Decision: `../decisions/2026-11-28-skiplist-height.md`.

### Testing

- The `SAFETY` comments were removed from the code on 2026-12-04.
  The owner did not judge them unnecessary; they were removed because of how Claude handled them: it rewrote them repeatedly, made them bloated, pushed wording rules of its own as if they were decided, and made claims about them before checking the code.
- No test runs threads, and no written reasoning backs the two concurrency items under "Contract" (concurrent adds and reads; an iterator never yields an entry that is not fully written).

## References

- `~/dev/pebble/internal/arenaskl/node.go`, `skl.go`, `iterator.go`, `arena.go`
- `~/dev/pebble/merging_iter.go`, `mem_table.go`
