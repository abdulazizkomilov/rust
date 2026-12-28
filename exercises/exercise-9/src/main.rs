fn main() {
    assert_eq!(unlilar_soni("salom dunyo"), 4);
    assert_eq!(unlilar_soni("rust"), 1);
    assert_eq!(unlilar_soni("brr"), 0);
}

fn unlilar_soni(s: &str) -> usize {
    let unli_harflar = ['a', 'e', 'i', 'o', 'u'];
    let mut unli_harflar_soni = 0;

    for c in s.chars() {
        if unli_harflar.contains(&c) {
            unli_harflar_soni += 1
        }
    }

    unli_harflar_soni
}
