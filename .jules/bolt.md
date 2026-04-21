## 2024-05-19 - Combinatorial Opportunity O(N*M) Overhead Optimization
**Learning:** Checking combinatorial pair relationships has an inherent O(N*M) loop over conditions. In `arbitrage_engine.rs`, entity extraction and substring evaluation inside these loops adds considerable latency (~338ms per 10k iterations vs ~185ms).
**Action:** When implementing graph search or cross-comparisons over sets/conditions, always check whether shared attributes (like entity sets or general substring comparisons of titles) can be hoisted out and evaluated once per pair rather than deeply inside loops.
