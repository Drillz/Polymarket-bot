use polymarket_bot::shared_types::{Market, Condition};
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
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
    for i in 0..100 {
        m1.conditions.push(Condition {
            name: format!("Condition A{}", i),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: format!("A{}", i),
        });
    }

    let mut m2 = Market {
        id: "m2".to_string(),
        title: "trump_margin_victory".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![],
        neg_risk_market_id: None,
        tags: vec![],
    };
    for i in 0..100 {
        m2.conditions.push(Condition {
            name: format!("Condition B{}", i),
            price: dec!(0.6),
            outcome: Some(true),
            asset_id: format!("B{}", i),
        });
    }

    let start = Instant::now();
    let iter_count = 10;
    for _ in 0..iter_count {
        check_combinatorial_pair(&m1, &m2);
    }
    let duration = start.elapsed();
    println!("Time taken benchmark 1 (related markets): {:?}", duration / iter_count);
}
