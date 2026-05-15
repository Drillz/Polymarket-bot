## 2024-05-15 - Fast Path in Combinatorial Check

**Learning:** When searching for dependencies across market conditions in `check_combinatorial_pair`, a lot of redundant entity extraction happens across condition checks since conditions share titles from the `Market`. We can precompute the entities extraction and shared entity set outside of the O(N * M) nested loops and provide an early return if there are no shared entities and no substring titles. This reduces parsing time significantly. Furthermore, reusing array allocation for patterns prevents dynamic memory allocations per call.
**Action:** Extract entity calculation and intersections out of loops and pass them directly.
