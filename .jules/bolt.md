## 2024-05-18 - Hoisting Entity Extraction and Array Initialization

**Learning:** When executing combinatorial arbitrage checks over an N*M nested grid of market conditions, performing heavy entity string extractions and set intersections inside the nested loops results in redundant execution and O(N*M) performance bottlenecks. Additionally, initializing standard `Vec` inside a tight loop triggers a large amount of heap allocations which degrade execution speed significantly.

**Action:** Extract text manipulations and Set intersections out of the inner condition evaluation loop by hoisting them to the top of `check_combinatorial_pair`. Additionally, use statically-sized arrays (`[&dyn Trait; N]`) for pattern matching checks to avoid heap allocations.
