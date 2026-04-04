import re

with open("src/arbitrage_engine.rs", "r") as f:
    content = f.read()

# Replace analyze_dependency definition
old_analyze_dep = """pub fn analyze_dependency(m1: &Market, c1: &Condition, m2: &Market, c2: &Condition) -> Option<Dependency> {
    if m1.id == m2.id { return None; }
    let entities1 = extract_entities(&m1.title);
    let entities2 = extract_entities(&m2.title);
    let shared: HashSet<_> = entities1.intersection(&entities2).cloned().collect();
    if shared.is_empty() && !m1.title.contains(&m2.title) && !m2.title.contains(&m1.title) {
        return None;
    }

    let patterns: Vec<Box<dyn DependencyPattern>> = vec![
        Box::new(WinnerMarginPattern),
        Box::new(SubsetImplicationPattern),
        Box::new(NumericRangePattern),
        Box::new(StateNationalPattern),
        Box::new(BalanceOfPowerPattern),
    ];

    for pattern in patterns {
        if let Some(dep) = pattern.matches(m1, c1, m2, c2, &shared) {
            return Some(dep);
        }
    }
    None
}"""

new_analyze_dep = """pub fn analyze_dependency(m1: &Market, c1: &Condition, m2: &Market, c2: &Condition, shared: &HashSet<Entity>) -> Option<Dependency> {
    if m1.id == m2.id { return None; }
    if shared.is_empty() && !m1.title.contains(&m2.title) && !m2.title.contains(&m1.title) {
        return None;
    }

    // Stack-allocated array of trait objects avoids O(N*M) heap allocation overhead
    let patterns: [&dyn DependencyPattern; 5] = [
        &WinnerMarginPattern,
        &SubsetImplicationPattern,
        &NumericRangePattern,
        &StateNationalPattern,
        &BalanceOfPowerPattern,
    ];

    for pattern in &patterns {
        if let Some(dep) = pattern.matches(m1, c1, m2, c2, shared) {
            return Some(dep);
        }
    }
    None
}"""

content = content.replace(old_analyze_dep, new_analyze_dep)

# Replace check_combinatorial_pair
old_check_comb = """pub fn check_combinatorial_pair(m1: &Market, m2: &Market) -> Vec<CombinatorialOpportunity> {
    let mut opportunities = Vec::new();
    for c1 in &m1.conditions {
        for c2 in &m2.conditions {
            if let Some(dep) = analyze_dependency(m1, c1, m2, c2) {"""

new_check_comb = """pub fn check_combinatorial_pair(m1: &Market, m2: &Market) -> Vec<CombinatorialOpportunity> {
    let mut opportunities = Vec::new();

    // Hoist expensive entity extraction and intersection out of the O(N*M) nested loops
    let entities1 = extract_entities(&m1.title);
    let entities2 = extract_entities(&m2.title);
    let shared: HashSet<_> = entities1.intersection(&entities2).cloned().collect();

    // Fast path early exit
    if shared.is_empty() && !m1.title.contains(&m2.title) && !m2.title.contains(&m1.title) {
        return opportunities;
    }

    for c1 in &m1.conditions {
        for c2 in &m2.conditions {
            if let Some(dep) = analyze_dependency(m1, c1, m2, c2, &shared) {"""

content = content.replace(old_check_comb, new_check_comb)

# Update tests
content = content.replace(
    "let dep = analyze_dependency(&m1, &m1.conditions[0], &m2, &m2.conditions[0]).unwrap();",
    """let entities1 = extract_entities(&m1.title);
        let entities2 = extract_entities(&m2.title);
        let shared: HashSet<_> = entities1.intersection(&entities2).cloned().collect();
        let dep = analyze_dependency(&m1, &m1.conditions[0], &m2, &m2.conditions[0], &shared).unwrap();"""
)

with open("src/arbitrage_engine.rs", "w") as f:
    f.write(content)
