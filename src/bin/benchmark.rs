use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal_macros::dec;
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
            name: format!("Donald Trump {}", i),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: format!("{}", i),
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
            name: format!("5-10% {}", i),
            price: dec!(0.6),
            outcome: Some(true),
            asset_id: format!("{}", i),
        });
    }

    let start = Instant::now();
    for _ in 0..100 {
        check_combinatorial_pair(&m1, &m2);
    }
    let duration = start.elapsed();
    println!("Time elapsed: {:?}", duration);
}
