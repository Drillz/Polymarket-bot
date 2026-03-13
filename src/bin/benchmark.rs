use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::{analyze_dependency, check_combinatorial_pair};
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal_macros::dec;
use std::time::Instant;

fn main() {
    let m1 = Market {
        id: "m1".to_string(),
        title: "trump_win_presidential_election".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![
            Condition {
                name: "Donald Trump".to_string(),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: "1".to_string(),
            },
            Condition {
                name: "Kamala Harris".to_string(),
                price: dec!(0.4),
                outcome: Some(false),
                asset_id: "3".to_string(),
            },
        ],
        neg_risk_market_id: None,
        tags: vec![],
    };
    let m2 = Market {
        id: "m2".to_string(),
        title: "trump_margin_victory".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![
            Condition {
                name: "5-10%".to_string(),
                price: dec!(0.6),
                outcome: Some(true),
                asset_id: "2".to_string(),
            },
            Condition {
                name: "0-5%".to_string(),
                price: dec!(0.3),
                outcome: Some(true),
                asset_id: "4".to_string(),
            },
        ],
        neg_risk_market_id: None,
        tags: vec![],
    };

    let m3 = Market {
        id: "m3".to_string(),
        title: "biden_win_presidential_election".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![
            Condition {
                name: "Joe Biden".to_string(),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: "1".to_string(),
            },
            Condition {
                name: "Kamala Harris".to_string(),
                price: dec!(0.4),
                outcome: Some(false),
                asset_id: "3".to_string(),
            },
        ],
        neg_risk_market_id: None,
        tags: vec![],
    };

    let iters = 100_000;

    // Benchmark 1: Related markets
    let start = Instant::now();
    for _ in 0..iters {
        check_combinatorial_pair(&m1, &m2);
    }
    let duration1 = start.elapsed();
    println!("Related markets check: {:?}", duration1);

    // Benchmark 2: Unrelated markets
    let start = Instant::now();
    for _ in 0..iters {
        check_combinatorial_pair(&m3, &m2);
    }
    let duration2 = start.elapsed();
    println!("Unrelated markets check: {:?}", duration2);
}
