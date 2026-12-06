//shadowing
fn main(){
    let x = 5;
    println!("x: {}", x);
    let x = x+1;
    println!("x: {}", x);
}
//this is an example of shadowing in Rust. Shadowing allows you to declare a new variable with the same name as a previous variable, effectively "shadowing" the previous variable. This can be useful for reusing variable names in different scopes or for transforming values without needing to create new variable names.
//loops
fn main(){
    let mut x = 0;
    loop{
        x += 1;
        if x == 10{
            break;
        }
    }
    println!("x: {}", x);
}
//if else
fn main(){
    let x = 5;
    if x < 10{
        println!("x is less than 10");
    }else{
        println!("x is greater than or equal to 10");
    }
}
//for loop
fn main(){
    for x in 0..10{
        println!("x: {}", x);
    }
}
//while loop
fn main(){
    let mut x = 0;
    while x < 10{
        println!("x: {}", x);
        x += 1;
    }
}
//if else if else
fn main(){
    let x = 5;
    if x < 10{
        println!("x is less than 10");
    }else if x == 10{
        println!("x is equal to 10");
    }else{
        println!("x is greater than 10");
    }
}
fn main(){
    let x = 5;
    match x{
        1 => println!("x is 1"),
        2 => println!("x is 2"),
        3 => println!("x is 3"),
        _ => println!("x is something else"),
    }
}
//match with ranges
fn main(){  
    let x = 5;
    match x{
        1..=5 => println!("x is between 1 and 5"),
        6..=10 => println!("x is between 6 and 10"),
        _ => println!("x is something else"),
    }
}
//structs
struct Person{
    name: String,
    age: u32,
}
struct Book{
    title: String,
    author: String,
    pages: u32,
}
//struct with methods
struct Rectangle{
    width: u32,
    height: u32,
}   