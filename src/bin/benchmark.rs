use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Market, Condition};
use rust_decimal_macros::dec;
use chrono::NaiveDate;
use std::time::Instant;

fn main() {
    let mut conditions1 = vec![];
    let mut conditions2 = vec![];
    for i in 0..10 {
        conditions1.push(Condition { name: format!("c{}", i), price: dec!(0.5), outcome: Some(true), asset_id: format!("1_{}", i) });
        conditions2.push(Condition { name: format!("c{}", i), price: dec!(0.6), outcome: Some(true), asset_id: format!("2_{}", i) });
    }

    let m1 = Market {
        id: "m1".to_string(),
        title: "trump_win_presidential_election".to_string(),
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

    let iterations = 10_000;

    // Warmup
    for _ in 0..100 {
        check_combinatorial_pair(&m1, &m2);
    }

    let start = Instant::now();
    for _ in 0..iterations {
        check_combinatorial_pair(&m1, &m2);
    }
    let duration = start.elapsed();

    println!("Time for {} iterations (positive match): {:?}", iterations, duration);
}
