use std::io;

fn main() {
    run_game()
}

fn get_number_from_user(order: &str) -> i32 {
    loop {
        println!("\nPls enter {order} number.");
        let mut number = String::new();

        io::stdin()
            .read_line(&mut number)
            .expect("Exception pls try again.");

        match number.trim().parse() {
            Ok(number) => return number,
            Err(_) => print!("Pls insert only number.\n\n"),
        }
    }
}

fn print_big_number(num: i32) {
    println!("{num} is big.")
}

fn user_want_to_game_again() -> bool {
    println!("\nDo u want to game again? (1/0)");
    let mut user_desire = String::new();
    io::stdin()
        .read_line(&mut user_desire)
        .expect("Exception pls try again.");

    user_desire.trim() == "1"
}

fn biggest_of_three(a: i32, b: i32, c: i32) -> i32 {
    if a > b && a > c {
        a
    } else if b > c {
        b
    } else {
        c
    }
}

fn run_game() {
    println!("Hi, Let's compare the three numbers!");

    loop {
        let number_one = get_number_from_user("first");
        let number_two = get_number_from_user("second");
        let number_three = get_number_from_user("third");

        print_big_number(biggest_of_three(number_one, number_two, number_three));

        if !user_want_to_game_again() {
            println!("bye");
            break;
        }
    }
}
