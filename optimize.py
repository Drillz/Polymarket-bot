import re

with open("src/arbitrage_engine.rs", "r") as f:
    content = f.read()

# Replace analyze_dependency and add analyze_dependency_inner
search_analyze = """pub fn analyze_dependency(m1: &Market, c1: &Condition, m2: &Market, c2: &Condition) -> Option<Dependency> {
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

replace_analyze = """fn analyze_dependency_inner(m1: &Market, c1: &Condition, m2: &Market, c2: &Condition, shared: &HashSet<Entity>) -> Option<Dependency> {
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
}

pub fn analyze_dependency(m1: &Market, c1: &Condition, m2: &Market, c2: &Condition) -> Option<Dependency> {
    if m1.id == m2.id { return None; }
    let entities1 = extract_entities(&m1.title);
    let entities2 = extract_entities(&m2.title);
    let shared: HashSet<_> = entities1.intersection(&entities2).cloned().collect();
    if shared.is_empty() && !m1.title.contains(&m2.title) && !m2.title.contains(&m1.title) {
        return None;
    }

    analyze_dependency_inner(m1, c1, m2, c2, &shared)
}"""

content = content.replace(search_analyze, replace_analyze)

# Replace check_combinatorial_pair
search_check = """pub fn check_combinatorial_pair(m1: &Market, m2: &Market) -> Vec<CombinatorialOpportunity> {
    let mut opportunities = Vec::new();
    for c1 in &m1.conditions {
        for c2 in &m2.conditions {
            if let Some(dep) = analyze_dependency(m1, c1, m2, c2) {"""

replace_check = """pub fn check_combinatorial_pair(m1: &Market, m2: &Market) -> Vec<CombinatorialOpportunity> {
    let mut opportunities = Vec::new();

    if m1.id == m2.id { return opportunities; }
    let entities1 = extract_entities(&m1.title);
    let entities2 = extract_entities(&m2.title);
    let shared: HashSet<_> = entities1.intersection(&entities2).cloned().collect();
    if shared.is_empty() && !m1.title.contains(&m2.title) && !m2.title.contains(&m1.title) {
        return opportunities;
    }

    for c1 in &m1.conditions {
        for c2 in &m2.conditions {
            if let Some(dep) = analyze_dependency_inner(m1, c1, m2, c2, &shared) {"""

content = content.replace(search_check, replace_check)

with open("src/arbitrage_engine.rs", "w") as f:
    f.write(content)
