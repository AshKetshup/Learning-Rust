use std::io;

fn fahrenheit_to_celsius(fahrenheit: f32) -> f32 {
    (fahrenheit - 32.0) / 1.8
}

fn celsius_to_fahrenheit(celsius: f32) -> f32 {
    (celsius * 1.8) + 32.0
}

fn main() {
    println!("Welcome, input the temperature followed by the curresponding unit (ex. 32C)");

    let mut string_input = String::new();
    io::stdin()
        .read_line(&mut string_input)
        .expect("Failed to read string input.");

    let sanitized_string: &str = string_input.trim();
    let mode: char = sanitized_string.chars().last().unwrap();

    let temperature: f32 = sanitized_string[0..(sanitized_string.len() - 1)]
        .parse()
        .expect("Failed parsing Temperature.");

    match mode {
        'C' => println!(
            "{sanitized_string} -> {}F",
            celsius_to_fahrenheit(temperature)
        ),
        'F' => println!(
            "{sanitized_string} -> {}C",
            fahrenheit_to_celsius(temperature)
        ),
        _ => println!("Temperature given not known!"),
    };
}
