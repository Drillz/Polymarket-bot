use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal_macros::dec;
use std::time::Instant;

fn main() {
    let mut m1 = Market {
        id: "m1".to_string(),
        title: "trump_margin".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![],
        neg_risk_market_id: None,
        tags: vec![],
    };
    for i in 0..10 {
        m1.conditions.push(Condition {
            name: format!("c{}", i),
            price: dec!(0.6),
            outcome: Some(true),
            asset_id: format!("1_{}", i),
        });
    }

    let mut m2 = Market {
        id: "m2".to_string(),
        title: "trump_margin".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![],
        neg_risk_market_id: None,
        tags: vec![],
    };
    for i in 0..10 {
        m2.conditions.push(Condition {
            name: format!("c{}", i),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: format!("2_{}", i),
        });
    }

    let start = Instant::now();
    for _ in 0..10000 {
        check_combinatorial_pair(&m1, &m2);
    }
    println!("Elapsed: {:?}", start.elapsed());
}
