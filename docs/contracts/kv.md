# Kv contract

This is a working draft.
Items under "Decided" were confirmed by the owner.
Items under "Proposed" are Claude's design judgments that the owner has not confirmed; they are not decisions.
Items under "Open" are not settled.

## Decided

### Layers

- Above the engine sits a raw KV layer, and a data model sits on it; the model may be SQL or a document model (owner, 2026-12-19: "raw kv가 아래에 있고, 그 위에 얹는 게 SQL일수도, Document일수도 있게").
- `kv` is the only layer shared by every model from the start: a raw KV API with a lock manager.
  Records, indexes and queries live inside each model; what turns out to be common is pulled out when a second model exists (owner, 2026-12-19: "응. 그 구조로 생각중이었어", to Claude's proposal).
- A model stores records with a primary key and secondary indexes, encoded over KV (owner, 2026-12-19: "제안대로 할건데").
- The first model is a document model (owner, 2026-12-19: "첫 모델은 document로").
- A model's query planner builds a tree that can be stacked in several layers (owner, 2026-12-19: "쿼리 플래너는 트리 구조로 여러 층 쌓을 수 있게 만드려고").
- Raft goes between `kv` and `Storage` later (`raft.md`; owner, 2026-12-19: "namsickv에서는 엔진 위에 raft 얹을거고").

### Concurrency control

- Concurrency control is above the engine: a lock manager locks specific keys (owner, 2026-12-19: "동시성 제어도 엔진 위쪽에서 lock manager같은걸로 특정 key에 대한 락 잡게끔 해야 할 것 같고").
- Locking serves operations on one document at a time (owner, 2026-12-19: "일단은 단건으로 하자").
- Avoiding deadlock is the caller's, and `kv` detects none (owner, 2026-12-19: "데드락은 호출자 책임").
  Callers take their locks in one fixed order; a caller that takes a name it already holds waits on itself forever.

## Proposed

The owner answered "확인했어" (2026-12-19) to an earlier version of this section, in which `lock` took every name of an operation at once; whether that confirmed it was not said.
The section was rewritten after that, for one-name locks on the owner's "고쳐"; the rewritten section has not been confirmed.

### Locking

- A lock is taken one name at a time and held by a guard; dropping the guard releases it.
  An operation that needs several names takes several locks (owner, 2026-12-19: "아니 그냥 락을 여러 개 잡는거잖아", then "고쳐").
  It replaced a `lock` that took every name of an operation at once and returned one guard for all of them: an update that computes the new document from the old one learns its new unique values only after reading under the primary key's lock.
- An operation locks, reads a snapshot, writes one batch, and releases.
  The next holder of any of its locks sees its write, because `Storage::write` returns once the write is visible (`store.md` Concurrent writes).
- Locks are exclusive.
- Taking a lock held by another guard waits until it is released.
- A document operation takes its primary key's lock first, then its unique index locks in a fixed order, so no deadlock forms (Decided, Concurrency control).
- `write` does not check locks; which operations lock is the model's choice.
- A lock name is bytes chosen by the caller, not necessarily a key in `Storage`.
  A document operation locks its primary key and, for each unique index, the index and the new value, so a uniqueness check is a point lock even when the index key also holds the primary key.
- Reads that change nothing, such as a query, read a snapshot and take no lock.

### Shape (provisional)

- `Kv::lock(&self, name) -> Guard<'_>`, `Kv::snapshot()`, `Kv::write(&Batch)`.

### Tests

- No test checks that holding one name does not block another: it would guard only the name comparison, and a failure would hang instead of failing (owner, 2026-12-19: "지워").
- No test checks that a waiter sees the holder's write: the public API cannot observe that a thread is waiting, so such a test would catch a `lock` that does not wait only by chance (owner, 2026-12-19: "지워").

## Open

- Range locks.
  An update or delete by filter that is atomic per document locks each document it changes and needs none.
  One that is atomic as a whole has to keep new documents out of its range, which needs range locks; that is a multi-document transaction, outside the single-document scope (owner raised range locks for update and delete, 2026-12-19).
