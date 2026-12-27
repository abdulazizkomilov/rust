// fn main() {
//     another_function(4);
// }
//
// fn another_function(x: i32) {
//     println!("The value of x is: {x}");
// }

// fn main() {
//     let y = {
//         let x = 3;
//         x + 1
//     };
//
//     println!("The value of y is: {y}");
// }

// fn five() -> i32 {
//     5
// }
//
// fn main() {
//     let x = five();
//
//     println!("The value of x is: {x}");
// }

// fn main() {
//     let x = 5;
//
//     if x < 7 {
//         println!("x soni 7 dan kichik")
//     } else {
//         println!("x soni 7 dan katta")
//     }
// }

// fn main() {
//     let number = 6;
//
//     if number % 4 == 0 {
//         println!("number is divisible by 4");
//     } else if number % 3 == 0 {
//         println!("number is divisible by 3");
//     } else if number % 2 == 0 {
//         println!("number is divisible by 2");
//     } else {
//         println!("number is not divisible by 4, 3, or 2");
//     }
// }

// fn main() {
//     let condition = true;
//     let number = if condition { 5 } else { 6 };
//
//     println!("The value of number is: {number}");
// }

// fn main() {
//     let mut counter = 0;
//
//     let result = loop {
//         counter += 1;
//
//         if counter == 10 {
//             break counter * 2;
//         }
//     };
//
//     println!("The result is {result}");
// }

// fn main() {
//     let mut count = 0;
//     'counting_up: loop {
//         println!("count = {count}");
//         let mut remaining = 10;
//
//         loop {
//             println!("remaining = {remaining}");
//             if remaining == 9 {
//                 break;
//             }
//             if count == 2 {
//                 break 'counting_up;
//             }
//             remaining -= 1;
//         }
//
//         count += 1;
//     }
//     println!("End count = {count}");
// }

// fn main() {
//     let mut number = 3;
//
//     while number != 0 {
//         println!("{number}!");
//
//         bittaga_kamaytir(&mut number);
//     }
//
//     println!("LIFTOFF!!!");
// }
//
// fn bittaga_kamaytir(x: &mut u32) {
//     *x -= 1
// }

// fn main() {
//     let a = [10, 20, 30, 40, 50];
//
//     for element in a {
//         println!("the value is: {element}");
//     }
// }

// fn main() {
//     for number in (1..4).rev() {
//         println!("{number}!");
//     }
//     println!("LIFTOFF!!!");
// }

// ownership & func

// fn main() {
//     let s1 = String::from("hello");
//
//     let len = calculate_length(&s1);
//
//     println!("The length of '{s1}' is {len}.");
// }
//
// fn calculate_length(s: &String) -> usize {
//     s.len()
// }

// fn main() {
//     let mut s = String::from("hello");
//
//     change(&mut s);
//
//     println!("{s}")
// }
//
// fn change(some_string: &mut String) {
//     some_string.push_str(", world");
// }

// fn main() {
//     let mut s = String::from("hello");
//     let r1 = &s;
//     println!("{r1}");
//     s.push_str("!");
//     println!("{s}");
// }

// fn main() {
//     let mut text = String::from("Abdulaziz");
//
//     salom_qosh(&mut text);
//
//     println!("{text}")
// }
//
// fn salom_qosh(s: &mut String) {
//     s.push_str(", Salom!");
// }

// fn main() {
//     let ism = String::from("Abdulaziz");
//     let xabar = salom_ber(&ism);
//
//     println!("{xabar}");
//     println!("{ism}");
// }
//
// fn salom_ber(ism: &str) -> String {
//     format!("Salom, {ism}!")
// }

// fn main() {
//     let r = yarat();
//     println!("{r}")
// }
//
// fn yarat() -> String {
//     let s = String::from("hello");
//     s
// }

// fn main() {
//     let s = String::from("Rust zo'r til");
//
//     let rust_text = &s[0..5];
//
//     println!("{rust_text}")
// }

// fn main() {
//     let mut s = String::from("hello world");
//
//     let word = first_word(&s);
//
//     s.clear();
//
//     println!("{s}");
//     println!("{word}");
// }
//
// fn first_word(s: &String) -> usize {
//     let bytes = s.as_bytes();
//
//     for (i, &item) in bytes.iter().enumerate() {
//         if item == b' ' {
//             return i;
//         }
//     }
//
//     s.len()
// }

fn main() {
    let a = [1, 2, 3, 4, 5];

    let slice = &a[1..3];

    assert_eq!(slice, &[2, 3]);
}
