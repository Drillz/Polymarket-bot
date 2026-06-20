
## 2024-06-20 - Avoid O(N*M) redundant entity extraction overhead
**Learning:** In combinatorial pair evaluation, computing shared entities inside nested condition loops introduces severe memory allocation and execution overhead. Moving this entity intersection logic out of the loops, while creating a new `analyze_dependency_with_shared` function to pass in pre-computed sets, improves performance by roughly 40%.
**Action:** When evaluating cross-combinations, extract heavy computations and allocations that only depend on the top-level items outside the nested combinatorial loops.
