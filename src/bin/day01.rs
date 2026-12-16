fn main() {
    let produced: u32 = 125;
    let rejected = 8;
    let mut accepted = produced;
    accepted -= rejected;
    println!("WO-42 | accepted {accepted}");
    println!("Rejected {rejected}");
}
