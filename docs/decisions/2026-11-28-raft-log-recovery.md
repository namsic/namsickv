# Raft log as the recovery source

Decided 2026-11-28 by the owner, on Claude's recommendation.
The owner's direction: take out of the engine what Raft makes unnecessary.

## Decision

- The engine has no write-ahead log; the Raft log is the recovery source.
- Raft writes its applied index as an ordinary key in the same batch as a command's effects.
- Raft truncates its log only up to an applied index that a successful flush barrier made durable.
- After a crash, the store holds exactly the batches up to some point in write order (prefix durability).

## Alternatives

- Record the applied index in a separate synced file after each flush ([Disabling Pebble's WAL](https://ahmetb.github.io/etcd-lsm/posts/04-disabling-pebbles-wal/)).
  The post claims the same-batch approach fails but gives no failing sequence.
- Map engine sequence numbers to apply indexes in the Raft engine and replay from the smallest flushed one ([TiKV RFC #94](https://github.com/tikv/rfcs/pull/94)).
  TiKV needs this because its column families flush separately; this engine has no column families.

## Evidence

- [CockroachDB #38322](https://github.com/cockroachdb/cockroach/issues/38322) relies on the same two properties: applied state in the same batch as the applied entry, and memtable contents moving to the LSM atomically.
- Its central failure, truncating the Raft log before applied state is durable, is excluded by the truncation rule.
- Unverified analysis: prefix durability holds when a batch lands in one memtable, memtables are published in write order, and publication stops at the first failure.

## Revisit when

- Column families, or flushes that publish out of order, are wanted.
- Raft needs durability progress without forcing a flush.
