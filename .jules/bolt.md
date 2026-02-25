## 2024-05-22 - [Refactoring `analyze_dependency` to reduce allocations]
**Learning:** Hoisting entity extraction and using stack-allocated trait objects instead of `Vec<Box<dyn Trait>>` yielded a ~43% performance improvement (271ms -> 153ms) in combinatorial checks.
**Action:** When implementing trait-based polymorphism in hot loops, consider `[&dyn Trait; N]` or `enum` dispatch instead of heap allocation. Always look for invariant calculations inside nested loops.
