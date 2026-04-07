## 2024-05-15 - [Optimize combinatorial checks]
**Learning:** `check_combinatorial_pair` computes set intersection of extracted entities for every pair of conditions, causing O(N*M) allocations of Strings and HashSets in the inner loop.
**Action:** Extract entities and compute the shared intersection once per market pair and pass it to `analyze_dependency` to avoid re-allocating inside the condition pair loop. Also replaced dynamic Vec allocation for patterns in `analyze_dependency` with a stack-allocated array of trait references.
