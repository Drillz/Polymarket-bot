use polymarket_bot::arbitrage_engine::analyze_dependency;
use polymarket_bot::shared_types::{Market, Condition};
use rust_decimal_macros::dec;
use chrono::NaiveDate;
use std::time::Instant;

fn main() {
    let m1 = Market {
        id: "m1".to_string(),
        title: "will donald trump win the presidency".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![Condition { name: "Donald Trump".to_string(), price: dec!(0.5), outcome: Some(true), asset_id: "1".to_string() }],
        neg_risk_market_id: None,
        tags: vec![],
    };

    let m2 = Market {
        id: "m2".to_string(),
        title: "trump margin of victory".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![Condition { name: "5-10%".to_string(), price: dec!(0.6), outcome: Some(true), asset_id: "2".to_string() }],
        neg_risk_market_id: None,
        tags: vec![],
    };

    let iterations = 1_000_000;
    let start = Instant::now();

    for _ in 0..iterations {
        let _ = analyze_dependency(&m1, &m1.conditions[0], &m2, &m2.conditions[0]);
    }

    let duration = start.elapsed();
    println!("Time taken for {} iterations: {:?}", iterations, duration);
}
