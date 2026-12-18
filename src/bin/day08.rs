use std::collections::HashMap;
fn main() {
    let batches = vec![("WO-42", 50), ("WO-99", 25), ("WO-42", 70),("WO-42", 7)];
    let mut totals = HashMap::new();
    for (id, qty) in batches {
        *totals.entry(id).or_insert(0) += qty;
    }
    println!("WO-42 {} | WO-99 {}", totals["WO-42"], totals["WO-99"]);
}
