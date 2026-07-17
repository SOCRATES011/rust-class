//Structs let you group related data into one custom type.

struct User {
    username: String,
    email: String,
    active: bool,
    age: u32,
}

fn main() {
    let user1 = User {
        username: String::from("Apesin"),
        email: String::from("apesin@example.com"),
        active: true,
        age: 8,
    };
    println!("{} is {} years old, contact email: {}, is active:{}", user1.username, user1.age, user1.email, user1.active);
}
