## 2024-05-14 - Combinatorial Optimization Allocation Fast Path
**Learning:** In combinatorial checking of related markets (`find_combinatorial_opportunities`), creating dynamic `String` keys for `HashMap` generation (`m.id.clone()`) during every call was unnecessarily allocating memory, as the hash map only needs to outlive the function scope.
**Action:** Use string slices (`&str`) as keys pointing directly to the original struct data (`m.id.as_str()`) to avoid heap allocations when checking related markets.
