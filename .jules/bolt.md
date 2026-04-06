## 2024-05-18 - Combinatorial Check Hoisting
**Learning:** O(N*M) combinatorial checks in `check_combinatorial_pair` were recomputing expensive entity extraction and set intersections for every condition pair. Hoisting these operations outside the nested loops and adding an early exit for markets with no shared entities significantly reduced overhead.
**Action:** When performing cross-product logic on entities, always check if invariant data (like market-level attributes) can be processed once before entering the inner loops.
