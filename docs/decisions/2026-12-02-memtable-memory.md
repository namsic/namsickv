# Memtable memory

Decided 2026-12-02 by the owner.
Two judges (Codex, Claude) chose option B and asked whether one memtable's memory must never exceed a fixed cap; the owner answered that exceeding is fine.
Supersedes 2026-11-28-fixed-size-arena.md.
Agrees with the original's decision 2026-10-11: "It is a trigger, not a memory limit".

## Decision

- The skiplist's memory grows by blocks; an add never fails for lack of room.
- The skiplist reports how many bytes it holds.
- A memtable is rolled once those bytes pass a threshold.
  Nothing is reserved before a batch goes in, and a batch larger than the threshold goes in whole.

## Alternatives

- A. A fixed arena per memtable with a reservation per batch (Pebble).
  It gives an exact cap, which no requirement asks for.
  It needs the node size outside the skiplist (`~/dev/pebble/mem_table.go:24-25`), a reservation (`prepare` 199, `availBytes` 307), and a separate path for a batch larger than a memtable (`open.go:160`, `largeBatchThreshold`).
  With nodes sized to their height, the reservation has to assume the tallest node.
- C. One allocation per node.
  Measured on 2026-12-02 (1M entries, glibc, 2 vCPUs, two runs each; the benchmark code was in a scratchpad and was not kept, so these numbers cannot be reproduced from the repository): freeing took 342-506 ms against under 1 ms for an arena, a scan was 1.2-1.8 times slower, and memory held per byte requested was 1.09-1.22 against 1.01-1.04.

## Evidence

- Pointer links (2026-11-28-pointer-links.md) do not depend on one buffer, so blocks need no change to links, search or iteration.
- Measured on glibc 2.36: an untouched tail of a buffer is not counted in RSS, so a fixed arena does not hold more physical memory than blocks.

## Settled the same day

- The threshold is 4 MiB (owner).
  It is Pebble's default `MemTableSize` (`~/dev/pebble/options.go:1767-1768`) and LevelDB's default write buffer, and the original's trigger; none of them was measured here.
- A block is 512 KiB, an eighth of the threshold, as RocksDB sizes its arena blocks against its write buffer ([advanced_options.h](https://raw.githubusercontent.com/facebook/rocksdb/main/include/rocksdb/advanced_options.h), lines 489-492; owner, by choosing the threshold).
  The size trades how finely the bytes held track the threshold against how many blocks are allocated and how small a node gets a block of its own.
- A node larger than a quarter of a block gets a block of its own, and the current block stays (owner).
  This keeps the space left unused at the end of a block under a quarter block; LevelDB ([arena.cc](https://raw.githubusercontent.com/google/leveldb/main/util/arena.cc), line 21) and RocksDB (`memory/arena.cc:63-69`) do the same.
  Giving every node that does not fit a new block of its own size, with no quarter rule, would waste up to about half of each block when nodes are just over half a block.
- The allocation unit is called a block (owner); the original called it a slab without a recorded reason.
- The bytes held are the sum of the blocks' sizes, provisionally (owner, 2026-12-04).
  What to count depends on what the threshold is for and on the flush policy, and neither is decided; the count is to be decided again with them.
  A comparison of the block sum, the bytes handed to nodes, the block sum minus the current block's unused tail, and the entries' key and value sizes showed that each wins on a different property and none settles the choice without that purpose.

## Changed since

- 2026-12-05: the roll and its threshold are the store's, which rolls; the memtable reports the bytes held (owner, "옮겨").
  The memtable had compared them itself, on the reason that this decision sits in memtable.md, which says nothing about the roles.

## Revisit when

- A measurement shows the block growth path limits throughput.
- An exact memory cap becomes a requirement.
- The threshold's purpose or the flush policy is decided: decide what the bytes held count.
