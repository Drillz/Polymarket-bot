use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal_macros::dec;
use std::time::Instant;

fn main() {
    let mut conditions1 = Vec::new();
    for i in 0..100 {
        conditions1.push(Condition {
            name: format!("trump_margin_>_{}%", i),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: i.to_string(),
        });
    }

    let mut conditions2 = Vec::new();
    for i in 0..100 {
        conditions2.push(Condition {
            name: format!("trump_margin_>_{}%", i + 5),
            price: dec!(0.4),
            outcome: Some(true),
            asset_id: (i + 100).to_string(),
        });
    }

    let m1 = Market {
        id: "m1".to_string(),
        title: "trump_presidential_election_winner".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: conditions1,
        neg_risk_market_id: None,
        tags: vec![],
    };

    let m2 = Market {
        id: "m2".to_string(),
        title: "trump_margin_of_victory".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: conditions2,
        neg_risk_market_id: None,
        tags: vec![],
    };

    // Warmup
    for _ in 0..10 {
        let _ = check_combinatorial_pair(&m1, &m2);
    }

    let start = Instant::now();
    let mut total_opps = 0;
    for _ in 0..100 {
        let opps = check_combinatorial_pair(&m1, &m2);
        total_opps += opps.len();
    }
    let duration = start.elapsed();

    println!("Total opportunities found: {}", total_opps);
    println!("Time taken for 100 iterations: {:?}", duration);
}
