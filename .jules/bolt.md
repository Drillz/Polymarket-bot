## 2024-06-17 - Combinatorial Loops Allocations
**Learning:** Found a major bottleneck in `check_combinatorial_pair` where expensive string parsing, `HashSet` allocations, and dynamic trait object allocations (`Box::new`) inside a nested `for c1 ... for c2` loop caused O(N*M) allocation overhead.
**Action:** Always extract shared entity intersection logic out of the condition loops. Replace heap-allocated vector of trait objects with stack-allocated arrays of references (`[&dyn Trait; N]`) to avoid dynamic dispatch allocation in hot paths.
