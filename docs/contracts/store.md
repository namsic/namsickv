# Store contract

This is a working draft.
Items under "Decided" were confirmed by the owner.
Items under "Proposed" are Claude's design judgments that the owner has not confirmed; they are not decisions.
Items under "Carried over" come from the original implementation and were judged worth keeping, but the owner has not reviewed them; they are not decisions.
Items under "Open" are not settled.
A line marked "Analysis" is reasoning that was not verified by running anything.

## Decided

### Order

- Persistence (tables, flush barriers, `open`, recovery) is built later; `Storage` is written first over memtables only (owner, 2026-12-05: "table 지금 안 만들어", "영속은 나중에 한다고").
  The items below that need it stay decided and are not built yet.
- The memtable and `Storage` are completed now, flush included, with disk I/O left out (owner, 2026-12-05: "flush까지 넣어", "실제 디스크 쓰고 읽는 구현 안 할거고 ... IO 빼고 구현 완결시킬거야").
- Table writing is not built into the memtable (owner, 2026-12-09: "테이블 쓰기 구현을 왜 자꾸 memtable에 끼워넣냐고. 디스크 IO 구현에 memtable 구현까지 흔들릴거면 디스크 작업부터 하던가").
- `Storage::get` and publishing in order are built now (owner, 2026-12-12: "넣어").
  `get` was taken out on 2026-12-19 (owner: "get 빼"), after asking "읽기도 flush 들어가면 다 다시 짜고?" when Claude confirmed that a `get` over one skiplist is rewritten once the flush adds memtables and tables.
  When reads are built is not decided; publishing in order and the wait in `write` stay (Decided, Concurrent writes).
- Reads over a snapshot are built now (owner, 2026-12-19: "scan 넣어"); see Reads.
  `get` was added back on them the same day (owner: "get 까지 넣자"), on a snapshot (Reads).
- The flush, its thread included, is built with table writing, not now (owner, 2026-12-19: "flushed 빼", then, asked by Claude what to do with the thread, chose to take it out too and add it back with table writing).
  With I/O left out a flush had nowhere to hand a rolled memtable, which has to stay readable until a table holds its entries, so the thread only moved it from the list of rolled memtables to a `flushed` list that reads treated the same (owner: "I/O가 없는데, flushed는 뭔데? sealed가 flushed라는거야?").
  With table writing, a flushed memtable is dropped once its table is registered; no list of flushed memtables is kept (`~/dev/pebble/compaction.go:1851-1853`).
- Rolling is not built now (2026-12-19): Claude proposed taking it out at 13:33, and the owner went on to "그냥 skiplist 그대로 노출하지? memtable 하난데?".
  `Storage` holds one skiplist, and the memtable as a generation of the write path does not exist yet.
  When rolling is built is not decided; see Proposed, Order.
- The `Storage` unit was rebuilt as `write` and `get` over that skiplist, with publishing in order and the wait in `write`, on Claude's proposal; the owner answered "어디 마음대로 해 봐", which let Claude try it and did not confirm it.
  Claude's reason: a unit is a concept whose contract is tested at its own API, as the key and the skiplist were before anything called them.
  `get` was then taken out (above), so the unit is `write` with publishing in order and the wait.
  Reads over a snapshot, `get` included, were then added to it (above; Reads).
  It replaced, the same day, a split into a write unit and a read unit (owner: "쓰기만 해", on Claude's proposal), whose criterion was that a part goes with what observes it; the owner's "왜 그냥 raft도 한 번에 넣지" showed that the criterion has no stopping point.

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
- `write` returns only once its batch, and every batch committed before it, is visible to reads (owner, 2026-12-18: "승인으로", on Claude's proposal in `../review/storage.md`, R1).
  The reason was Claude's: a read is the caller's only way to observe a write, so a return that does not promise visibility promises nothing.

See `../decisions/2026-11-28-concurrent-writes.md` and `../decisions/2026-11-29-seq-per-operation.md`.

### Memtable

- The memtable is one generation of the store's write path.
  The skiplist is a data structure and knows nothing of batches.
- There is no memtable layer: a memtable is a skiplist the store holds, and the store adds a batch's operations to it (owner, 2026-12-19: "결국 memtable은 하는것도 없잖아", then "memtable 층 빼").
  By then the layer only turned a batch into keys with `seq`s and passed the skiplist's methods through; the items below had moved everything else to the store.
- Which memtables a read sees, before and after a flush, is the store's.
- The store takes a batch's `seq`s and its reference to the memtable in one step, and tracks the adds under way itself (owner, 2026-12-12: "seq랑 참조 한 번에 처리하는건 store 책임인데, Writer는 memtable이 따로 빼준다고?", then "옮기고").
  How it tracks them is the store's implementation; since 2026-12-19 it chains each batch to the one before it (Implementation).
- `Storage::get` filters by visibility what the skiplist's `seek` yields (owner, 2026-12-12: "옮겨", on Claude's proposal, whose reason was that filtering a read by visibility is the store's).
  With `get` built on the snapshot's iterator (Reads), the iterator applies this filter.
- The memtable new batches go to is the mutable memtable; rolled memtables are immutable memtables (owner, 2026-12-19: "mutable, immutable로 바꿔").
  These are the usual LSM terms (`~/dev/pebble/db.go:399`, `~/dev/pebble/flushable.go:21`).
  Immutable means that no new batch is given to it; adds already given to it may still be under way, as Pebble counts in `writerRefs` (`~/dev/pebble/mem_table.go:80-84`).
- The skiplist's memory grows as entries are added, and an add never fails for lack of room.
- One memtable's memory needs no exact cap.
- The store rolls a memtable once the bytes its skiplist holds pass a threshold (owner, 2026-12-05: "옮겨").
  It may go past the threshold: nothing is reserved before a batch goes in, and a batch larger than the threshold goes in whole.
- The threshold is 4 MiB.
- Rolling, and with it the mutable and immutable memtables, is not built now (Order); when it is built is not decided (Proposed, Order).

See `../decisions/2026-11-28-skiplist-memtable-boundary.md` and `../decisions/2026-12-02-memtable-memory.md`.

### Flush

- One dedicated thread, owned by `Storage`, flushes; a write only wakes it (owner, 2026-12-11: "스레드로 해").
  The owner chose it over flushing as a task on an async runtime, after Claude's comparison: once a flush writes tables it is blocking I/O, which an async runtime would hand to a blocking thread anyway.
  Claude also weighed writes flushing, which would need flushes from different writes ordered among themselves and would put table I/O on a caller's write, and Pebble's goroutine per flush with a `flushing` flag letting one run at a time (`~/dev/pebble/compaction.go:1376-1389`).
  Cost: a thread, a wakeup, and stopping and joining it in `Drop`.
  Revisit if one process holds many `Storage`s: a thread each then costs, and the comparison is with a shared thread pool.
  Whether one store serves many Raft groups is not decided (`../decisions/2026-11-28-concurrent-writes.md`).
- Not built yet (Order).

### Reads

- When both exist, `get` is built on the scan: it scans from the key and answers with the first entry if its user key is the key (owner, 2026-12-19: "get을 scan 위에 얹는 쪽으로 정리해").
  Pebble's `get` does the same (`~/dev/pebble/get.go:26-50`).
  With the iterator below, that is the first entry `seek(key)` yields.
- The scan is built now (owner, 2026-12-19: "scan 넣어").
  On 2026-12-19 Claude had built `get` as a `seek` of the one skiplist, not on the scan, saying both answer the same with one skiplist; that compared results and decided neither whether the scan is built nor `get`'s shape, and `get` was then taken out (Order).
  `get` was built first because Claude took it as the simplest read (2026-12-05), not by comparison with the scan.
- Reads go through a snapshot (owner, 2026-12-19: "snapshot 넣어", on Claude's proposal of a `Snapshot` holding the visible bound).
  A snapshot fixes the `seq` below which entries are visible to it: the visible bound when it is taken.
  It does not see writes made after it, however many times it is read.
- A snapshot reads through an iterator that starts at the first key or at the first key at least a given key, moves forward and yields, for each key, the newest version visible to the snapshot, skipping a key whose newest visible version is a delete (owner, 2026-12-19: "Iter가 나은 것 같은데", then "바꿔", on Claude's proposal).
  It has no end bound; the caller stops it.
  Claude's reasons: no contract item needs an end bound, `get` on the scan needs only where to start, and a standard iterator can be stopped by the caller.
  It replaced, the same day, a scan from `start` to before `end` with both bounds required (owner: "양 쪽 대 필수"), after Claude had proposed `end` as an `Option` and the owner asked whether that put an implementation limit into the interface ("구현 제약을 인터페이스에 그대로 반영하겠다는거네").
  Pebble's iterator, checked then, takes optional lower and upper bounds apart from where it is positioned, moves both ways and reports errors separately (`~/dev/pebble/options.go:169-178`, `iterator.go:1328-2626`); this is reference, not a reason.
- `get` is a snapshot's: it answers with the first entry the snapshot's `seek(key)` yields if its user key is the key, and otherwise that the key is absent (owner, 2026-12-19: "get 까지 넣자", then "바꿔", on Claude's proposal to move it from `Storage` to `Snapshot`).
  Claude's reason: reads go through a snapshot (above), and a `get` on the snapshot reads at the same point as the snapshot's iterators.
  Claude first put it on `Storage`, citing Carried over ("There is no `get` at a snapshot") and where `get` had been on 2026-12-12; the owner asked "snapshot get이 아닌 이유는?".
  No `Storage::get` is kept beside it: no contract item needs both.
- A snapshot holds the store and its `seq`, not the sources it reads; which memtables and tables an iterator reads is taken when the iterator is made (owner, 2026-12-19: "바꿔", on Claude's proposal).
  The reason is the owner's rule that what is built now must not need rewriting when I/O arrives (12-09: "...나중에 IO 들어갈 때 다시 다 고쳐 쓰는걸 내가 주장했다는거네?"; 12-19: "읽기도 flush 들어가면 다 다시 짜고?"): a snapshot taken before a flush is read after it from tables.
  Pebble's `Snapshot` holds the DB and a `seqNum`, and each iterator loads the read state when it is made (`~/dev/pebble/snapshot.go:21-24`, `:65-67`, `db.go:1142`).
- Dropping overwritten versions that a live snapshot still sees is an optimization and comes later (owner, 2026-12-19: "최적화는 나중에").
  Until then the store keeps every version, and it does not track which snapshots are live; Pebble keeps a list of them for flushes and compactions (`~/dev/pebble/snapshot.go:29-33`, `compaction.go:2717`).

### Point lookups

- Each table records the highest `seq` it holds.
- The contract is only that `get` returns the newest visible version; that a table with a larger number holds newer versions is not part of it.
- How `get` decides to stop searching tables is an implementation choice, deferred to the compaction design in M2.
  Until compaction exists, stopping in table-number order and stopping by comparing against each remaining table's highest `seq` behave the same.

See `../decisions/2026-11-28-point-lookup-stop.md`.

### API

- The type is `Storage` (owner, 2026-12-05: "Storage로 해"); `Store` was ruled out.
- Batch writing has a shape, and it is provisional: `Batch` with `put` and `delete`, and `Storage::write(&self, &Batch)`.
  It was shaped first so that the memtable could be built (owner, 2026-12-05: "store API부터 정해", then "그렇게 해").
  `Batch` is in `src/storage/batch.rs`; `Storage` is in `src/storage.rs`.
- The store exposes no durability API (owner, 2026-12-05: "빼").
- The reads and `open`/`create` under "Carried over" stay there until they are reviewed.
- `Batch` is exported from `storage`, since `Storage::write` takes it (owner, 2026-12-19: "batch 내보내").
  Until then no code outside `storage` could build one.
- Reading has a shape, and it is provisional: `Storage::snapshot(&self) -> Snapshot<'_>`; `Snapshot::get(&self, user_key) -> Option<Vec<u8>>`; and `Snapshot::iter(&self)` and `Snapshot::seek(&self, start)`, which return `Iter`, a standard `Iterator`.

### Panics

- A panic aborts the process (owner, 2026-12-19: "panic 나면 abort로 해"): `Cargo.toml` sets `panic = "abort"` for the dev and release profiles.
  So no behaviour after a panic is designed.
- Test builds ignore that setting and unwind, so a panicking test fails alone (checked 2026-12-19 on a scratch project with a `#[should_panic]` test).

## Proposed

### Order

- Rolling, the flush thread, tables and reads over several memtables and tables are built together (Claude, 2026-12-19).
  Claude's reasons: memtables need to be several only once a flush writes one to a table while writes go on (13:31); once data is spread over several memtables and tables, a read that does not merge them misses what was written (13:59, 14:29).
  The owner's "I/O 할때 스레드 만들고 roll하고 테이블 정하고 한다고. 그때 다 필요하니까." (13:32) restated Claude's 13:31 claim; Claude recorded it as an owner decision under Decided, Order until the owner asked "내가 했다고?" the same day.

### API

- Leave out `Storage::put` and `Storage::delete`, and `Flushed` and `path(number)`: no item in this file needs them (Claude, 2026-12-05).

### Writes

- In the same serialized step that gives a batch its `seq`s, the batch is given to the mutable memtable; a memtable past its threshold is rolled there first.
  The entries are added to the skiplist afterwards, concurrently with other batches, and each add allocates, fills and links its node.
  Moved from memtable.md on 2026-12-05, since the store rolls.
- A batch is defined by the store's write API: its operations become visible together and survive a crash all or none.
  Moved from memtable.md on 2026-12-19, when the memtable layer was removed.

### Flush

Proposed by Claude on 2026-12-09; the owner has not confirmed it.
It rests on Claude's reading, not confirmed, that the structure built now must not need rewriting when disk I/O arrives: when Claude said it had read "디스크 IO 구현에 memtable 구현까지 흔들릴거면..." as "do not reason from later I/O", the owner answered "나중을 근거로 하는걸 내가 문제 삼았었다고? 그러면 지금은 flush 다 빼고 메모리만 고려해서 구현했다가, 나중에 IO 들어갈 때 다시 다 고쳐 쓰는걸 내가 주장했다는거네?", and Claude's statement of that reading with "다시 해".
Behaviour after a panic is not weighed: the owner asked "panic 났을 때는 대체 왜 따지고 있는지" when Claude counted a panic mid-add against counting the adds in the memtable (`holds`, since removed).

- With table writing, a flush keeps the memtable readable until its table is registered (from Carried over, Reads and Flushing, not reviewed) and writes the table outside the state lock (Claude's, no requirement).
- Withdrawn by Claude on 2026-12-11: at most one immutable memtable waits, and a write that has to roll while it is there waits.
  Its reason, that memtables pile up once table writing makes a flush slower than writes and that adding the wait then changes the write path, says only when to add a bound if one is needed.
  Nothing needs one: Decided bounds neither the store's memory nor the number of memtables, `../decisions/2026-12-02-memtable-memory.md` lets one memtable pass the threshold and leaves what the threshold is for undecided, and the transcripts hold no owner word asking for a bound.
  The owner's "기록 업데이트해" (2026-12-09), said after the bound was proposed, asked for the record, not for the bound.

### Durability

- Anything that splits what one flush publishes, such as column families, or publishes out of order, breaks prefix durability and is ruled out.

## Implementation

Written by Claude on 2026-12-05 and rewritten on 2026-12-12 and 2026-12-19 (Decided, Memtable and Order).
The owner has not confirmed these shapes, except the chain of channels in `write` (owner, 2026-12-19: "채널 구조로 바꿔").

- `Storage` holds the state lock and one skiplist; the state is the next `seq`, the visible bound, and the receiving end the last batch left (`last_published`).
  `Storage::new` starts it with a receiving end that already holds a signal, so the first batch waits like every other and passes at once (owner, 2026-12-19: "미리 신호 넣는 방식으로 바꿔").
  It replaced an `Option` that was `None` only before the first batch, and a branch in `write` for that case.
  The skiplist is never replaced, so `Storage` holds it directly and an add borrows it.
- `Storage::write` returns at once for an empty batch (Carried over, Writes).
  Otherwise, in one lock, it takes the batch's `seq`s and swaps a new channel's receiving end for the one the batch before it left.
  Outside the lock, it adds each operation to the skiplist, with the `seq`s from its first `seq` upward in the batch's order (Decided, Concurrent writes).
  It then waits for the batch before it to signal, sets the visible bound to the `seq` after its batch, and signals the batch after it.
  So a batch becomes visible only after every batch before it, and `write` returns only then (Decided, Concurrent writes).
  A signal sent before the next batch waits stays in the channel.
  `Batch::len` was added for this, since `write` takes that many `seq`s (2026-12-05).
  It returns nothing: nothing in it can fail yet.
- `seq`s start at 0.
- `Storage::snapshot` reads the visible bound in the state lock.
- `Snapshot` holds `&Storage` and that bound; `iter` and `seek` open the skiplist's iterator from the start or at `start` outside the lock.
  `Iter` skips entries at or above the bound and every version of a key after its first, and yields the first if it is a put.
  A private `Snapshot::entries` builds an `Iter` from a skiplist iterator for both; Claude's, kept so that the two differ only in where they start.
- `Snapshot::get` takes the first item of its own `seek(user_key)` and returns the value if the key matches.
  For a deleted key the iterator skips on to the next live key, so `get` walks every deleted key in between before it answers `None`; Pebble's `get` stops at the key with `SeekPrefixGE` (`~/dev/pebble/get.go:42`).
  Found 2026-12-19 and left: it costs time only, and optimization comes later (owner: "최적화는 나중에").
- `Iter` yields copies of the user key and the value, `(Vec<u8>, Vec<u8>)` (Claude's, not confirmed).
  Claude's reason: once rolled memtables are held in `Arc`s and tables are read, an iterator cannot lend out data it holds through `Iterator`; inferred, not run.
- `Iter` reports no error; how an iterator reports an I/O error is open (Open).
- `Storage` and the skiplist each implement `Default` by calling `new` (owner, 2026-12-19: "Default 구현해" for the skiplist).
  The Rust API Guidelines expect a type to have both a `new` constructor and `Default`, with the same behaviour, either implemented in terms of the other (C-CTOR).
  `Storage` and its state derived `Default` until the receiving end replaced the `Option` the same day: a `Receiver` has no `Default`.
  Nothing calls the skiplist's `Default` now; it was added for `mem::take` when the store rolled, then used by that derive.
- `Storage` tests read through a snapshot: `get_returns_newest_version`, `get_deleted_key_returns_none`, `get_absent_key_returns_none`, `iter_yields_newest_version_of_each_key_in_key_order`, `seek_starts_at_first_key_at_least_target`, `iter_deleted_key_skips_it`, `iter_key_repeated_in_batch_yields_last_operation`, `iter_write_after_snapshot_is_not_seen`.
  They use only the store's API and stay valid once memtables and tables are merged, but none covers versions of a key spread over several sources; see Open.
  The two `get` tests before 2026-12-19, `get_key_repeated_in_batch_returns_last_operation` and `get_returns_newest_version_of_each_key`, went with the `get` taken out then.
- Not tested in the repository: concurrent writes, the visible bound as a prefix of commit order, and the wait in `write` (Decided, Concurrent writes) (owner, 2026-12-19: "진행해", on Claude's proposal for R5 in `../review/storage.md`).
  Through the store's API a test cannot make an earlier batch's add finish after a later one's; a test of many writes from many threads fails on wrong code only in some orders, so it depends on chance.
  Holding an add under way needs a point in `write` that only tests use, the kind removed on 2026-12-09 ("콜백 빼").
  The evidence is the chain in `write` and the scratch run below.
  The single-thread case, a snapshot taken after `write` returns sees the batch, is covered by the tests above.
  On 2026-12-19, while `get` existed, a scratch copy delayed the first batch's add by 300 ms: a second write, started 50 ms in, returned at 300.5 ms, and a read right after it saw both batches.
- A panic in a write aborts the process (Decided, Panics).
- Removed on 2026-12-19: `Storage::get(&self, user_key) -> Option<Vec<u8>>` read the visible bound in the lock, then sought the skiplist outside it; the newest version of the key below the bound answered, a tombstone answered that the key is absent, and it returned a copy of the value.
- Replaced on 2026-12-19:
  - The set of first `seq`s of the adds under way (`adds_under_way`), with the bound at its smallest, and a condition variable on which every waiting write woke whenever the bound rose (R2 in `../review/storage.md`).
    Claude chose the set on 2026-12-12 without the owner confirming it.
  - Rolling: the store rolled the mutable memtable at the start of a write once it held 4 MiB, and kept the immutable memtables in a list that `get` read newest first; each memtable was in an `Arc` so that an add could continue after a roll.
- The removed flush, for when it is built again:
  - The store flushed by itself: with no durability API (Decided, API), no caller can start one.
  - The thread took the oldest immutable memtable once the visible bound reached the `seq` it ends at, the first `seq` of the batch that rolled it.
    Every add into it and into the memtables before it is then done, so what is flushed is always a prefix of the writes (Decided, Durability).
  - A function `Storage::new` took, to hand an immutable memtable's entries to, had only tests as callers and was removed earlier (owner, 2026-12-09: "콜백 빼").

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
- A snapshot scan returns keys from `start`, inclusive, to `end`, exclusive, in key order, one entry per key, skipping tombstones.
  Replaced by the iterator in Decided, Reads, which has no end bound.
- A snapshot does not see writes made after it, and returns the same before and after a flush.
  The first half is in Decided, Reads.
- There is no `get` at a snapshot, because nothing calls one.
  Replaced: `get` is a snapshot's (Decided, Reads).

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

- A scan cannot report an I/O error or corruption in the middle of iteration.
  `Iter` yields plain pairs now; once tables are read, reporting an error changes its item type or adds a way to report it.
- Testing an iterator over versions of a key spread over several memtables and tables needs a roll, which happens past 4 MiB (Decided, Memtable): a test either writes that much or needs a way to change the threshold, which no Decided item gives.
  Decided when rolling is built.
  The original could avoid this only because it read every table whole into memory.
- Whether to remove `Flushed` and `path(number)`, which expose table numbers and ranges.
- With no durability API (Decided, API), nothing lets a caller pass a flush barrier, which Decided, Durability requires of a caller whose writes Raft cannot reproduce (found 2026-12-05).
- The store has to refuse, with an error, a key or a value too large for the skiplist; the limit and the shape of the error are open.
  See `../decisions/2026-11-28-large-values.md`.
- The table has to detect corruption, and frame each key exactly, before it hands bytes to key decoding, because decoding panics on bytes that are no key's encoding.
  Pebble checksums every block; how this table does it is decided with the table.
- Automatic memtable flush was decided in the original repository on 2026-10-11 and never implemented: one dedicated thread publishes every table, one slot holds an immutable memtable, and a write that has to roll while the slot is occupied waits.
  Decided, Flush shares the thread; Proposed, Flush shared the one slot and the wait until they were withdrawn on 2026-12-11; the original also serialized inserts with a writer mutex and made the bound a contract that tests rely on.
  When to flush other than on a roll is still open.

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
