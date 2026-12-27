# When a point lookup stops searching tables

Decided 2026-11-28 by the owner, on Claude's recommendation.

## Decision

- Each table records the highest `seq` it holds.
- How `get` decides to stop searching tables is deferred to the compaction design in M2.

## Alternatives

- Stop in table-number order: breaks once compaction writes old versions into a newer table.
- Stop when the found version's `seq` exceeds the highest `seq` of every remaining table: always correct, but stops early only while tables hold disjoint `seq` ranges.
- A leveled LSM's level invariant: depends on the compaction design.

Until compaction exists, the first two behave the same.

## Evidence

- Unverified analysis; nothing was run.

## Revisit when

- Compaction is designed (M2).
