fn main() {
    let mut s1 = String::from("hello"); // owner can change
    let s2 = &mut s1; // only 1 mutable borrow is allowed at a time
    s2.push_str(", world! from Socrates");
    println!("{}", s1); //UNCOMMENT THIS LINE
}
