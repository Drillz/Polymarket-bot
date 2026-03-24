
## 2024-03-22 - [Allocation Overhead in Hot Loops]
**Learning:** In `src/arbitrage_engine.rs`, a seemingly small optimization—replacing a heap-allocated `Vec<Box<dyn DependencyPattern>>` with a stack-allocated array of references `[&dyn DependencyPattern; 5]`—yielded a massive performance boost when inside the O(N*M) condition loop. In Rust, frequent heap allocations inside hot combinatorial loops quickly become the primary bottleneck.
**Action:** When optimizing tight inner loops in Rust, proactively hunt for heap allocations (`Vec`, `Box`, `String`, etc.) and replace them with stack allocations (arrays, slices, references) wherever possible.
