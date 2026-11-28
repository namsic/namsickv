# Raft contract

This is a working draft.
Items under "Decided" were confirmed by the owner.

What Raft owes `Storage` is in `store.md` (Durability, Raft on top).

## Decided

- Raft is not built now; it is added later (owner, 2026-12-19: "raft 빼자. 나중에 넣자.").
  A single-node Raft shell, with a user API on it, was built and taken out the same day, the user API with it (owner: "되돌리자").
  That user API was also named `Kv`; it is not the `kv` layer in `kv.md`, which sits below Raft's place.
- Raft is implemented here, not taken from a crate (owner, 2026-12-19: "raft는 직접 구현으로").
- Raft's I/O is mocked at first (owner, 2026-12-19: "raft도 I/O는 일단 모킹해두면 어떨까 싶은데", then "해보자").
