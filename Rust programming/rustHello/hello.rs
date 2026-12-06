fn main() {
    let x = 5;

    let y = {
        let z = 10;
        z + 5
    };

    println!("The value of x is: {}", x);
    println!("The value of y is: {}", y);
}