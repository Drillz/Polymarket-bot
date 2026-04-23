use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal_macros::dec;
use std::time::Instant;

fn main() {
    let m1 = Market {
        id: "m1".to_string(),
        title: "trump_win_presidential_election".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![
            Condition {
                name: "Donald Trump".to_string(),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: "1".to_string(),
            },
            Condition {
                name: "Kamala Harris".to_string(),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: "2".to_string(),
            },
        ],
        neg_risk_market_id: None,
        tags: vec![],
    };

    let m2 = Market {
        id: "m2".to_string(),
        title: "trump_margin_victory".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![
            Condition {
                name: "5-10%".to_string(),
                price: dec!(0.6),
                outcome: Some(true),
                asset_id: "3".to_string(),
            },
            Condition {
                name: "10-15%".to_string(),
                price: dec!(0.4),
                outcome: Some(true),
                asset_id: "4".to_string(),
            },
            Condition {
                name: "0-5%".to_string(),
                price: dec!(0.2),
                outcome: Some(true),
                asset_id: "5".to_string(),
            },
            Condition {
                name: "15-20%".to_string(),
                price: dec!(0.1),
                outcome: Some(true),
                asset_id: "6".to_string(),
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
    println!("Benchmark took {:?}", duration);
}
