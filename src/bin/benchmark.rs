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
            name: format!("trump_win_{}", i),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: format!("asset_1_{}", i),
        });
        m2_conditions.push(Condition {
            name: format!("trump_margin_{}", i),
            price: dec!(0.4),
            outcome: Some(true),
            asset_id: format!("asset_2_{}", i),
        });
    }

    let m1 = Market {
        id: "m1".to_string(),
        title: "trump_win_presidential_election".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: m1_conditions,
        neg_risk_market_id: None,
        tags: vec![],
    };

    let m2 = Market {
        id: "m2".to_string(),
        title: "trump_margin_victory".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: m2_conditions,
        neg_risk_market_id: None,
        tags: vec![],
    };

    println!("Warming up...");
    for _ in 0..10 {
        let _ = check_combinatorial_pair(&m1, &m2);
    }

    println!("Benchmarking...");
    let start = Instant::now();
    let iterations = 100;

    let mut total_opps = 0;
    for _ in 0..iterations {
        let opps = check_combinatorial_pair(&m1, &m2);
        total_opps += opps.len();
    }

    let duration = start.elapsed();
    println!("Total time for {} iterations: {:?}", iterations, duration);
    println!("Average time per iteration: {:?}", duration / iterations);
    println!("Total opps found: {}", total_opps);
}
