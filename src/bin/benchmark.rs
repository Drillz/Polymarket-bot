use chrono::NaiveDate;
use polymarket_bot::arbitrage_engine::check_combinatorial_pair;
use polymarket_bot::shared_types::{Condition, Market};
use rust_decimal_macros::dec;
use std::time::Instant;

fn main() {
    println!("Running performance benchmark for check_combinatorial_pair...");

    // Create realistic test data with normalized string formats (lowercase, underscores)
    let end_date = NaiveDate::from_ymd_opt(2024, 11, 5).unwrap();

    let m1 = Market {
        id: "m1".to_string(),
        title: "will_donald_trump_win_the_2024_us_presidential_election".to_string(),
        end_date,
        conditions: (0..20)
            .map(|i| Condition {
                name: format!("candidate_{}", i),
                price: dec!(0.5),
                outcome: Some(true),
                asset_id: format!("asset1_{}", i),
            })
            .collect(),
        neg_risk_market_id: None,
        tags: vec![],
    };

    let m2 = Market {
        id: "m2".to_string(),
        title: "donald_trump_margin_of_victory_in_the_2024_presidential_election".to_string(),
        end_date,
        conditions: (0..20)
            .map(|i| Condition {
                name: format!("margin_{}-{}%", i * 5, (i + 1) * 5),
                price: dec!(0.6),
                outcome: Some(true),
                asset_id: format!("asset2_{}", i),
            })
            .collect(),
        neg_risk_market_id: None,
        tags: vec![],
    };

    let m3 = Market {
        id: "m3".to_string(),
        title: "who_will_win_the_nba_finals".to_string(),
        end_date,
        conditions: (0..20)
            .map(|i| Condition {
                name: format!("team_{}", i),
                price: dec!(0.1),
                outcome: Some(true),
                asset_id: format!("asset3_{}", i),
            })
            .collect(),
        neg_risk_market_id: None,
        tags: vec![],
    };

    // Warmup
    for _ in 0..10 {
        let _ = check_combinatorial_pair(&m1, &m2);
        let _ = check_combinatorial_pair(&m1, &m3);
    }

    let iterations = 10_000;

    // Benchmark 1: Related markets (Slow path)
    let start = Instant::now();
    for _ in 0..iterations {
        let _ = check_combinatorial_pair(&m1, &m2);
    }
    let duration1 = start.elapsed();

    // Benchmark 2: Unrelated markets (Fast path opportunity)
    let start = Instant::now();
    for _ in 0..iterations {
        let _ = check_combinatorial_pair(&m1, &m3);
    }
    let duration2 = start.elapsed();

    println!("--- Benchmark Results ({} iterations) ---", iterations);
    println!("Related Markets (Slow path): {:?}", duration1);
    println!("Unrelated Markets (Fast path): {:?}", duration2);
    println!("Total Time: {:?}", duration1 + duration2);
}
