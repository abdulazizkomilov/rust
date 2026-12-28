use std::io;

fn main() {
    let n = get_n_fon_user();
    let yigindi = yigindi_n(n);
    println!("1 dan {n} gacha sonlar yig'indisi: {yigindi} ga teng")
}

fn yigindi_n(n: u32) -> u64 {
    let mut natija: u64 = 0;

    for son in 1..=n {
        natija += u64::from(son);
    }

    natija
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
