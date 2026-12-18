trait Counted {
    fn accepted(&self) -> u32;
}
struct Batch {
    good: u32,
}

struct Pallet {
    boxes: u32,
    units_per_box: u32,
}
impl Counted for Batch {
    fn accepted(&self) -> u32 {
        self.good
    }
}

impl Counted for Pallet {
    fn accepted(&self) -> u32 {
        self.units_per_box
    }
}

fn report<T: Counted>(record: &T) {
    println!("Accepted {}", record.accepted());
}
fn main() {
    report(&Batch { good: 120 } );
    report(&Pallet { boxes: 5, units_per_box: 10 });

}
