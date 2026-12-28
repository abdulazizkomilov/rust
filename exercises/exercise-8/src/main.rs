fn main() {
    let mut a = [1, 2, 3];
    ikkilantir(&mut a);
    assert_eq!(a, [2, 4, 6]);
}

fn ikkilantir(sonlar: &mut [i32]) {
    for i in sonlar {
        *i *= 2;
    }
}
