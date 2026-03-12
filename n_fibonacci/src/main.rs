use std::io;

fn fibonacci_n(n: u32) -> u32 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci_n(n - 1) + fibonacci_n(n - 2),
    }
}

fn main() {
    println!("Lets calculate the Nth Fibonacci Number: ");

    let mut input_string = String::new();
    io::stdin()
        .read_line(&mut input_string)
        .expect("Failed to read line.");

    let number: u32 = input_string
        .trim()
        .parse()
        .expect("Failed to parse to u32.");

    println!("Fibonacci({number}) = {}", fibonacci_n(number));
}
