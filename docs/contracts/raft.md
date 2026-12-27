# Raft contract

Items under "Decided" were confirmed by the owner.
What Raft owes `Storage` is in `store.md` (Durability, Raft on top).

## Decided

- Raft is implemented here, not taken from a crate; its I/O is mocked at first.
- The core does no I/O.
  The loop takes the core's output with `ready()`, persists it, calls `advance()`, then sends the messages, because Raft requires persistent state to be stable before a message that depends on it goes out.
- The core holds only the entries not yet persisted and reads the persisted log through the handle it gets at creation; the loop writes to the same store through its own handle.
  Moving to asynchronous storage means changing the core.
- The leader counts its own entries toward a majority only after `advance()`.
  No test covers this: in the test loop an entry and the commit it allows are persisted in the same `Ready`.
- The first unit covers leader election, log replication and the commit index.
  Snapshots and log truncation, membership changes, read index and leases, pre-vote, and applying to `Storage` come later.
- The output carries the commit index, not the entries to apply; those are decided with applying.
- The core does not know its group; the loop routes messages between groups.
