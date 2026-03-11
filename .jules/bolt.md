## 2024-05-24 - Combinatorial Check Allocation Overhead

**Learning:** When executing nested loops in high-frequency combinatorial market checks (e.g., N^2 condition comparisons), hidden heap allocations like `Vec<Box<dyn Trait>>` or string manipulation in inner loops exponentially compound execution time. The `extract_entities` function was being recomputed multiple times per condition pair unnecessarily.

**Action:** Always hoist entity extraction, normalization, and invariant calculations out of nested condition loops. Use stack-allocated structures, such as arrays of references (`[&dyn Trait; N]`), instead of boxed dynamically dispatched vectors to avoid repeated allocations in hot paths. Implement early exits based on invariant attributes before executing the heavy loop logic.
