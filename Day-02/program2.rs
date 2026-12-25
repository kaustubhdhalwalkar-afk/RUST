
fn main() {
    let age: u32 = 18;
    let temperature: f64 = 36.5;
    let is_student: bool = true;
    let grade: char = 'A';

    let student = ("Alex", 18, 85.5);
    let marks = [80, 85, 90, 95];

    println!("Age: {}", age);
    println!("Temperature: {}", temperature);
    println!("Student: {}", is_student);
    println!("Grade: {}", grade);

    println!("Name: {}", student.0);
    println!("Student Age: {}", student.1);
    println!("Percentage: {}", student.2);

    println!("First Mark: {}", marks[0]);
}
