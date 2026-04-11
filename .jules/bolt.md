## 2024-04-11 - Hoisting expensive combinatorial logic
**Learning:** Found an O(N*M) performance bottleneck in `check_combinatorial_pair`. Operations like `extract_entities` and `HashSet::intersection` were being repeatedly executed inside nested condition loops.
**Action:** Hoisted the expensive entity extraction, set intersection operations, and pattern trait object allocations out of the nested `O(N*M)` loops into a single `O(1)` setup execution before the inner loop, reducing combinatorial execution time significantly. Added an early exit fast path.
