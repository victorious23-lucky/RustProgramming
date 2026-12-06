//Functions
//This file contains all the functions used in the program
//any  function /variables should be written in snake case
//snake case is a naming convention in which each word is separated by an underscore (_) and all letters are lowercase. For example, "my_function" is written in snake case.
fn add(a: i32, b: i32) -> i32 {
    a + b
}
fn hello_world() {
    println!("Hello, World!");
}
fn tell_joke() {
    println!("Why did the scarecrow win an award? Because he was outstanding in his field!");
}
fn tell_story() {
    println!("Once upon a time, in a land far, far away, there lived a brave knight who fought dragons and saved princesses.");
}
fn tell_fact() {
    println!("Did you know that honey never spoils? Archaeologists have found pots of honey in ancient Egyptian tombs that are over 3,000 years old and still perfectly edible.");
}
fn tell_height() {
    println!("The height of Mount Everest is 29,029 feet (8,848 meters) above sea level.");
}
fn human_id(name: &str, age: u32, height: f32) {
    println!("The average human has 206 bones in their body.");
}
//Expressions and Statements
//expressions are pieces of code that evaluate to a value,
//  while statements are pieces of code that perform an action but do not return a value. 
// In Rust, expressions can be used in many places where statements are expected, but not vice versa. 
// For example, the following code contains both an expression and a statement:
fn main() {
    let x = 5; // statement
    let y = {
        let z = 10; // statement
        z + 5 // expression
    };
    println!("The value of x is: {}", x);
    println!("The value of y is: {}", y);
}
//statements do not return a value, while expressions do. In Rust, 
// statements are typically used to perform actions, such as declaring variables or calling functions, 
// while expressions are used to compute values. For example, the following code contains both a statement and an expression:
fn main() {
    let x = 5; // statement
    let y = {
        let z = 10; // statement
        z + 5 // expression
    };
    println!("The value of x is: {}", x);
    println!("The value of y is: {}", y);
}
const MAX_POINTS: u32 = 100_000;
let x: i32 = 5; // statement
let y = {
    let z = 10; // statement
    z + 5 // expression
};

// bmi = weight / (height * height);
fn calculate_bmi(weight: f32, height: f32) -> f32 {
    weight / (height * height)
}

