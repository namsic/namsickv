# Key contract

Items under "Contract" and "Decided" were confirmed by the owner.
Items under "Proposed" are Claude's and not confirmed.
Items under "Open" are not settled.

## Contract

What a caller of `src/storage/key.rs` relies on.

1. A key holds a user key, which may be empty, a `seq` from 0 to `2^56 - 1`, and a kind, `Put` or `Delete`, and gives each of them back as given.
2. Keys order by user key first, byte by byte with a prefix first, then by `seq`, larger first.
3. A key turns into bytes, and those bytes decode back to the same key.
4. A stored key can be compared with a user key, so a reader can seek to the first version of a user key.
   Versions newer than a reader's snapshot are skipped above the skiplist.
5. `decode` takes exactly one key's encoding.
   It panics on bytes that are too short or carry an unknown kind, and decodes any other bytes as whatever key they encode; no test feeds it such bytes.
   Decision: `../decisions/2026-11-28-decode-panic.md`.

## Decided

- In memory a key is a view of a user key slice and a trailer, not encoded bytes; bytes are produced only when a key is written to disk and parsed only when it is read back.
  See `../decisions/2026-11-28-key-shape.md`.
- There is no owned key type until an operation in the store contract needs one.
- Function names and signatures are provisional until the skiplist, the memtable and the table are written.
- The trailer layout, the order by trailer, the on-disk encoding and the kind numbers follow Pebble and are not part of the contract; no test pins them.
  See `../decisions/2026-11-28-key-order-and-encoding.md`.

## Proposed

- Other modules do not interpret a key's encoded bytes.
- The encoding promises no compatibility across versions, although tables store it as is.

## Open

- What `new` does with a `seq` past `2^56 - 1`; it panics now, untested.
- The table documentation has to scope any statement about integer byte order so that it does not cover the bytes inside a user key.
