## 2024-05-18 - Combinatorial Arbitrage Bottlenecks
**Learning:** Checking for combinatorial arbitrage by computing string parsing and `HashSet` intersections *inside* a nested loop across conditions causes an $O(N \cdot M)$ performance bottleneck. Heap-allocating `Box<dyn Trait>` inside this hot loop further degrades throughput.
**Action:** Always hoist invariant logic (like extracting entities per market pair) outside of inner loops. Use stack-allocated arrays of trait references (`[&dyn Trait; N]`) inside heavily-called functions to eliminate GC/allocator overhead.
