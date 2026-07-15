fn main() {
    let s1 = String::from("hello"); // s1 OWNS the string
    let s2 = s1; //s1's ownership MOVES to s2

    println!("{}", s1); //UNCOMMENT THIS LINE
}
