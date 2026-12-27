// juftmi(n: i32) -> bool: son juft bo'lsa true.

use std::io;

fn main() {
    loop {
        let son: i32 = sonni_userdan_olish();

        let natija = juftmi(son);

        natijani_chiqar(natija, son);
    }
}

fn natijani_chiqar(natija: bool, son: i32) {
    if natija {
        println!("{son} soni juft.");
    } else {
        println!("{son} soni toq.");
    }
    println!("Dasturni to'xtatish uchun control + C ni birgalikda bosing yoki davom eting!\n")
}

fn sonni_userdan_olish() -> i32 {
    loop {
        println!("Son kiriting.");
        let mut son = String::new();
        io::stdin().read_line(&mut son).expect("O'qib bo'lmadi");
        match son.trim().parse() {
            Ok(son) => return son,
            Err(_) => println!("Bu son emas, qaytadan urinib ko'ring."),
        }
    }
}

fn juftmi(son: i32) -> bool {
    son % 2 == 0
}
