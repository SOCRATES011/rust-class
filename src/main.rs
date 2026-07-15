fn main() {
    let s = String::from("Hello");
    let len = calculate_length(&s);
    println!("Length: {}", len);
}

fn calculate_length(s: &String) -> usize {
    s.len()
}