use std::time::Instant;
use chrono::NaiveDate;
use rust_decimal_macros::dec;
use polymarket_bot::shared_types::{Market, Condition};
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;

fn main() {
    let m1 = Market {
        id: "m1".to_string(),
        title: "trump_margin_victory".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: (0..100).map(|i| Condition {
            name: format!("{}-{}%", i, i+5),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: i.to_string()
        }).collect(),
        neg_risk_market_id: None,
        tags: vec![],
    };

    // Now make m2 actually related so it passes the fast-path check
    let m2 = Market {
        id: "m2".to_string(),
        title: "trump_margin_victory_2".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: (0..100).map(|i| Condition {
            name: format!("{}-{}%", i, i+5),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: i.to_string()
        }).collect(),
        neg_risk_market_id: None,
        tags: vec![],
    };

    let start = Instant::now();
    for _ in 0..10 {
        let opps = check_combinatorial_pair(&m1, &m2);
        std::hint::black_box(opps);
    }
    let duration = start.elapsed();

    println!("Time: {:?}", duration);
}
