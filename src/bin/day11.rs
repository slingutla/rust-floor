fn accepted(raw: &str, rejects: u32) -> Result<u32, &'static str> {
    let total = raw.parse::<u32>().map_err(|_| "invalid count")?;
    total.checked_sub(rejects).ok_or("rejects exceed total")
}
fn main() {
    for raw in ["125", "?", "3"] {
        println!("{raw} => {:?}", accepted(raw, 5));
    }
}
