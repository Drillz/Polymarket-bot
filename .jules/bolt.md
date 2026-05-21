
## 2024-05-18 - Combinatorial Check Memory Allocation
**Learning:** `analyze_dependency` was doing a heap allocation (`Vec<Box<dyn DependencyPattern>>`) on every check, and extracting entities via regex into `HashSet`s inside an `O(N*M)` nested condition loop.
**Action:** Avoid heap allocations in hot loops. Use stack-allocated arrays of references `[&dyn Pattern; 5]` and hoist string/regex-based entity extraction outside the condition loops to do it once per market pair.
