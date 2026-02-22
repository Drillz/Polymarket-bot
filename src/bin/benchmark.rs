use std::time::Instant;
use rust_decimal_macros::dec;
use chrono::NaiveDate;
use polymarket_bot::shared_types::{Market, Condition};
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;

fn main() {
    let m1 = Market {
        id: "m1".to_string(),
        title: "Will Trump win the 2024 US Presidential Election?".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: (0..10).map(|i| Condition {
            name: format!("Condition {}", i),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: format!("1_{}", i)
        }).collect(),
        neg_risk_market_id: None,
        tags: vec!["politics".to_string()],
    };

    let m2 = Market {
        id: "m2".to_string(),
        title: "Trump margin of victory in 2024 election".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: (0..10).map(|i| Condition {
            name: format!("Condition {}", i),
            price: dec!(0.4),
            outcome: Some(true),
            asset_id: format!("2_{}", i)
        }).collect(),
        neg_risk_market_id: None,
        tags: vec!["politics".to_string()],
    };

    let start = Instant::now();
    let iterations = 1000;
    for _ in 0..iterations {
        check_combinatorial_pair(&m1, &m2);
    }
    let duration = start.elapsed();

    println!("Time per iteration: {:?}", duration / iterations as u32);
    println!("Total time: {:?}", duration);
}
