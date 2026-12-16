enum Decision {
    Release,
    Hold,
}
struct Batch {
    qty: u32,
    status: Decision,
}
fn main() {
    let batches = [
        Batch {
            qty: 120,
            status: Decision::Release,
        },
        Batch {
            qty: 5,
            status: Decision::Hold,
        },
    ];
    for b in batches {
        match b.status {
            Decision::Release => println!("Propose {}", b.qty),
            Decision::Hold => println!("Review {}", b.qty),
        }
    }
}
