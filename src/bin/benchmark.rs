use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal::Decimal;
use std::time::Instant;

fn main() {
    let m1 = Market {
        id: "m1".to_string(),
        title: "trump_presidency_win".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: (0..50)
            .map(|i| Condition {
                name: format!("trump {}", i),
                price: Decimal::new(5, 1),
                outcome: Some(true),
                asset_id: i.to_string(),
            })
            .collect(),
        neg_risk_market_id: None,
        tags: vec![],
    };

    let m2 = Market {
        id: "m2".to_string(),
        title: "trump_margin_victory".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: (0..50)
            .map(|i| Condition {
                name: format!("{} - {}%", i, i + 5),
                price: Decimal::new(6, 1),
                outcome: Some(true),
                asset_id: i.to_string(),
            })
            .collect(),
        neg_risk_market_id: None,
        tags: vec![],
    };

    // Warmup
    for _ in 0..10 {
        check_combinatorial_pair(&m1, &m2);
    }

    let start = Instant::now();
    for _ in 0..100 {
        check_combinatorial_pair(&m1, &m2);
    }
    let duration = start.elapsed();

    println!("Benchmark completed in: {:?}", duration);
}
