# Review management

Draft v1, prepared on 2026-12-14 at the owner's request; trimmed to draft v2 on 2026-12-18 (owner: "그렇게 줄여서 정리해").
Creating these records does not approve the workflow or any pending Storage design.
Existing instructions and approvals remain in force.

Rules already in `~/.claude/CLAUDE.md`, `~/.codex/AGENTS.md` and the project memory are not repeated here.
This directory adds only what they lack: review stages, the current question and its dependencies, and the scope of each approval.

## Start here

Read [Storage](storage.md) for the current work and [sources](sources.md) when checking a premise or approval.
Use [the template](template.md) for another unit.
[Tasks](../tasks.md) keeps separately deferred work.

## Why this structure

The existing contract documents distinguish Decided, Proposed, Carried over and Open.
They do not identify which proposal revision was approved, which later choices depend on it, or which part a challenge invalidates.
The memory index locates context but does not serve as a current work record.
Session transcripts establish what was said but make a poor task queue.
These files add that missing coordination without replacing contracts or rewriting history.

Alternatives considered: expanding every contract with workflow history would mix the promised behavior with work status; relying only on memory would leave another tool without a project entry point.
The recommendation is one review record per active unit, plus shared instructions and a source index.
The cost is keeping the unit record current when a decision or its implementation changes.
Do not duplicate whole conversations or create one file per small question.

## Review sequence

| Stage | Question and deliverable | Exit condition |
| --- | --- | --- |
| Problem and responsibility | What work is needed, what must be guaranteed, and which layer owns it? State scope, existing rules and unresolved boundaries without choosing types or names. | The responsibility and scope needed for the next choice are agreed; any uncertainty is named rather than hidden. |
| Structure | Which arrangement meets those responsibilities, and why is it preferable to the relevant alternatives? Provide a recommendation, derivation, costs and limits. | The owner approves a specific structure and scope. |
| Detailed design | How do calls, ownership, synchronization, completion and failure behavior realize that choice? Include a verification plan. | The owner approves the concrete design before changes to project code. |
| Implementation | Implement within the approved scope; identify any new material decision before applying it. | The change and relevant checks are ready for review. |
| Implementation review | Does the implementation match the approved design and contract? State remaining limits. | No required work remains for the approved scope; unresolved scope is not silently declared complete. |

These are questions to resolve, not five mandatory meetings.
A small change can cover several stages in one proposal.
Existing approvals carry forward with their actual scope.
Investigation, source checking and preparing proposals do not need repeated permission.

Executable code and passing tests are not prerequisites for problem, responsibility or structure review.
Tests cannot establish why a component should exist.
Concrete call examples may expose a contradiction, but working examples do not establish that a design is preferable.

## The decision record

Keep stage, decision status and implementation status separate.
A decision can be approved but unimplemented; code can exist while its design remains unapproved.
The fields of a record are in [the template](template.md).

Use proposal, approved, withdrawn or superseded for a decision.
Use recorded / source checked to describe historical evidence quality.
A new premise failure is recorded as a review objection and an affected dependency, not as an automatic revocation of every approval.

Technical reasoning need not be an owner quotation.
The author must derive a recommendation from the concept and contract; absence of a quotation is not evidence against a design.
Owner approval is a separate question.

## Handling a challenge

When a premise fails, list the decisions that depend on it, directly and transitively.
Suspend only work that requires the failed premise.
Keep unrelated accepted decisions available.

A decision is blocking only if its alternatives change a required behavior or a pending implementation choice.
Explain that dependency.
An unanswered question about later scope does not by itself stop current investigation or already approved work.

## Closing and carrying work forward

Update a record when the decision, its supporting evidence, scope or implementation status changes.
Routine progress messages need not become records.
Record approval against the exact reviewed text; a material revision requires review of the changed decision.

A handoff states the current review question, preserved approvals, unresolved objections, allowed next work and implementation limits.
It must not merely say "continue investigating" or "tests passed."

Keep existing contract notes, ADRs and memories in place during this trial.
After a decision is approved, reconcile the corresponding contract description when that update is authorized; retain a source link instead of a second competing contract.
A conflict is reported explicitly until reconciled.
The separate task about ADRs and commit messages remains separate.
The owner continues to manage commits, staging and jj history.
No tool automatically loads this directory; [Tasks](../tasks.md) is its project entry point.
