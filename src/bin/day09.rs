fn main() {
    let batches = [("pass", 50), ("hold", 5), ("pass", 70), ("hold", 10), ("pass", 30)];
    let wanted = "pass";
    let good: u32 = batches
        .iter()
        .filter(|row| row.0 == wanted)
        .map(|row| row.1)
        .sum();
    println!("Selected {good}");

    let stage = "hold";
    let held: u32 = batches
        .iter()
        .filter(|row| row.0 == stage)
        .map(|row| row.1)
        .sum();
    println!("Staged {held}");
}
