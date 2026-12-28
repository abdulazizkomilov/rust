// [1, 2, 3, 4, 5]    -> 5
// [5, 78, 9, 11, 12] -> 78

fn main() {
    assert_eq!(eng_kattasi(&[3, 9, 5]), 9);
    assert_eq!(eng_kattasi(&[-5, -2, -9]), -2);
    assert_eq!(eng_kattasi(&[4]), 4);
}

fn eng_kattasi(sonlar: &[i32]) -> i32 {
    let mut eng_katta: i32 = sonlar[0];
    for son in sonlar {
        if &eng_katta < son {
            eng_katta = *son;
        }
    }

    eng_katta
}
