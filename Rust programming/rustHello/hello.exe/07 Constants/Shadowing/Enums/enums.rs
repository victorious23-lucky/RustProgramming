//enums
// An enum is a type that can be any one of several variants.
enum Color{
    Red,
    Green,
    Blue
}
fn main(){
    enum ipaddress{
        V4(u8,u8,u8,u8),
        V6(String)
    }   
    let home = ipaddress::V4(127,0,0,1);
    let loopback = ipaddress::V6(String::from("::1"));  
}
fn route(ip: ipaddress){
    match ip{
        ipaddress::V4(a,b,c,d) => println!("IPv4: {}.{}.{}.{}", a,b,c,d),
        ipaddress::V6(s) => println!("IPv6: {}", s),
    }
    //using structs with enums
    struct IpAddress{
        kind: ipaddress,
        address: String,
    }
    let home = IpAddress{
        kind: ipaddress::V4(127,0,0,1),
        address: String::from("127.0.0.1"),
    };
    let loopback = IpAddress{
        kind: ipaddress::V6(String::from("::1")),
        address: String::from("::1"),
    };
    //enhanced enums
    enum Message{
        Quit,
        Move{x:i32,y:i32},
        Write(String),
        ChangeColor(i32,i32,i32),
    }
}
//error handling with enums
enum Result<T,E>{
    Ok(T),

    Err(E),
}
fn main(){
    let x: Result<i32,String> = Result::Ok(10);
    let y: Result<i32,String> = Result::Err(String::from("Error"));
    match x{
        Result::Ok(v) => println!("Value: {}", v),
        Result::Err(e) => println!("Error: {}", e),
    }
    match y{
        Result::Ok(v) => println!("Value: {}", v),
        Result::Err(e) => println!("Error: {}", e),
    }
    //divide function that returns a Result
    fn divide(x:i32,y:i32) -> Result<i32,String>{
        if y == 0{
            Result::Err(String::from("Cannot divide by zero"))
        }else{
            Result::Ok(x/y)
        }
    }
    match divide(10,2){
        Result::Ok(v) => println!("Value: {}", v),
        Result::Err(e) => println!("Error: {}", e),
    } 
    //vector of Result
    let results: Vec<Result<i32,String>> = vec![
        Result::Ok(10),
        Result::Err(String::from("Error")),
        Result::Ok(20),
    ];
    //vector of Result with map
    let results: Vec<Result<i32,String>> = vec![
        Result::Ok(10),
        Result::Err(String::from("Error")),
        Result::Ok(20),
    ];  
//return vector of Result with map
    let results: Vec<Result<i32,String>> = vec![
        Result::Ok(10),
        Result::Err(String::from("Error")),
        Result::Ok(20),
    ];  
    let values: Vec<i32> = results.into_iter().filter_map(|r| match r{
        Result::Ok(v) => Some(v),
        Result::Err(_) => None,
    }).collect();
    println!("Values: {:?}", values);
}   
//UTF-8 encoding with enums
enum Encoding{
    Utf8,
    Utf16,
    Utf32,}
//Collections of UTF-8 encoded strings
struct Utf8String{
    encoding: Encoding,
    data: String,
}
//hash maps
    use std::collections::HashMap;

    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    use std::collections::HashMap;

    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    let team_name = String::from("Blue");
    let score = scores.get(&team_name).copied().unwrap_or(0);
