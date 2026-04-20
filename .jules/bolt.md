## 2024-04-20 - Combinatorial Arbitrage Bot Performance Bottleneck

**Learning:** The O(N*M) nested loops over conditions in `check_combinatorial_pair` were calling `extract_entities` and doing HashSet intersections for every single condition pair. They were also doing heap allocations for patterns each time via `Box::new()`.

**Action:** Hoisted the market-level shared entity extraction above the condition loops to only run once per market pair check, and used stack-allocated arrays of `&dyn DependencyPattern` instead of `Vec<Box<dyn DependencyPattern>>` to avoid dynamic allocation overhead entirely.
