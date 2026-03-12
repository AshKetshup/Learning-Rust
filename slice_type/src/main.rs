use std::str::Bytes;

fn main() {
    let s: String = String::from("Here’s a small programming problem");

    first_word_tuple(&s);
    first_word_slice(&s);
}

fn first_word_tuple(s: &String) -> (usize, usize) {
    let bytes = s.as_bytes();

    for (index, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return (0, index);
        }
    }

    (0, s.len())
}

fn first_word_slice(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (index, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[0..index];
        }
    }

    &s[..]
}
