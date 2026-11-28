# A sequence number per operation

Decided 2026-11-29 by the owner ("연산마다"), on Claude's recommendation.

## Decision

- Each operation in a batch gets its own `seq`, in the batch's order.

## Alternatives

- One `seq` per batch.

## Evidence

- The reasons given with the recommendation were not recorded; these were checked on 2026-12-02.
- The skiplist panics on a duplicate key (skiplist.md), so a batch that writes a key twice needs two `seq`s.
- "Within a batch, the last operation on a repeated key wins" (store.md, Carried over) then follows from key order.
- Pebble numbers every record of a batch (`~/dev/pebble/docs/rocksdb.md`, "Commit Pipeline": `Batch(SeqNum=1,Count=9)` followed by `SeqNum=10`).
