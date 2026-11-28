# Review sources

This is a selective evidence index for the management draft and Storage record.
It is not a complete migration of every historical decision.
Read quoted replies with the proposal or question they answered.
Assistant analysis, private reasoning and tool logs are not owner approval.

## Locations and evidence types

| Source | Use and limit |
| --- | --- |
| The Codex session in [S0](#s0), with [`~/.codex/AGENTS.md`](/home/namjae_kim_namsic_dev/.codex/AGENTS.md) supplied as its first message | Governs review before implementation, preserving approved scope and handling violations. Creating a management structure is authorized; pending Storage choices are not thereby approved. |
| [Store contract](../contracts/store.md) (Memtable contract folded into it on 2026-12-19), [Contributing](../../CONTRIBUTING.md) | Existing project notes and conventions; distinguish Decided, Proposed, Implementation and Carried over. |
| [Deferred tasks](../tasks.md) | Separate work; especially reasons in ADRs/commit messages. |
| [Claude instructions](/home/namjae_kim_namsic_dev/.claude/CLAUDE.md) | Checked for responsibility, evidence, limited edits and user-owned commits. |
| [Project memory index](/home/namjae_kim_namsic_dev/.claude/projects/-home-namjae-kim-namsic-dev-dev-tmp-namsickv/memory/MEMORY.md) | Locates context; it is not an approval log. |
| Project memory: contract-first, role-boundary, no-derivable-open, independent-rewrite, jj-workflow, session-2026-12-04-problems, session-2026-12-09-problems | Checked for prior failures and working rules. A historical session-specific instruction is not silently generalized. |
| [Original automatic flush record](/home/namjae_kim_namsic_dev/dev/namsickv/main/docs/decisions/2026-10-11-automatic-memtable-flush.md) | Reference only. Its one-slot limit and serialized writer do not become rebuild contracts. |
| Current source files | Evidence of implementation, not evidence of design approval. |

Local memory and transcript links require this environment.
For portability, transcript entries below include session ID, message UUID, UTC time and a short quote.
Line numbers are navigation aids, not stable identities.
If the files are unavailable, retain that limitation instead of claiming independent verification.

## S0

Codex session [rollout-2026-12-09T14-02-53-01a25b1d-40c6-7ae0-a45e-6ec1d8ce98eb](/home/namjae_kim_namsic_dev/.codex/sessions/2026/12/09/rollout-2026-12-09T14-02-53-01a25b1d-40c6-7ae0-a45e-6ec1d8ce98eb.jsonl), started 2026-12-09 14:02 and continued on 2026-12-10 and 2026-12-14; this draft was written in it at 2026-12-14 07:37-07:42.
The owner distinguishes requirement agreement from design approval and asks for a management structure grounded in documents, memory and sessions.

Relevant corrections:

- "주요 테스트 통과했다고 올리는게 오히려 문제인 것 같은데. 일단 실행되는 코드를 만드려고 한 적도 없고."
- "이미 있는 지침을 잘 지키는 건 개선 방안이 아닌데."
- Current task: "원래 문서/메모리/세션 기록 참조해서, 새 관리 구조 만들어 봐"

Use: design review must address necessity and responsibility before working code; the requested output is an actual management structure.
Limit: these statements do not approve a new Storage implementation or this draft's exact workflow.

## S1

Session [c25642d4-3109-44ed-9460-222c033f58a7](/home/namjae_kim_namsic_dev/.claude/projects/-home-namjae-kim-namsic-dev-dev-tmp-namsickv/c25642d4-3109-44ed-9460-222c033f58a7.jsonl).

- Line 92, 2026-12-05T14:48:12.506Z, UUID `71cebc71-8a85-4137-9872-a726db1f9199`: "flush까지 넣어".
- Line 136, 2026-12-05T14:50:42.607Z, UUID `a1d338da-26ca-4286-ad1e-5c23975f5769`: "실제 디스크 쓰고 읽는 구현 안 할거고, 네가 디스크랑 상관 없는 memtable이랑 storage 구현을 완결 못 짓는다고 하니까 IO 빼고 구현 완결시킬거야".

Context: Claude had asked whether to build tables and who calls flush.
Use: current scope includes flush with actual I/O omitted.
Limit: no callback, thread or completion-list design follows solely from this scope statement.

## S2

Session [d33c302a-2639-4ea5-9609-55504a7276a5](/home/namjae_kim_namsic_dev/.claude/projects/-home-namjae-kim-namsic-dev-dev-tmp-namsickv/d33c302a-2639-4ea5-9609-55504a7276a5.jsonl).

Line 666, 2026-12-11T12:00:42.644Z, UUID `a5da6595-c54d-4940-9b96-10d8ef9cb439`: "스레드로 해".
Context: line 663 recommended a dedicated thread after comparing it with runtime-based execution.
Use: dedicated thread choice is approved.
Limit: the reply is not blanket approval of every supporting argument, panic policy or queue bound.

## S3

Same session as S2.

Line 1695, 2026-12-12T05:44:19.577Z, UUID `f88ac930-43d5-4e88-8286-251fc2b29dd5`: "seq랑 참조 한 번에 처리하는건 store 책임인데, Writer는 memtable이 따로 빼준다고? 판정 똑바로 하는것 맞아?"
Line 1733, 2026-12-12T06:02:13.683Z, UUID `ed172cc6-80dd-4d8f-9b05-d70b965c0b66`: "옮기고, 그러면 memtable이 하는 일이 뭔데?"
Context: Claude proposed moving counting and references into Store.
Use: approval of responsibility placement.
Limit: the question alone is not an approval, and the move does not select every later data structure.

## S4

Same session as S2.

Line 1898, 2026-12-12T06:34:28.714Z, UUID `67cdc5ce-dd1d-4dc8-b16b-fbf5f59a99ca`: "넣어".
Context: line 1887 proposed restoring get and ordered publication, with API shape provisional.
Use: include get and ordered publication.
Limit: this does not settle return-time visibility or permanently fix filtering inside Memtable; see S5.

## S5

Same session as S2.

Line 2209, 2026-12-12T07:03:48.038Z, UUID `bbfd53c3-b3a9-4b5e-a27d-07a8b34faae1`: "옮겨".
Context: line 2206 showed caller code before and after moving visibility filtering from Memtable::get into Storage::get, with Memtable forwarding seek.
Use: concrete approval of that responsibility move.
Limit: no general permission to redesign adjacent modules.

## S6

Same session as S2.

Line 181, 2026-12-11T11:32:42.484Z, UUID `7ae7dfea-ea4d-47b6-a1e3-f5e918d79cee`: "쓰기 경로가 바뀌지 않는게 왜 개수 제한의 이유지?"
Context: the proposed one-slot bound was justified by avoiding a later write-path change.
Claude withdrew that justification and recommended removing the bound from Proposed.
Line 234, 2026-12-11T11:33:58.785Z, UUID `61369da0-36f0-4867-bbf1-c17a1478d5dc`: "기록 업데이트해".
Use: preserve the challenge and withdrawal.
Limit: this does not prove that all possible bounds are wrong, or approve a replacement memory policy.

## S7

[Concurrent writes](../decisions/2026-11-28-concurrent-writes.md) and [Store / Concurrent writes](../contracts/store.md#concurrent-writes) record concurrent insertion and visibility only after preceding batches complete.
These are existing Decided records.
Their original 2026-11-28 approval exchange was not independently re-audited in this management pass.
Keep that evidence qualification rather than inventing a source-checked approval.

## Coverage and verification

Direct transcript checks covered S1-S6 and their surrounding public exchanges.
Memory supplied historical problem patterns; selected original-repository records supplied reference context.
This is not a claim that every session, legacy rule or contract was reviewed.
No old performance result or scratch-test report was rerun.
The management draft changes neither historical approvals nor the runtime behavior of Storage.
