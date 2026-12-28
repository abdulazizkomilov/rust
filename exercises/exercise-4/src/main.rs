// fizzbuzz(n: u32): 1 dan n gacha chiqaradi. 3 ga bo'linsa Fizz,
// 5 ga bo'linsa Buzz, ikkalasiga bo'linsa FizzBuzz, aks holda sonning o'zi.

// 1 => 1
// 2 => 2
// 3 => Fizz
// 4 => 4
// 5 => Buzz
// 6 => Fizz
// 8 => 8
// 9 => Fizz
// 10 => Buzz
// 11 => 11
// 12 => Fizz
// 13 => 13
// 14 => 14
// 15 => FizzBuzz

use std::io;

fn main() {
    let n = get_n_fon_user();
    fizzbuzz(n);
}

fn fizzbuzz(num: u32) {
    for i in 1..=num {
        if i % 3 == 0 && i % 5 == 0 {
            println!("{i} => FizzBuzz")
        } else if i % 3 == 0 {
            println!("{i} => Fizz")
        } else if i % 5 == 0 {
            println!("{i} => Buzz")
        } else {
            println!("{i} => {i}")
        }
    }
}

fn get_n_fon_user() -> u32 {
    loop {
        println!("Son kiriting.");

        let mut n = String::new();

        io::stdin().read_line(&mut n).expect("Xatolik yuz berdi");

        match n.trim().parse() {
            Ok(n) => return n,
            Err(_) => println!("Iltimos son kiriting."),
        }
    }
}
