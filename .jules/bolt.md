
## 2024-11-06 - Hoisting combinatorial checks
**Learning:** Extracting entities for pattern matching was inside an O(N^2) condition loop, but it only depends on O(1) market data. Because the condition loop processes Cartesian products of all conditions across two markets, putting invariant parsing inside scales poorly.
**Action:** Extract entities once per market pair, allowing an early return "fast path" if no overlaps exist, and avoiding redundant O(N^2) string allocations.
