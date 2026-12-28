fn main() {
    assert_eq!(yigindi(&[1, 2, 3]), 6);
    assert_eq!(yigindi(&[-5, 5, 10]), 10);
    assert_eq!(yigindi(&[]), 0);
}

fn yigindi(nums: &[i32]) -> i32 {
    let mut yigindi = 0;

    for i in nums {
        yigindi += i;
    }

    yigindi
}
