# Store contract

This is a working draft.
Items under "Decided" were confirmed by the owner.
Items under "Proposed" are Claude's design judgments that the owner has not confirmed; they are not decisions.
Items under "Carried over" come from the original implementation and were judged worth keeping, but the owner has not reviewed them; they are not decisions.
Items under "Open" are not settled.
A line marked "Analysis" is reasoning that was not verified by running anything.

## Decided

### Durability

- The engine has no write-ahead log; the Raft log is the recovery source.
- No write is durable until a flush barrier succeeds.
- A caller whose writes Raft cannot reproduce has to pass a flush barrier before relying on them.
- After a crash, the store holds exactly the batches up to some point in write order, with none missing in between (prefix durability).
  A test pins this.

### Raft on top

- Raft writes its applied index as an ordinary key in the same batch as a command's effects; the engine does not interpret it.
- Raft truncates its log only up to an applied index that a successful flush barrier made durable.
- Recovery replays the Raft log from the entry after the applied index that survived.

See `../decisions/2026-11-28-raft-log-recovery.md`.

### Concurrent writes

- The store accepts concurrent write calls.
- Sequence numbers are assigned in one serialized step, in the order batches commit.
  Each operation in a batch gets its own `seq`, in the batch's order.
- Batches are linked into the memtable concurrently.
- A batch becomes visible to reads only once that batch and every batch committed before it are fully linked.

See `../decisions/2026-11-28-concurrent-writes.md` and `../decisions/2026-11-29-seq-per-operation.md`.

### Memtable

- The memtable is one generation of the store's write path.
  The skiplist below it is a data structure and knows nothing of batches.
- Which memtables a read sees, before and after a flush, is the store's.
- How a memtable's memory grows and when it is rolled is in `memtable.md`.

See `../decisions/2026-11-28-skiplist-memtable-boundary.md`.

### Point lookups

- Each table records the highest `seq` it holds.
- The contract is only that `get` returns the newest visible version; that a table with a larger number holds newer versions is not part of it.
- How `get` decides to stop searching tables is an implementation choice, deferred to the compaction design in M2.
  Until compaction exists, stopping in table-number order and stopping by comparing against each remaining table's highest `seq` behave the same.

See `../decisions/2026-11-28-point-lookup-stop.md`.

## Proposed

### Durability

- Anything that splits what one flush publishes, such as column families, or publishes out of order, breaks prefix durability and is ruled out.

## Carried over

### Opening

- `create` makes a new directory, fails if it already exists, and syncs its parent.
- `open` reads every table, removes tables that were never published, and refuses a file name it did not give and a table it cannot read.
- `open` accepts an empty directory.

### Writes

- A batch becomes visible as a whole.
- Within a batch, the last operation on a repeated key wins.
- An empty batch does nothing.
- After a panic interrupts a write, later writes and flushes are refused.

### Reads

- `get` returns the newest visible version of a key; a tombstone answers that the key is absent.
- A snapshot scan returns keys from `start`, inclusive, to `end`, exclusive, in key order, one entry per key, skipping tombstones.
- A snapshot does not see writes made after it, and returns the same before and after a flush.
- There is no `get` at a snapshot, because nothing calls one.

### Flushing

- When a flush barrier succeeds, every write made before the call is in tables.
- A table is published atomically: it is written under a temporary name, synced, renamed into place, and the directory is synced.
- A failed flush is remembered; later flushes fail until the store is reopened, and the memtable whose flush failed stays readable.

Analysis: prefix durability holds in the original because a batch lands in one memtable, memtables are published in write order, and publication stops at the first failure.

### Sequence numbers

- `Store` allocates `seq`; it does not appear in the API.
- `seq` is arrival order and is not replicated.
- `open` resumes one past the highest `seq` any table holds.

## Open

- A scan cannot report an I/O error or corruption in the middle of iteration.
  The original could avoid this only because it read every table whole into memory.
- Whether to remove `Flushed` and `path(number)`, which expose table numbers and ranges.
- A flush waits for the adds already under way; a roll does not (see `../decisions/2026-11-28-concurrent-writes.md`, Analysis).
  How the store counts those adds is open.
- The store has to refuse, with an error, a key or a value too large for the skiplist; the limit and the shape of the error are open.
  See `../decisions/2026-11-28-large-values.md`.
- The table has to detect corruption, and frame each key exactly, before it hands bytes to key decoding, because decoding panics on bytes that are no key's encoding.
  Pebble checksums every block; how this table does it is decided with the table.
- Automatic memtable flush, decided in the original repository on 2026-10-11 but never implemented, belongs to M2.

## Later engine features

These have no caller now and are not built.
The design should not rule them out.

- Reporting durability progress, such as the highest batch a finished flush covers, or reading only what is durable, so Raft can truncate without forcing a flush.
- Garbage-collecting MVCC versions during compaction.
- Comparison and bloom filters aware of a timestamp suffix in the user key, for M6.
- Range deletion, for M5 and M7.
- Filtering blocks by properties such as a timestamp interval.

## References

- [Pebble docs/rocksdb.md](https://raw.githubusercontent.com/cockroachdb/pebble/master/docs/rocksdb.md), section "Commit Pipeline"
- [LevelDB db_impl.cc](https://raw.githubusercontent.com/google/leveldb/main/db/db_impl.cc), `DBImpl::Write`
- [CockroachDB #38322](https://github.com/cockroachdb/cockroach/issues/38322)
- [CockroachDB #16624](https://github.com/cockroachdb/cockroach/issues/16624)
- [TiKV RFC #94](https://github.com/tikv/rfcs/pull/94)
- [Disabling Pebble's WAL](https://ahmetb.github.io/etcd-lsm/posts/04-disabling-pebbles-wal/), which claims the same-batch approach fails without giving the failing sequence.
