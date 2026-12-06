//Ownership
//This file contains all the code related to ownership in Rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1; // s1 is moved to s2
    // println!("{}", s1); // This would cause a compile-time error
    println!("{}", s2);
}
fn calculate_length(s: &String) -> usize {
    s.len()
}
