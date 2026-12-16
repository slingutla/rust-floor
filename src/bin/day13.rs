macro_rules! preview {
    ($order:expr, $qty:expr) => {
        println!("{} | accepted {}", $order, $qty)
    };
}
fn main() {
    preview!("WO-42", 50);
    preview!("WO-42", 70);
}
