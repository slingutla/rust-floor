fn met_goal(good: u32, target: u32) -> bool {
    good >= target
}
fn main() {
    let status = if met_goal(121, 120) { "Met" } else { "Short" };
    println!("{status}");
}
