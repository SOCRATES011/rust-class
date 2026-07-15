fn main() {
    let s = String::from("rust is fast");
    let slice = &s[5..7];
    
    println!("slice: {}", slice);
}

