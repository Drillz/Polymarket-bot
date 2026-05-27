
## 2024-05-27 - Reduce Heap Allocation in `find_combinatorial_opportunities` Map Creation
**Learning:** `find_combinatorial_opportunities` would previously clone string keys to build the `HashMap` to hold the markets map which can add noticeable allocation overheads in hot paths.
**Action:** Use references `.as_str()` instead of `.clone()` for memory-safe fast mapping, which works as the mapped `Market` instances (and their ids) live as long as the map context.
