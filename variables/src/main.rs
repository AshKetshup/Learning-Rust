fn main() {
    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

    let mut x = 5;
    println!("The value of x is: {x}");
    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x in the outter scope is: {x}");

    println!("{THREE_HOURS_IN_SECONDS}");

    let mut spaces = "   ";
    spaces = spaces.len();

    println!("Spaces is: {spaces}");
}
