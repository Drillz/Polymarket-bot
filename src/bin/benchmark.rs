use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal_macros::dec;
use std::time::Instant;

fn main() {
    let mut m1 = Market {
        id: "m1".to_string(),
        title: "trump_margin_victory".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![],
        neg_risk_market_id: None,
        tags: vec![],
    };
    for i in 0..20 {
        m1.conditions.push(Condition {
            name: format!("{}-{}%", i, i + 5),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: i.to_string(),
        });
    }

    let mut m2 = Market {
        id: "m2".to_string(),
        title: "trump_win_presidential_election".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![],
        neg_risk_market_id: None,
        tags: vec![],
    };
    for i in 0..20 {
        m2.conditions.push(Condition {
            name: format!("Donald Trump {}", i),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: i.to_string(),
        });
    }

    let start = Instant::now();
    for _ in 0..1000 {
        check_combinatorial_pair(&m1, &m2);
    }
    let duration = start.elapsed();
    println!("Time elapsed (related): {:?}", duration);

    let mut m3 = Market {
        id: "m3".to_string(),
        title: "some_unrelated_market".to_string(),
        end_date: NaiveDate::from_ymd_opt(2024, 11, 5).unwrap(),
        conditions: vec![],
        neg_risk_market_id: None,
        tags: vec![],
    };
    for i in 0..20 {
        m3.conditions.push(Condition {
            name: format!("Unrelated {}", i),
            price: dec!(0.5),
            outcome: Some(true),
            asset_id: i.to_string(),
        });
    }

    let start_unrelated = Instant::now();
    for _ in 0..1000 {
        check_combinatorial_pair(&m1, &m3);
    }
    let duration_unrelated = start_unrelated.elapsed();
    println!("Time elapsed (unrelated): {:?}", duration_unrelated);
}
