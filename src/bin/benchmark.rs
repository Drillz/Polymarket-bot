use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal_macros::dec;
use std::time::Instant;

fn main() {
    let m1 = Market {
        id: "m1".to_string(),
        title: "trump_win_presidential_election_2024".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: (0..50)
            .map(|i| Condition {
                name: format!("c{}", i),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: "1".to_string(),
            })
            .collect(),
        neg_risk_market_id: None,
        tags: vec![],
    };

    let m2 = Market {
        id: "m2".to_string(),
        title: "trump_margin_victory_2024".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: (0..50)
            .map(|i| Condition {
                name: format!("d{}", i),
                price: dec!(0.6),
                outcome: Some(true),
                asset_id: "2".to_string(),
            })
            .collect(),
        neg_risk_market_id: None,
        tags: vec![],
    };

    let start = Instant::now();
    for _ in 0..100 {
        let _ = check_combinatorial_pair(&m1, &m2);
    }
    let duration = start.elapsed();
    println!("Time elapsed: {:?}", duration);
}
