fn main() {
    let batches = [("pass", 50), ("hold", 5), ("pass", 70)];
    let wanted = "pass";
    let good: u32 = batches
        .iter()
        .filter(|row| row.0 == wanted)
        .map(|row| row.1)
        .sum();
    println!("Selected {good}");
}
