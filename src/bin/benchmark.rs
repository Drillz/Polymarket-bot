use std::time::Instant;
use polymarket_bot::shared_types::{Market, Condition};
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use rust_decimal_macros::dec;
use chrono::NaiveDate;

fn main() {
    let mut conditions1 = Vec::new();
    let mut conditions2 = Vec::new();

    for i in 0..50 {
        conditions1.push(Condition {
            name: format!("candidate_{}", i),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: i.to_string(),
        });
        conditions2.push(Condition {
            name: format!("candidate_{}", i),
            price: dec!(0.4),
            outcome: Some(true),
            asset_id: (i + 100).to_string(),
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

    let start = Instant::now();
    let mut total_opps = 0;

    // Run multiple times to get a measurable duration
    for _ in 0..100 {
        let opps = check_combinatorial_pair(&m1, &m2);
        total_opps += opps.len();
    }

    let duration = start.elapsed();
    println!("Found {} opportunities", total_opps);
    println!("Time elapsed in check_combinatorial_pair: {:?}", duration);
}
