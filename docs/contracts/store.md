# Store contract

Items under "Decided" were confirmed by the owner.
Items under "Proposed" are Claude's and not confirmed.
Items under "Carried over" come from the original implementation and were judged worth keeping, but the owner has not reviewed them.
Items under "Open" are not settled.
A line marked "Analysis" is reasoning that was not verified by running anything.

## Decided

### Order

- Persistence (tables, flush barriers, `open`, recovery) is built later; `Storage` is written first over memory only.
  The items below that need it stay decided and are not built yet.
- Table writing is not built into the memtable.
- The flush, its thread included, is built with table writing, not now.
  With table writing, a flushed memtable is dropped once its table is registered; no list of flushed memtables is kept (`~/dev/pebble/compaction.go:1851-1853`).
- Rolling is not built now: `Storage` holds one skiplist. When it is built is not decided; see Proposed, Order.
- Reads over a snapshot are built now; see Reads.
- The `Storage` unit (`write` with publishing in order, and reads over a snapshot) is Claude's shape; the owner let Claude try it and did not confirm it.
  Claude's reason: a unit is a concept whose contract is tested at its own API.

### Durability

- The engine has no write-ahead log; the Raft log is the recovery source.
- No write is durable until a flush barrier succeeds.
- A caller whose writes Raft cannot reproduce has to pass a flush barrier before relying on them.
- After a crash, the store holds exactly the batches up to some point in write order, with none missing in between (prefix durability).
  A test is to pin this.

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
- `write` returns only once its batch, and every batch committed before it, is visible to reads.
  Claude's reason: a read is the caller's only way to observe a write, so a return that does not promise visibility promises nothing.

See `../decisions/2026-11-28-concurrent-writes.md` and `../decisions/2026-11-29-seq-per-operation.md`.

### Memtable

- There is no memtable layer: a memtable is a skiplist the store holds, and the store adds a batch's operations to it.
  The skiplist is a data structure and knows nothing of batches.
- The store takes a batch's `seq`s and its reference to the memtable in one step, and tracks the adds under way itself.
- Which memtables a read sees, before and after a flush, and filtering a read by visibility are the store's.
- The memtable new batches go to is the mutable memtable; rolled memtables are immutable memtables.
  Immutable means that no new batch is given to it; adds already given to it may still be under way (`~/dev/pebble/mem_table.go:80-84`).
- The skiplist's memory grows as entries are added, and an add never fails for lack of room; one memtable's memory needs no exact cap.
- The store rolls a memtable once the bytes its skiplist holds pass 4 MiB.
  It may go past that: nothing is reserved before a batch goes in, and a larger batch goes in whole.

See `../decisions/2026-11-28-skiplist-memtable-boundary.md` and `../decisions/2026-12-02-memtable-memory.md`.

### Flush

- One dedicated thread, owned by `Storage`, flushes; a write only wakes it.
  Chosen over a task on an async runtime: once a flush writes tables it is blocking I/O, which an async runtime would hand to a blocking thread anyway.
  Also weighed: writes flushing, which would need flushes from different writes ordered among themselves and would put table I/O on a caller's write; and Pebble's goroutine per flush with a `flushing` flag (`~/dev/pebble/compaction.go:1376-1389`).
  Cost: a thread, a wakeup, and stopping and joining it in `Drop`.
  Revisit if one process holds many `Storage`s: a thread each then costs, and the comparison is with a shared thread pool.
  Whether one store serves many Raft groups is not decided (`../decisions/2026-11-28-concurrent-writes.md`).

### Reads

- Reads go through a snapshot, which fixes the `seq` below which entries are visible to it: the visible bound when it is taken.
  It does not see writes made after it, however many times it is read.
- A snapshot reads through an iterator that starts at the first key or at the first key at least a given key, moves forward and yields, for each key, the newest version visible to the snapshot, skipping a key whose newest visible version is a delete.
  It has no end bound; the caller stops it.
  Claude's reasons: no contract item needs an end bound, `get` needs only where to start, and a standard iterator can be stopped by the caller.
- `get` is a snapshot's and is built on the scan: it answers with the first entry `seek(key)` yields if its user key is the key, and otherwise that the key is absent, as Pebble's `get` does (`~/dev/pebble/get.go:26-50`).
  Claude's reason for putting it on the snapshot: it then reads at the same point as the snapshot's iterators.
  No `Storage::get` is kept beside it: no contract item needs both.
- A snapshot holds the store and its `seq`, not the sources it reads; which memtables and tables an iterator reads is taken when the iterator is made.
  Claude's reason, resting on its reading, not confirmed, that what is built now must not need rewriting when I/O arrives: a snapshot taken before a flush is read after it from tables. Pebble does the same (`~/dev/pebble/snapshot.go:21-24`, `:65-67`, `db.go:1142`).
- Dropping overwritten versions that a live snapshot still sees is an optimization and comes later.
  Until then the store keeps every version and does not track which snapshots are live.
- `get` walks every deleted key between the target and the next live key before it answers `None`; it costs time only and is left for later optimization.

### Point lookups

- Each table records the highest `seq` it holds.
- The contract is only that `get` returns the newest visible version; that a table with a larger number holds newer versions is not part of it.
- How `get` decides to stop searching tables is deferred to the compaction design in M2.
  Until compaction exists, stopping in table-number order and stopping by comparing against each remaining table's highest `seq` behave the same.

See `../decisions/2026-11-28-point-lookup-stop.md`.

### API

- The write and read shapes are provisional.
- The store exposes no durability API.
- The reads and `open`/`create` under "Carried over" stay there until they are reviewed.

### Panics

- A panic aborts the process (`panic = "abort"` in `Cargo.toml`), so no behaviour after a panic is designed.
- Test builds ignore that setting and unwind, so a panicking test fails alone.

### Not tested

- Concurrent writes, the visible bound as a prefix of commit order, and the wait in `write`.
  Through the store's API a test cannot make an earlier batch's add finish after a later one's; a test of many writes from many threads fails on wrong code only in some orders, so it depends on chance; holding an add under way needs a point in `write` that only tests use.
  The single-thread case, a snapshot taken after `write` returns sees the batch, is tested.
  Analysis backed by a scratch run (2026-12-19): with the first batch's add delayed 300 ms, a second write started 50 ms in returned at 300.5 ms, and a read right after it saw both batches.

## Proposed

### Order

- Rolling, the flush thread, tables and reads over several memtables and tables are built together.
  Claude's reasons: memtables need to be several only once a flush writes one to a table while writes go on; once data is spread over several memtables and tables, a read that does not merge them misses what was written.

### Shape

- `Iter` yields copies of the user key and the value.
  Claude's reason, inferred and not run: once rolled memtables are held in `Arc`s and tables are read, an iterator cannot lend out data it holds through `Iterator`.
- Leave out `Storage::put` and `Storage::delete`, and `Flushed` and `path(number)`: no item in this file needs them.

### Writes

- In the same serialized step that gives a batch its `seq`s, the batch is given to the mutable memtable; a memtable past its threshold is rolled there first.
- A batch is defined by the store's write API: its operations become visible together and survive a crash all or none.

### Flush

- A flush takes the oldest immutable memtable once the visible bound reaches the `seq` it ends at; every add into it and the memtables before it is then done, so what is flushed is always a prefix of the writes.
- A flush keeps the memtable readable until its table is registered (from Carried over, not reviewed) and writes the table outside the state lock (Claude's, no requirement).
- No bound on the number of immutable memtables: nothing in Decided bounds the store's memory or the number of memtables.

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

### Reads

- `get` returns the newest visible version of a key; a tombstone answers that the key is absent.
- A snapshot returns the same before and after a flush.

### Flushing

- When a flush barrier succeeds, every write made before the call is in tables.
- A table is published atomically: it is written under a temporary name, synced, renamed into place, and the directory is synced.
- A failed flush is remembered; later flushes fail until the store is reopened, and the memtable whose flush failed stays readable.

Analysis: prefix durability holds in the original because a batch lands in one memtable, memtables are published in write order, and publication stops at the first failure.

### Sequence numbers

- `Storage` allocates `seq`; it does not appear in the API.
- `seq` is arrival order and is not replicated.
- `open` resumes one past the highest `seq` any table holds.

## Open

- A scan cannot report an I/O error or corruption in the middle of iteration; once tables are read, reporting an error changes `Iter`'s item type or adds a way to report it.
- Testing an iterator over versions of a key spread over several memtables and tables needs a roll past 4 MiB: a test either writes that much or needs a way to change the threshold, which no Decided item gives. Decided when rolling is built.
- Whether to remove `Flushed` and `path(number)`, which expose table numbers and ranges.
- With no durability API, nothing lets a caller pass a flush barrier, which Durability requires of a caller whose writes Raft cannot reproduce.
- The store has to refuse, with an error, a key or a value too large for the skiplist; the limit and the shape of the error are open.
  See `../decisions/2026-11-28-large-values.md`.
- The table has to detect corruption, and frame each key exactly, before it hands bytes to key decoding, because decoding panics on bytes that are no key's encoding.
- When to flush other than on a roll.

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
