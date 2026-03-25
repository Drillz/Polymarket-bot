use polymarket_bot::arbitrage_engine::{find_combinatorial_opportunities};
use polymarket_bot::shared_types::{Market, Condition, DependencyGraph};
use rust_decimal_macros::dec;
use chrono::NaiveDate;
use std::time::Instant;

fn main() {
    let mut markets = Vec::new();
    let mut dep_graph = DependencyGraph::default();

    for i in 0..10 {
        let mut conditions = Vec::new();
        for j in 0..10 {
             conditions.push(Condition {
                name: format!("Condition {}", j),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: format!("{}_{}", i, j),
            });
        }
        markets.push(Market {
            id: format!("m{}", i),
            title: format!("market_{}", i),
            end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
            conditions,
            neg_risk_market_id: None,
            tags: vec![],
        });
    }

    for i in 0..10 {
        for j in (i+1)..10 {
            dep_graph.related_markets.push((format!("m{}", i), format!("m{}", j)));
        }
    }

    println!("Warming up...");
    for _ in 0..10 {
        find_combinatorial_opportunities(&markets, &dep_graph);
    }

    println!("Running benchmark...");
    let start = Instant::now();
    let iterations = 100;

    for _ in 0..iterations {
        find_combinatorial_opportunities(&markets, &dep_graph);
    }

    let duration = start.elapsed();
    println!("Time per iteration: {:?}", duration / iterations);
}