# Concurrent writes

Decided 2026-11-28 by the owner ("pebble 방식"), choosing between the options below.

## Decision

- The store accepts concurrent write calls.
- Sequence numbers are assigned in one serialized step; batches are inserted into the memtable concurrently.
- A batch becomes visible only once it and every earlier batch are fully inserted.
- The skiplist supports concurrent adds and reads, linking with CAS.

## Alternatives

- LevelDB: a leader inserts a group of batches alone ([db_impl.cc](https://raw.githubusercontent.com/google/leveldb/main/db/db_impl.cc) `DBImpl::Write`; [skiplist.h](https://raw.githubusercontent.com/google/leveldb/main/db/skiplist.h): "Writes require external synchronization").
  Grouping shares one WAL write among batches; with no WAL, insertion stays on one thread.
- The caller serializes writes: no engine that was checked does this.

## Evidence

- Pebble serializes only sequence assignment and the WAL write, and inserts concurrently (`~/dev/pebble/docs/rocksdb.md`, "Commit Pipeline", line 235).
  Without a WAL, only sequence assignment stays serialized.
- Whether one store is shared by many Raft groups is not decided; a concurrent skiplist serves either case.
- The original's writer mutex (commit e34f771) has no recorded reason and was not used as evidence.
- Not measured: no throughput comparison was run.

## Analysis

Checked against Pebble's code on 2026-12-02; not run here.

- A roll does not wait for the adds under way; a flush does.
  Pebble's `rotateMemtable` drops the memtable's own writer reference and schedules a flush only if it was the last one (`~/dev/pebble/db.go:2904-2906`).
  A memtable is ready to flush only when its writer count is zero (`mem_table.go:191-193`).
- Prefix durability needs only the flush to wait: an immutable memtable's adds finish before it is published.

## Revisit when

- A measurement shows the serialized step or CAS contention limits throughput.
