fn main() {
    let readings = [Some(0_u32), None, Some(120),Some(17),Some(0),Some(5),Some(1)];
    for reading in readings {
        match reading {
            Some(qty) => println!("Confirmed {qty}"),
            None => println!("Missing reading"),
        }
    }
}
