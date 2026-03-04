use polymarket_bot::shared_types::{Market, Condition};
use polymarket_bot::arbitrage_engine::{check_combinatorial_pair};
use rust_decimal_macros::dec;
use chrono::NaiveDate;
use std::time::Instant;

fn main() {
    let mut m1 = Market {
        id: "m1".to_string(),
        title: "trump_win_presidential_election".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![],
        neg_risk_market_id: None,
        tags: vec![],
    };

    let mut m2 = Market {
        id: "m2".to_string(),
        title: "trump_margin_victory".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![],
        neg_risk_market_id: None,
        tags: vec![],
    };

    // Add many conditions to simulate real combinatorial checking
    for i in 0..50 {
        m1.conditions.push(Condition {
            name: format!("trump_wins_{}", i),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: format!("asset_1_{}", i),
        });
        m2.conditions.push(Condition {
            name: format!("{}-{}%", i, i+5),
            price: dec!(0.6),
            outcome: Some(true),
            asset_id: format!("asset_2_{}", i),
        });
    }

    // Warm up
    for _ in 0..10 {
        let _ = check_combinatorial_pair(&m1, &m2);
    }

    let start = Instant::now();
    let iterations = 1000;
    for _ in 0..iterations {
        let _ = check_combinatorial_pair(&m1, &m2);
    }
    let duration = start.elapsed();

    println!("Benchmark completed in {:?}", duration);
    println!("Average time per check_combinatorial_pair: {:?}", duration / iterations as u32);
}
