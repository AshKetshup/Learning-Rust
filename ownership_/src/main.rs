fn main() {
    // {
    //     let s = "hello";
    // }

    // let x = String::from(s);

    let mut s = String::from("hello");
    s.push_str(", world!");

    println!("{s}");

    // Variables and Data Interaction with Move
    // Integers
    let x = 5; // Bind value 5 to x
    let y = x; // Make a copy of x and bind it to y

    // Strings
    let s1 = String::from("hello"); // Saves pointer of "hello", length and capacity to s1
    let s2 = s1; // Copies pointer of "hello", length and capacity to s2 and invalidates s1 pointer, length and capacity (also knowned as a **move**)

    // println!("{s1}, world!"); <- is invalid
    println!("{s2}, world!");

    // Scope and Assignment
    let mut s = String::from("hello");
    s = String::from("ahoy");

    println!("{s}, world!");
}
