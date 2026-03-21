use polymarket_bot::shared_types::{Market, Condition};
use polymarket_bot::arbitrage_engine::{analyze_dependency, check_combinatorial_pair};
use rust_decimal_macros::dec;
use chrono::NaiveDate;
use std::time::Instant;

fn main() {
    let mut conditions1 = Vec::new();
    let mut conditions2 = Vec::new();

    for i in 0..10 {
        conditions1.push(Condition {
            name: format!("candidate_{}", i),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: i.to_string(),
        });
        conditions2.push(Condition {
            name: format!("candidate_{}", i),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: (i + 10).to_string(),
        });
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

    // Warmup
    for _ in 0..100 {
        check_combinatorial_pair(&m1, &m2);
    }

    let start = Instant::now();
    let iters = 10000;
    for _ in 0..iters {
        check_combinatorial_pair(&m1, &m2);
    }
    let duration = start.elapsed();
    println!("Benchmark took: {:?}", duration);
    println!("Time per pair check: {:?}", duration / iters);
}
