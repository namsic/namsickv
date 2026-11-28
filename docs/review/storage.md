# Storage review

Draft v1, prepared on 2026-12-14; revised to draft v2 on 2026-12-18.
This is a current-work map, not a new Storage specification or implementation approval.

## Baseline

Read-only inspection found jj working change `npzzkryr`, recorded commit `00e10d54`, with parents `21c008d6` (memtable) and `9680abb8` (notes).
The worktree already contains changes to `src/storage.rs`, `src/storage/memtable.rs` and `src/storage/batch.rs`.
Those changes predate this management record and are not modified or audited for wholesale reversal here.

[Storage code](../../src/storage.rs) now has `write` over one skiplist, with publishing in order and the wait in `write` built as a chain of channels (2026-12-19; store.md, Order and Implementation).
It also has reads over a snapshot: `snapshot`, and `get`, `iter` and `seek` on it (2026-12-19; store.md, Reads).
Its flush thread, the list retaining flushed memtables and rolling were removed on 2026-12-19; when rolling is built is not decided (store.md, Proposed, Order).
The memtable layer was removed on 2026-12-19 (owner, "memtable 층 빼"): Storage holds skiplists and adds a batch's operations itself; see [store.md, Memtable](../contracts/store.md#memtable).
The next task Codex named on 2026-12-10 14:58 ([S0](sources.md#s0)), a flush design starting from a dedicated thread, memtable `holds` and one immutable memtable, is obsolete.

Scope: complete memtable and Storage with flush, leaving actual disk I/O for later; get and ordered visibility are included ([S1](sources.md#s1), [S4](sources.md#s4)).
On 2026-12-19 rolling was taken out, and `get` was taken out (owner, "get 빼"); the unit is `write` over one skiplist ([store.md, Order](../contracts/store.md#order)).
Later that day reads over a snapshot were added to it (owner, "scan 넣어"), and `get` on a snapshot (owner, "get 까지 넣자"; [store.md, Reads](../contracts/store.md#reads)).
On 2026-12-19 the flush, its thread included, moved to table writing ([store.md, Order](../contracts/store.md#order)).
This does not authorize introducing every feature from the original repository.
The contract remains in [store.md](../contracts/store.md); memtable.md was folded into it on 2026-12-19.

## Preserved decisions

Each decision is stated in store.md, Decided; this table adds only what store.md does not record.

| ID | Decided in store.md | Source | What the approval does not cover | Current implementation |
| --- | --- | --- | --- | --- |
| D1 | [Order](../contracts/store.md#order), first item | [S1](sources.md#s1) | No callback, thread or completion-list design follows from this scope alone. | In-memory code exists; I/O is absent. This alone does not establish completeness. |
| D2 | [Flush](../contracts/store.md#flush) | [S2](sources.md#s2) | Shutdown and failure details, panic policy, a queue bound. | Not built; added back with table writing (2026-12-19). |
| D3 | [Memtable](../contracts/store.md#memtable), seq and reference item | [S3](sources.md#s3) | The data structure used to track adds. | Tracking is in Storage as a `BTreeSet` of first `seq`s. |
| D4 | [Order](../contracts/store.md#order), `get` item | [S4](sources.md#s4) | When `write` returns relative to visibility. | Both exist. |
| D5 | [Memtable](../contracts/store.md#memtable), lookup item | [S5](sources.md#s5) | Redesign of adjacent modules. | Matches that placement. |
| D6 | [Concurrent writes](../contracts/store.md#concurrent-writes) | [S7](sources.md#s7), recorded only | Not re-audited against the 2026-11-28 transcript. | Each batch waits for the one before it and then raises the visible bound. Full correctness is not established by this record. |

Do not reopen D2 because older notes call the thread a proposal.
Do not restore memtable holds or Writer merely because old comparisons preferred them.
D3 supersedes that responsibility placement; it does not claim that every earlier counting argument was disproved.
[S6](sources.md#s6) records withdrawal of the one-immutable-memtable limit; it is not an approved limit or a permanent prohibition on proposing one with a new reason.

## Current review question: R1

Stage: problem and responsibility review.
Status: proposal revision 1, by Claude on 2026-12-18; approved by the owner on 2026-12-18 ("승인으로", said while this revision was being recorded after "기록 업데이트해").
Implemented on 2026-12-18 by R2; since 2026-12-19 by a chain of channels (R2).

**What does successful return from write promise to a subsequent read?**

Existing rules checked: D4 requires get/publication; D6 orders visibility; D3 assigns publication tracking to Storage.
They establish the visibility order but do not explicitly say whether write must wait for that order before returning.
The [Open section](../contracts/store.md#open) already records this distinction.

Observed from current code: write removes its own pending sequence and returns without waiting for an earlier batch.
Thus its local completion and the visible prefix can differ.
The older scratch experiment is reported in store.md; it was not rerun when creating this record.

Further rules checked: Decided, API gives `write` no return value and the store no durability API; Decided, Point lookups promises only the newest visible version, which returning early does not break as written.
The 2026-11-28 record of "pebble 방식" (`../decisions/2026-11-28-concurrent-writes.md`) says nothing about when `write` returns.
The Claude and Codex transcripts hold no owner word on it (searched 2026-12-18).
The two alternatives differ only when batches are written concurrently: a single thread writing in turn has no add under way when its `write` returns.

**Recommendation: `write` returns only once its batch, and every batch committed before it, is visible to reads.**

Derivation (Claude's):

1. A read is the caller's only way to observe a write: `write` returns nothing and there is no durability API.
2. If returning does not promise visibility, no caller can tell when its write takes effect, so the return promises nothing.
3. Knowing when a batch becomes visible is the store's (Decided, Memtable: which memtables a read sees is the store's).
   Leaving it to the caller would need an API to wait for visibility, which no contract item asks for, or callers serializing their own writes, which empties the concurrent-writes decision for any caller that reads what it wrote.

| | A: return once this batch is linked (current code) | B: return once it is visible (recommended) |
| --- | --- | --- |
| `get` after concurrent writes | may return the older version | returns the new version |
| What returning promises | nothing | this batch and every earlier one are visible |
| Cost | none | waits for earlier batches to finish linking, in memory |
| What a caller additionally needs | a way to wait for visibility, not in the contract | nothing |

Pebble also waits for publication even without a WAL sync (`~/dev/pebble/commit.go:436-438`, `487-495`); reference only, not part of the derivation.

Failure boundary: if an earlier batch's add stops at a panic, under A later writes return but are never visible (run on a scratch copy, 2026-12-12); under B later writes do not return (inferred from the code, not run).
Either way the store can no longer be written; that case is R4's, and R1 is not decided by it (owner, 2026-12-09: "panic 났을 때는 대체 왜 따지고 있는지").

If approved: store.md Open's item on when `write` returns moves to Decided, a concurrent `write` waits for earlier batches, and R2 follows.
Revisit if the contract needs an API that reports visibility separately, or a performance requirement makes the wait a problem.

No condition variable, field, wrapper type or test is selected here; that is R2.
Codex recommended waiting for visibility on 2026-12-14 07:16 and called that recommendation premature at 07:31 ([S0](sources.md#s0)); this proposal does not rest on it.

## R2: how `write` waits

Stage: structure and detailed design, in one proposal.
Status: proposal revision 1, by Claude on 2026-12-18; approved by the owner on 2026-12-18 ("R2 승인으로. 상식적이지는 않네"); implemented the same day.

- `Shared` gains one condition variable on the state lock (`visible_advanced`, name provisional).
- After adding its batch, a write drops its record; if the record was the smallest, the visible bound rose, so it wakes every waiting write.
  It then waits until the bound reaches `first_seq + batch.len()`.
- Rejected: waking each batch on its own (Pebble, `~/dev/pebble/commit.go:487-526`), which needs a waker per write and an ordered map duplicating the order `adds_under_way` already holds.
  Revisit if a measurement shows that waking every waiter limits throughput.
- `flush_wanted` was not shared: with `notify_one`, a wakeup could reach a waiter of the other condition and be lost; sharing would need `notify_all` on both.
- `Drop` needs no change: `write` borrows `&self`, so no write waits while `Storage` drops.
- Assumes `write` stays synchronous; revisit if the store's API becomes async.
  TiKV calls its engine synchronously from apply threads (`components/raftstore/src/store/fsm/apply.rs:602`, `components/engine_traits/src/write_batch.rs:80`) and bridges async callers by channels and callbacks (`src/server/raftkv/mod.rs:598-636`); checked 2026-12-18 in `~/dev/jam2in/tikv` at `0d08f98`; reference only.
- Verified: repository tests, fmt and clippy pass; a scratch copy with a delayed first add showed the wait (store.md Implementation, Not tested).
- On 2026-12-19 `Shared` and `flush_wanted` went with the flush thread; `Storage` held the state lock and `visible_advanced` itself.
- Replaced on 2026-12-19 (owner, "채널 구조로 바꿔"): each write takes, with its `seq`s, the receiving end the batch before it left and leaves its own; after its add it waits for that signal, raises the visible bound to the end of its batch and signals the next.
  It waits for and wakes one batch each, with no set of adds under way and no condition variable (store.md Implementation).
  The rejection above was wrong: the "waker per write" it counted as a cost is this channel, and the cost was never measured; Pebble gives each batch its own `commit sync.WaitGroup` (`~/dev/pebble/batch.go:408`, `commit.go:493`, `:518`).

## Dependencies and other unfinished work

| Item | Depends on | Why it matters / next action |
| --- | --- | --- |
| R1: write return meaning | D4, D6; not new I/O code | Approved 2026-12-18 (revision 1); store.md Decided, Concurrent writes. Built by R2; checked by the owner in `kkqlnpwo` on 2026-12-19. |
| R2: write completion mechanism | R1 and D3 | Approved 2026-12-18 (revision 1: one condition variable, every waiter woken); replaced on 2026-12-19 by a chain of channels (owner, "채널 구조로 바꿔"). Scratch run of the chain: a write behind a delayed one returned when it finished. The chain in `kkqlnpwo` checked by the owner on 2026-12-19. |
| R3: flush lifecycle with I/O omitted | D1, D2, D3, D4 | Closed 2026-12-19: with I/O omitted a flush has nothing to do, so the flush and its thread were removed and are built with table writing (store.md, Order). Selection, ownership until completion, read availability and the table boundary are designed then, under L1. |
| R4: failure and shutdown behavior | Selected R2/R3 behavior plus existing failure rules | Panic part closed 2026-12-19: a panic aborts the process (owner, "panic 나면 abort로 해"; store.md, Decided, Panics). Shutdown has nothing to cover until the flush thread is built with table writing (Claude's reading, not confirmed). |
| R5: verification of the selected contracts | R1-R4 as applicable | Closed 2026-12-19 (owner, "진행해", on Claude's proposal): the single-thread case is covered by the repository tests; concurrent writes, the prefix and the wait in `write` have no repository test, since through the API a test fails on wrong code only in some orders, and their evidence is the code and the scratch run (store.md Implementation). |
| L1: table I/O, recovery and durability API | Deferred scope under D1 | Preserve known contract requirements; do not implement now or make table code a prerequisite for R1-R3. |
| Storage unit | Done | `write` and reads over a snapshot (`get`, `iter`, `seek`), over one skiplist, committed as `kkqlnpwo` "Add batch writes and snapshot reads"; checked by the owner on 2026-12-19 ("커밋에 넣은건 확인했어"). |
| L2: reasons in ADRs / commit messages | Separate task | Remains in [Tasks](../tasks.md); does not block Storage design. |

R3 investigation can proceed while R1 is being reviewed.
R4 is not a demand to reopen every hypothetical failure.
If an existing rule already answers it, apply that rule and state the derivation.
Do not assume there is a dependency between R1 and flush execution merely because both use the visible bound today.

## Review findings carried forward

| Finding | Evidence | Disposition and affected work |
| --- | --- | --- |
| A one-slot bound was justified by avoiding a later rewrite, before establishing why the bound was needed. | S6 and contract-first memory. | Recommendation withdrawn; do not inherit it in R3. |
| Naming Writer preceded agreement about ownership of sequence/ref assignment and tracking. The naming review followed the owner's "구조 그대로 가고, 이름만 다시 검토해" (2026-12-11 12:29), while memtable.md listed counting in the memtable as unconfirmed Implementation; the responsibility was not raised until the owner's question of 2026-12-12 05:44. | S3 and the 2026-12-11/12 session. | D3 fixes responsibility placement; names must follow the chosen Store design. The stages do not yet say what the author does when told to move to a later stage while an earlier one is unreviewed. |
| Test-only callback was used as a public flush extension point. | store.md Implementation and 2026-12-09 problem memory. | Callback is absent now; do not restore it solely to observe tests. |
| Source wording mixed questions, inferred requirements and owner approval. | 2026-12-09 problem memory; S3-S6 provide contextual examples. | Preserve the evidence/derivation/approval distinction for each new decision. |
| Codex proposed retained completion storage and panic recovery on 2026-12-09 14:11 before deriving their need. | S0. | Codex withdrew them on 2026-12-10 14:57. The retained list was added by Claude on 2026-12-12 06:53 while building `get`; no owner approval of it was found. Removed on 2026-12-19 (owner, "flushed 빼"). |
| Asked how to settle R3, Claude defended the retained list as standing in for tables, a reason made up afterwards: with table writing a flushed memtable is dropped once its table is registered, and no such list exists. | 2026-12-19 session; `~/dev/pebble/compaction.go:1851-1853`. | Before deriving a design from rules, check that the code it starts from has a reason to exist. |
| Removing the flush thread, Claude also unwrapped `Arc<Shared>` and replaced `VecDeque` without saying so; told it had changed the structure, it reverted both without giving the reason, which left parts shaped for the thread beside its removal. | 2026-12-19 session. | When removing something, apply one criterion to everything that existed only for it, and propose those changes with that reason before making them. The owner then had both removed. |
| Asked what was next, Claude said R1-R3 were done from "approved, implemented" in this record; the wait had not been checked since the 2026-12-19 changes. The owner: "왜 끝을 네가 판단하냐?", then "내가 다 확인한 것만 끝". | 2026-12-19 session. | Only what the owner checked in full is done; report approval, implementation and verification separately. |
| Drafting the unit's commit message, Claude named it from its own notes and jargon without searching: "store", which the owner ruled out on 2026-12-05; "Add storage", though `storage/` modules came in earlier commits; "point lookups", Claude's term. It also described later units in commit bodies, took the scan as the next unit, and then proposed putting the scan into the current unit. | 2026-12-19 session. | Search the transcripts and the code before naming; a commit describes its own unit only; go one unit at a time, and leave what comes next to the owner. |
| Reviewing `writable`/`rolled`, Claude invented `current`/`older` and ruled out "immutable" without checking the usual LSM terms; Pebble uses mutable and immutable memtables while counting adds under way. | 2026-12-19 session; `~/dev/pebble/db.go:399`, `flushable.go:21`, `mem_table.go:80-84`. | Check the field's usual terms in reference implementations before proposing a name. |
| Claude split the store into a write unit and a read unit by "a part goes with what observes it", which left the write unit nearly empty and then had Claude offer moving rolling to reads. The owner: "왜 그냥 raft도 한 번에 넣지. raft 아니면 storage 쓰는 곳도 없는데". | 2026-12-19 session. | A unit is a concept whose contract is tested at its own API; check a criterion for where it stops before proposing a split by it. |
| Rebuilding `get`, Claude brought back its own unconfirmed `adds_under_way` without saying so. Asked again, it offered a wake-all condition variable as "simpler" by line count, and a map of parked threads; the chain of channels came only after "그게 복잡한거잖아". On 2026-12-18 it had argued the cost of chaining against the owner's "자기 앞에 있는지만 확인하면 되는데" and rejected Pebble's per-batch signal. | 2026-12-18 and 2026-12-19 sessions; `~/dev/pebble/batch.go:408`. | Build candidates from the requirement, not from code already there, and check the reference implementation's mechanism before rejecting it; line count is not simplicity. |
| Proposing to rebuild the unit, Claude folded in its own "no scan, `get` over the skiplist" against the owner's "get을 scan 위에", and recorded the owner's "어디 마음대로 해 봐" as approval of it. After "get 빼", Claude again asked whether to drop the chain and the visible bound because nothing reads them, the criterion it had withdrawn; the owner: "지랄하네". | 2026-12-19 session. | Do not put a change to an owner decision inside a larger proposal, and record a permission to try as that, not as approval; a withdrawn criterion stays withdrawn. |
| Asked "Iter 재수출 안 해도 된다고?", Claude answered four times whether anything outside the skiplist names the type: no caller does, the original had it, no contract item needs the name, it depends on snapshot scan. `iter` and `seek` are public and return `Iter`, so the type was already exposed; dropping the re-export only made it unnameable. The re-export had been dropped at 11:40 that day, with the memtable layer, to silence an unused-import warning while 33 other dead-code warnings stayed. Claude saw it only after the owner's "외부로 노출하는 구현인데" and restored `pub use map::{Iter, SkipList};`. | 2026-12-19 session; `src/storage/skiplist/map.rs:60`, `:66`. | Judge what a unit exposes by what its public signatures hand out, not by whether callers write a name; a warning is no reason to remove code. When the owner repeats a question, check whether the answer is in the wrong frame before giving another reason in the same one. |
| Building the scan, Claude chose its shape without the proposal it had promised at 13:59, dropped the snapshot it had drawn at 13:11 and made `end` required, without saying so. Asked, it gave a different kind of reason for each shape: later I/O, no requirement, the original, the caller, Pebble. It then asked whether reads must survive I/O, which the owner had answered on 12-09 and 12-19; the owner: "그걸 질문이라고 하냐?". | 2026-12-19 session. | Give the promised proposal before building; judge every shape by the same criterion, the contract with the owner's rule that what is built now survives I/O. |
| Proposing `start` required and `end` optional, Claude reasoned from which bound the byte order can express; the owner: "구현 제약을 인터페이스에 그대로 반영하겠다는거네". | 2026-12-19 session. | Shape an interface by what the caller expresses, not by what the representation allows. |
| `Batch` sat in a private module and was not re-exported, so no code outside `storage` could call `write`; tests inside `storage` hid it. Found when the owner asked which iterators `storage` exposes. | 2026-12-19 session; `src/storage.rs:9`. | Exported (owner, "batch 내보내"). Check what a public signature takes, as well as what it hands out. |
| Asked whether the commit body should hold contract items, Claude had sorted sentences by words such as "lock" and "arena", not by whether they state a decided design: it called the skiplist's arena sentence an implementation detail though it states decided memory behaviour, and dropped concurrent adds, a Decided item, while keeping `seq`, which callers never see. The owner: "내가 본문에 계약 적자고 했었나?", then "arena 문장이 구현 세부야? 지금 본문은 구현 세부가 아니고?". It also wrapped lines mid-sentence, unlike the earlier commits. | 2026-12-19 session. | Measure a commit body by one stated criterion, and follow the earlier commits' form: one sentence per line. |
| Adding `get`, Claude put it on `Storage`, citing a Carried over item and where `get` had been before. | 2026-12-19 session. | The owner asked "snapshot get이 아닌 이유는?"; it moved to `Snapshot` by Decided, Reads. A Carried over item and earlier placement are not reasons. |
| Proposing R5, Claude excluded a test of many writes from many threads because whether it catches a bug depends on the order, then proposed one (threads write distinct keys, join, a snapshot sees every batch) as "always passing whatever the order". Correct code always passing is not wrong code always failing: overwriting the bound without the chain fails only when the earlier batch finishes last, and dropping the wait passes. The owner: "정상 코드가 아니면 실행 순서와 관계없이 항상 실패해?" | 2026-12-19 session. | Judge a proposed test by whether wrong code always fails, and apply an exclusion criterion to every candidate. |
| Claude recorded the owner's "I/O 할때 스레드 만들고 roll하고 테이블 정하고 한다고. 그때 다 필요하니까." (13:32), which restated Claude's own 13:31 claim, as an owner decision that rolling is built with the flush thread and tables, and later cited it as the owner's. The owner: "내가 했다고?" | 2026-12-19 sessions. | Moved to store.md, Proposed, Order. Before recording an owner decision, check whether the words restate Claude's preceding claim. |
| Asked what was left in storage, Claude listed R4 and the Open item on refusing writes after a panic, copied from this record without checking them against the owner's "예외는 panic" (2026-11-28) and "panic 났을 때는 대체 왜 따지고 있는지" (2026-12-09). The owner: "panic 이후 이야기는 왜 계속 하는거야?", then "panic 나면 abort로 해". | 2026-12-19 session. | A panic aborts (store.md, Decided, Panics). Check a recorded open item against the owner's rules before listing it as remaining work. |

## Implementation and verification snapshot

Storage holds one skiplist and never frees it: there is no roll and no flush.

Storage has eight repository tests, reading through a snapshot (store.md Implementation); none covers versions spread over several sources, which do not exist yet.
The wait in `write` was checked only on a scratch copy, while `get` existed; R5 left it, with concurrent writes and the prefix, without a repository test (store.md Implementation).
Earlier notes report separate concurrency experiments; those reports do not mean that this pass ran them or that all contracts have permanent tests.
No build or test was run to construct this review map.
Existing code is not a prototype that the owner must accept or clean up to finish this review.

## Handoff

Preserve D1-D5 with their checked scope and D6 with its recorded evidence qualification.
R1 was approved on 2026-12-18; R2 was approved the same day and replaced by a chain of channels on 2026-12-19; R3 was closed on 2026-12-19 by moving the flush to table writing; R4's panic part was closed the same day by aborting on a panic, and R5 by recording the evidence for what has no repository test.
Only what the owner has checked in full is done (owner, 2026-12-19): the Storage unit in `kkqlnpwo`, with R1 and R2 as built there, was checked on 2026-12-19; R4 and R5 were closed by the owner's word on Claude's proposals and are not checked in full.
Do not add a queue bound, add a failure state, or reopen D2 as a consequence of this record.
Review existing implementation against a selected design before planning any cleanup; preserve unrelated work.
The next owner review should receive a concrete recommendation, not this open-item list as a questionnaire.
