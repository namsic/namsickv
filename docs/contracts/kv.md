# Kv contract

Items under "Decided" were confirmed by the owner.
Items under "Proposed" are Claude's and not confirmed.
Items under "Open" are not settled.

## Decided

### Layers

- Above the engine sits a raw KV layer, and a data model sits on it; the model may be SQL or a document model.
- `kv` is the only layer shared by every model from the start: a raw KV API with a lock manager.
  Records, indexes and queries live inside each model; what turns out to be common is pulled out when a second model exists.
- A model stores records with a primary key and secondary indexes, encoded over KV.
- A model's query planner builds a tree that can be stacked in several layers.
- Raft goes between `kv` and `Storage` later (`raft.md`).

### Concurrency control

- Concurrency control is above the engine: a lock manager locks specific keys.
- Locking serves single-item operations for now.
- Avoiding deadlock is the caller's, and `kv` detects none.
  Callers take their locks in one fixed order; a caller that takes a name it already holds waits on itself forever.

## Proposed

- An operation locks, reads a snapshot, writes one batch, and releases.
  The next holder of any of its locks sees its write, because `Storage::write` returns once the write is visible (`store.md` Concurrent writes).
- `write` does not check locks; which operations lock is the model's choice.
- A lock name is bytes chosen by the caller, not necessarily a key in `Storage`.
- Reads that change nothing, such as a query, read a snapshot and take no lock.
- Not tested: that holding one name does not block another (a failure would hang, not fail), and that a waiter sees the holder's write (the API cannot observe a waiting thread).

## Open

- Range locks.
  An update or delete by filter that is atomic per item locks each item it changes and needs none.
  One that is atomic as a whole has to keep new items out of its range, which needs range locks: a multi-item transaction, outside the single-item scope.
