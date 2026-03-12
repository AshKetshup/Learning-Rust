fn main() {
    println!("Hello, world!");

    print_labeled_measurement(5, 'h');
    let x = {
        let y = 6;
        y + 1
    };

    println!("x is: {x}");

    let y = five();
    println!("y is: {y}");

    let z = plus_one(8);
    println!("z is: {z}");
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

fn five() -> i32 {
    5
}

fn plus_one(x: i32) -> i32 {
    x + 1
}
