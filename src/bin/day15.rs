fn gap(total: u32, rejected: u32, erp: u32) -> Result<i64, &'static str> {
    let good = total.checked_sub(rejected).ok_or("invalid rejects")?;
    Ok(i64::from(good) - i64::from(erp))
}
fn main() {
    match gap(125, 5, 118) {
        Ok(0) => println!("WO-42 | matched"),
        Ok(n) => println!("WO-42 | review {n:+} units"),
        Err(e) => println!("WO-42 | {e}"),
    }
}
#[cfg(test)]
mod tests {
    use super::gap;
    #[test]
    fn same_counts() {
        assert_eq!(gap(125, 5, 120), Ok(0));
    }
    #[test]
    fn fewer_in_erp() {
        assert_eq!(gap(125, 5, 118), Ok(2));
    }
    #[test]
    fn invalid_rejects() {
        assert!(gap(2, 3, 0).is_err());
    }
}
