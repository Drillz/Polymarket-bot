sed -i 's/or_insert_with(Vec::new)/or_default()/' src/execution_analyzer.rs
sed -i 's/or_insert_with(Vec::new)/or_default()/' src/normalization.rs
