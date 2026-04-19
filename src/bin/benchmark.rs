use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal_macros::dec;
use std::time::Instant;

fn main() {
    let mut conditions1 = Vec::new();
    for i in 0..20 {
        conditions1.push(Condition {
            name: format!("Condition {}", i),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: format!("asset_1_{}", i),
        });
    }

    let mut conditions2 = Vec::new();
    for i in 0..20 {
        conditions2.push(Condition {
            name: format!("Condition {}", i),
            price: dec!(0.4),
            outcome: Some(true),
            asset_id: format!("asset_2_{}", i),
        });
    }

    let m1 = Market {
        id: "m1".to_string(),
        title: "trump_presidential_election".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: conditions1,
        neg_risk_market_id: None,
        tags: vec![],
    };

    let m2 = Market {
        id: "m2".to_string(),
        title: "trump_margin_victory".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: conditions2,
        neg_risk_market_id: None,
        tags: vec![],
    };

    println!("Starting benchmark...");
    let start = Instant::now();

    let iterations = 50_000;
    for _ in 0..iterations {
        let _ = check_combinatorial_pair(&m1, &m2);
    }

    let duration = start.elapsed();
    println!(
        "Executed {} iterations of check_combinatorial_pair in {:?}",
        iterations, duration
    );
}
