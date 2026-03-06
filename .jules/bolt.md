## 2024-03-06 - Hot Loop Combinatorial Checks Optimization

**Learning:** `extract_entities` logic and `entities.intersection()` operations inside nested loops O(N*M) cause severe combinatorial explosion and overhead in `check_combinatorial_pair`. Even unrelated pairs perform slow without an explicit early exit.
**Action:** Always hoist entity extraction out of nested condition loops. Apply an early exit (e.g. no shared entities and no substring overlap) to skip combinatorial checks entirely, leading to over ~10x improvement in unrelated cases. Stack-allocate `[&dyn DependencyPattern]` vs heap `Vec<Box<dyn DependencyPattern>>` to reduce allocation bottlenecks in the hot loop.
