## 2024-11-20 - [Arbitrage Engine Allocation Removal]
**Learning:** `DependencyPattern` implementations were redundantly allocating `String`s via `to_lowercase()` even when inputs were already normalized. Also, `analyze_dependency` was allocating `Vec<Box<dyn DependencyPattern>>` on every call inside a nested loop. Removing these allocations yielded a ~7.8x speedup in the combinatorial check hot path.
**Action:** Always check if string normalization happens upstream before re-normalizing. Avoid allocating vectors or boxing traits inside hot loops; use static arrays or unrolled loops.
