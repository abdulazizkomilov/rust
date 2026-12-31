fn main() {
    assert_eq!(oxirgi_soz("salom dunyo"), "dunyo");
    assert_eq!(oxirgi_soz("rust"), "rust");
    assert_eq!(oxirgi_soz("hello_world"), "hello_world");
    assert_eq!(oxirgi_soz("hello world salom"), "salom");
}

fn oxirgi_soz(s: &str) -> &str {
    let bytes = s.as_bytes();

    let mut oxirigisi = s;

    for (i, item) in bytes.iter().enumerate() {
        if *item == b' ' {
            oxirigisi = &s[i + 1..];
        }
    }

    oxirigisi
}
