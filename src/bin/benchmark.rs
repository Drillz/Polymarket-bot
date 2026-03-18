use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal_macros::dec;
use std::time::Instant;

fn main() {
    println!("Generating benchmark data...");

    // Use proper normalization (lowercase with underscores)
    let m1 = Market {
        id: "m1".to_string(),
        title: "trump_win_presidential_election".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: (0..50)
            .map(|i| Condition {
                name: format!("Candidate_{}", i),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: format!("1_{}", i),
            })
            .collect(),
        neg_risk_market_id: None,
        tags: vec![],
    };

    let m2 = Market {
        id: "m2".to_string(),
        title: "trump_margin_victory".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: (0..50)
            .map(|i| Condition {
                name: format!("{}-{}%", i, i + 5),
                price: dec!(0.6),
                outcome: Some(true),
                asset_id: format!("2_{}", i),
            })
            .collect(),
        neg_risk_market_id: None,
        tags: vec![],
    };

    println!("Running benchmark...");
    let iterations = 100;

    let start = Instant::now();
    for _ in 0..iterations {
        let _ = check_combinatorial_pair(&m1, &m2);
    }
    let duration = start.elapsed();

    println!("Total time for {} iterations: {:?}", iterations, duration);
    println!(
        "Average time per pair evaluation: {:?}",
        duration / iterations
    );
}
