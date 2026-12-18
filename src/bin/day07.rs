fn clean(label: &str) -> &str {
    label.trim()
}
fn add_good(count: &mut u32, qty: u32) {
    *count += qty;
}
fn main() {
    let label = String::from(" WO-88 ");
    let mut good = 120;
    add_good(&mut good, 20);
    add_good(&mut good, 20);
    println!("{} | {good}", clean(&label));
}
