//References and Borrowing
//Safe Rust uses references to allow multiple parts of code to access the same data without needing to copy it. 
// This is done through borrowing, which allows a function to use a value without taking ownership of it.
//understanding references and borrowing is crucial for writing efficient and safe Rust code.
//A reference is a pointer to a value, and it allows you to access the value without taking ownership of it.    
//immutable references allow you to read a value without changing it, while mutable references allow you to change a value.
//mutable references are denoted by the &mut keyword, while immutable references are denoted by the & keyword.


fn main(){
    let mut _x: i32 =5;

    let _r: &mut :i32 =&mut _x;

    *_r += 1;

    println!("Value of _x : {}", _x);
}
fn calculate(){
    
}