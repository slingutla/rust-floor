fn main() {
    let readings = [Some(0_u32), None, Some(120)];
    for reading in readings {
        match reading {
            Some(qty) => println!("Confirmed {qty}"),
            None => println!("Missing reading"),
        }
    }
}
