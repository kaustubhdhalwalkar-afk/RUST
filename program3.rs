
fn main() {
    let a: i32 = 20;
    let b: i32 = 6;

    println!("Addition: {}", a + b);
    println!("Subtraction: {}", a - b);
    println!("Multiplication: {}", a * b);
    println!("Division: {}", a / b);
    println!("Remainder: {}", a % b);

    println!("Equal: {}", a == b);
    println!("Greater: {}", a > b);

    println!("Logical AND: {}", true && false);

    let converted: f64 = a as f64;
    println!("Converted Value: {}", converted);

    let text = "150";
    let parsed: i32 = text.parse().unwrap();

    println!("Parsed Value: {}", parsed);
}
