fn total(hourly: &[u32]) -> u32 {
    let mut sum = 0;
    for &count in hourly {
        sum += count;
    }
    sum
}
fn main() {
    let counts = [35, 40, 45];
    println!("Accepted {}", total(&counts[1..]));
}
