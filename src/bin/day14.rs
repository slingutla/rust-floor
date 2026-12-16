use std::{sync::mpsc, thread};
fn main() {
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        for count in [50_u32, 70] {
            tx.send(count).unwrap();
        }
    });
    let total: u32 = rx.iter().sum();
    worker.join().unwrap();
    println!("Ready for review {total}");
}
