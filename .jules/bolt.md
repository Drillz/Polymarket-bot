## 2024-05-18 - Combinatorial Check Optimization

**Learning:** The inner loop of `analyze_dependency` allocates `Box<dyn DependencyPattern>` dynamically on every call, and it is called in an O(N*M) nested loop.
**Action:** Use an array of references to avoid heap allocations.
