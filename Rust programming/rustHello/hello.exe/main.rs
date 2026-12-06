//compound Data Type
//arrrays,tuples,slices,strings
//arrys

fn main(){
    let numbers: [i32; 5] = [1, 2, 3, 4, 5];
    println!("The values in the array are: {:?}", numbers);
    let mix=[1, 2.5, 'A', true];
    println!("The values in the mixed array are: {:?}", mix);

    let fruits: [&str; 3] = ["Apple", "Banana", "Orange"];
    println!("The fruits in the array are: {:?}", fruits);

    //tuples
    let person = ("Alice", 30, true);
    println!("The person is: {:?}", person);
    let my_mixed_tuple = (42, "Hello", 3.14, false);
    println!("The mixed tuple is: {:?}", my_mixed_tuple);

    //slices
    let numbers_slice: &[i32] = &numbers[1..4];
    println!("The values in the slice are: {:?}", numbers_slice);
    let fruits_slice: &[&str] = &fruits[0..2];
    println!("The fruits in the slice are: {:?}", fruits_slice);
    let books: [&str; 4] = ["Book A", "Book B", "Book C", "Book D"];
    let books_slice: &[&str] = &books[1..3];
    println!("The books in the slice are: {:?}", books_slice);
    //strings vs string slices
    //strings [growable,mutable,owned string type]

    let my_string: String = String::from("Hello, World!");
    let my_string_slice: &str = &my_string;
    println!("The string is: {:?}", my_string);
    println!("The string slice is: {:?}", my_string_slice);
    let stone_cold: String = String::from("Stone Cold");
    println!("The stone cold string is: {:?}", stone_cold);
    let stone_cold_slice: &str = &stone_cold;
    println!("The stone cold string slice is: {:?}", stone_cold_slice);
    //B-strings
    let my_bstring: String = String::from("Hello, B-String!");
    let my_bstring_slice: &str = &my_bstring;
    println!("The B-string is: {:?}", my_bstring);
    println!("The B-string slice is: {:?}", my_bstring_slice);

}

fn print(){
    println!("This is a print function.");
}