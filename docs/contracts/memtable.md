# Memtable contract

This is a working draft.
Items under "Decided" were confirmed by the owner.
Items under "Proposed" are Claude's design judgments that the owner has not confirmed; they are not decisions.

## Decided

### Memory

- The skiplist's memory grows as entries are added, and an add never fails for lack of room.
- A memtable is rolled once the bytes its skiplist holds pass a threshold.
  It may go past the threshold: nothing is reserved before a batch goes in, and a batch larger than the threshold goes in whole.
- One memtable's memory needs no exact cap.
- The threshold is 4 MiB.

See `../decisions/2026-12-02-memtable-memory.md`.

## Proposed

- A batch is defined by the store's write API: its operations become visible together and survive a crash all or none.
- The memtable takes the batches the store hands it, counts the adds under way, and goes from writable to rolled.
- In the same serialized step that gives a batch its `seq`s, the batch is given to the writable memtable; a memtable past its threshold is rolled there first.
  The entries are added to the skiplist afterwards, concurrently with other batches, and each add allocates, fills and links its node.

## References

- `~/dev/pebble/mem_table.go`, `db.go` (`makeRoomForWrite`, `rotateMemtable`)
- [LevelDB arena.cc](https://raw.githubusercontent.com/google/leveldb/main/util/arena.cc)
