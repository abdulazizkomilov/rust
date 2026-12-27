use std::io;

fn main() {
    let array = [1, 2, 3, 4, 5];

    println!("input the array of number index!");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    let element = array[index];
    println!("the number is {element}");
}
