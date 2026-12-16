trait Counted {
    fn accepted(&self) -> u32;
}
struct Batch {
    good: u32,
}
impl Counted for Batch {
    fn accepted(&self) -> u32 {
        self.good
    }
}
fn report<T: Counted>(record: &T) {
    println!("Accepted {}", record.accepted());
}
fn main() {
    report(&Batch { good: 120 });
}
