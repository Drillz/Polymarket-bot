use polymarket_bot::shared_types::{Market, Condition};
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use rust_decimal_macros::dec;
use chrono::NaiveDate;
use std::time::Instant;

fn main() {
    let mut m1_conditions = Vec::new();
    let mut m2_conditions = Vec::new();

    for i in 0..100 {
        m1_conditions.push(Condition {
            name: format!("Condition {}", i),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: i.to_string(),
        });
        m2_conditions.push(Condition {
            name: format!("Condition {}", i),
            price: dec!(0.6),
            outcome: Some(true),
            asset_id: i.to_string(),
        });
    }

    let m1 = Market {
        id: "m1".to_string(),
        title: "trump_margin_victory".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: m1_conditions,
        neg_risk_market_id: None,
        tags: vec![],
    };

    let m2 = Market {
        id: "m2".to_string(),
        title: "trump_win_presidential_election".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: m2_conditions,
        neg_risk_market_id: None,
        tags: vec![],
    };

    let start = Instant::now();
    for _ in 0..100 {
        check_combinatorial_pair(&m1, &m2);
    }
    let duration = start.elapsed();
    println!("Time taken: {:?}", duration);
}
