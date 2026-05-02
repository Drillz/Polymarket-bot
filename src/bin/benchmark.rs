use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal::Decimal;
use std::time::Instant;

fn main() {
    let mut conditions1 = Vec::new();
    let mut conditions2 = Vec::new();

    // Create 100 conditions for each to make the loop O(N*M) heavy
    for i in 0..100 {
        conditions1.push(Condition {
            name: format!("Condition {}", i),
            price: Decimal::new(50, 2),
            outcome: Some(true),
            asset_id: format!("asset1_{}", i),
        });
        conditions2.push(Condition {
            name: format!("Condition {}", i),
            price: Decimal::new(40, 2),
            outcome: Some(true),
            asset_id: format!("asset2_{}", i),
        });
    }

    let m1 = Market {
        id: "m1".to_string(),
        title: "trump_presidency_election".to_string(), // normalized title matching entities
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: conditions1,
        neg_risk_market_id: None,
        tags: vec![],
    };

    let m2 = Market {
        id: "m2".to_string(),
        title: "trump_popular_vote".to_string(), // shares "trump"
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: conditions2,
        neg_risk_market_id: None,
        tags: vec![],
    };

    // Warm up
    check_combinatorial_pair(&m1, &m2);

    let start = Instant::now();
    for _ in 0..100 {
        check_combinatorial_pair(&m1, &m2);
    }
    let duration = start.elapsed();
    println!("Benchmark took: {:?}", duration);
}
