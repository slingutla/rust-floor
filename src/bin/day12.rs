mod counts {
    pub fn accepted(total: u32, rejected: u32) -> Option<u32> {
        total.checked_sub(rejected)
    }
}
fn main() {
    println!("{:?}", counts::accepted(125, 5));
}
#[cfg(test)]
mod tests {
    use super::counts::accepted;
    #[test]
    fn all_rejected() {
        assert_eq!(accepted(5, 5), Some(0));
    }
    #[test]
    fn impossible_count() {
        assert_eq!(accepted(4, 5), None);
    }
}
