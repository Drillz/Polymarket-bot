## 2024-05-19 - Fast Path Optimization

**Learning:** `analyze_dependency` was dynamically allocating `Vec<Box<dyn DependencyPattern>>` inside the O(N * M) loop of `check_combinatorial_pair`. Additionally, `extract_entities` and string logic was running repeatedly.

**Action:** Optimized `analyze_dependency` to receive pre-computed `shared` entities and replaced the heap allocation (`Vec<Box<...>>`) with a static array of trait object references (`[&dyn DependencyPattern; 5]`). Hoisted `extract_entities` to only run once per market pair, leading to an over 4x speedup on benchmarks (~800ms -> ~190ms for 100 iterations of 100x100 condition loop).
