fn main() {
    let natija = tubmi(7);
    println!("7 - {natija}");
}

fn tubmi(n: u32) -> bool {
    if n < 2 {
        return false;
    }

    for i in 2..n {
        if n % i == 0 {
            return false;
        }
    }

    return true;
}
