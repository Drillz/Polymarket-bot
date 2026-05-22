## 2024-05-22 - Nested Allocations in Arbitrage Condition Checks
**Learning:** `Vec<Box<dyn Trait>>` heap allocations inside O(N*M) nested hot loops can be exceptionally slow. In `src/arbitrage_engine.rs`, `analyze_dependency` dynamically built a `Vec` for every pair of conditions tested between related markets.
**Action:** Use stack-allocated arrays like `[&dyn Trait; N]` for known, finite length trait collections to bypass allocation overhead completely on critical paths.
