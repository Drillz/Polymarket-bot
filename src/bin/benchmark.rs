use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, DependencyGraph, Market};
use rust_decimal_macros::dec;
use std::time::Instant;

fn main() {
    let mut conditions1 = Vec::new();
    let mut conditions2 = Vec::new();

    // Create 50 conditions for each market to simulate a complex combinatorial check
    for i in 0..50 {
        conditions1.push(Condition {
            name: format!("candidate_{}", i),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: format!("asset_1_{}", i),
        });

        conditions2.push(Condition {
            name: format!("candidate_{}", i),
            price: dec!(0.4),
            outcome: Some(true),
            asset_id: format!("asset_2_{}", i),
        });
    }

    let m1 = Market {
        id: "m1".to_string(),
        title: "who_will_win_presidential_election_trump".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: conditions1,
        neg_risk_market_id: None,
        tags: vec![],
    };

    let m2 = Market {
        id: "m2".to_string(),
        title: "trump_margin_of_victory_in_swing_states".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: conditions2,
        neg_risk_market_id: None,
        tags: vec![],
    };

    println!("Warming up...");
    for _ in 0..10 {
        let _ = check_combinatorial_pair(&m1, &m2);
    }

    println!("Running benchmark...");
    let start = Instant::now();
    let iterations = 100;

    for _ in 0..iterations {
        let _ = check_combinatorial_pair(&m1, &m2);
    }

    let duration = start.elapsed();
    println!("Time taken for {} iterations: {:?}", iterations, duration);
    println!(
        "Average time per pair check: {:?}",
        duration / iterations as u32
    );
}
