fn main() {
    let s1 = String::from("hello"); // s1 OWNS the string
    let s2 = &s1; // Borrow s1. s1 still owns it.

    println!("s1: {}, s2: {}", s1, s2); //UNCOMMENT THIS LINE
}
