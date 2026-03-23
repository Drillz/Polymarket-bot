use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal_macros::dec;
use std::time::Instant;

fn main() {
    let m1 = Market {
        id: "m1".to_string(),
        title: "trump_presidency".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![
            Condition {
                name: "Cond1".to_string(),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: "a1".to_string(),
            },
            Condition {
                name: "Cond2".to_string(),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: "a2".to_string(),
            },
            Condition {
                name: "Cond3".to_string(),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: "a3".to_string(),
            },
            Condition {
                name: "Cond4".to_string(),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: "a4".to_string(),
            },
            Condition {
                name: "Cond5".to_string(),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: "a5".to_string(),
            },
        ],
        neg_risk_market_id: None,
        tags: vec![],
    };
    let m2 = Market {
        id: "m2".to_string(),
        title: "trump_margin".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![
            Condition {
                name: "5-10%".to_string(),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: "b1".to_string(),
            },
            Condition {
                name: "10-20%".to_string(),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: "b2".to_string(),
            },
            Condition {
                name: "20-30%".to_string(),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: "b3".to_string(),
            },
            Condition {
                name: "30-40%".to_string(),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: "b4".to_string(),
            },
            Condition {
                name: "40-50%".to_string(),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: "b5".to_string(),
            },
        ],
        neg_risk_market_id: None,
        tags: vec![],
    };

    let start = Instant::now();
    for _ in 0..10_000 {
        let _ = check_combinatorial_pair(&m1, &m2);
    }
    let duration = start.elapsed();
    println!("Benchmark Time: {:?}", duration);
}
