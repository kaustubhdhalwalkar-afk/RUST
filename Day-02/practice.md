
# DAY 02 - CODING PRACTICE WITH SOLUTIONS

## Question 1: Student Marks Calculator

### Problem
Create a program that stores marks in
five subjects and calculates their total
and average.

### Concepts
- Variables
- Arrays
- Data types
- Arithmetic operators

### Solution

```rust
fn main() {
    let marks = [80, 85, 90, 75, 95];

    let total = marks[0] + marks[1]
        + marks[2] + marks[3] + marks[4];

    let average = total as f64 / 5.0;

    println!("Total Marks: {}", total);
    println!("Average: {}", average);
}
```

---

## Question 2: Electricity Bill Calculator

### Problem
Store electricity units and rate per unit.
Calculate the total bill.

### Concepts
- Variables
- Floating-point types
- Multiplication

### Solution

```rust
fn main() {
    let units: f64 = 250.0;
    let rate: f64 = 6.5;

    let bill = units * rate;

    println!("Units Consumed: {}", units);
    println!("Rate Per Unit: {}", rate);
    println!("Total Bill: {}", bill);
}
```

---

## Question 3: Temperature Converter

### Problem
Convert a temperature from Celsius
to Fahrenheit.

Formula:

F = (C * 9 / 5) + 32

### Concepts
- Floating-point types
- Arithmetic operators
- Type annotations

### Solution

```rust
fn main() {
    let celsius: f64 = 37.0;

    let fahrenheit =
        (celsius * 9.0 / 5.0) + 32.0;

    println!("Celsius: {}", celsius);
    println!("Fahrenheit: {}", fahrenheit);
}
```

---

## Question 4: Sensor Data Processor

### Problem
Store a sensor reading as an integer.
Convert it into a floating-point value
and display it.

### Concepts
- Integer types
- Floating-point types
- Type casting

### Solution

```rust
fn main() {
    let sensor_value: i32 = 250;

    let converted_value: f64 =
        sensor_value as f64 / 10.0;

    println!("Raw Sensor Value: {}", sensor_value);
    println!("Processed Value: {}", converted_value);
}
```

---

## Question 5: Operator Demonstration

### Problem
Take two integer values and demonstrate
arithmetic, comparison and logical operators.

### Concepts
- Arithmetic operators
- Comparison operators
- Logical operators

### Solution

```rust
fn main() {
    let a: i32 = 25;
    let b: i32 = 10;

    println!("Addition: {}", a + b);
    println!("Subtraction: {}", a - b);
    println!("Multiplication: {}", a * b);
    println!("Division: {}", a / b);
    println!("Remainder: {}", a % b);

    println!("a == b: {}", a == b);
    println!("a > b: {}", a > b);
    println!("a < b: {}", a < b);

    let condition1 = a > 10;
    let condition2 = b < 20;

    println!("AND: {}", condition1 && condition2);
    println!("OR: {}", condition1 || condition2);
}

```

---


# PRACTICE SUMMARY

| Question | Topic |
|---|---|
| 1 | Student Marks Calculator |
| 2 | Electricity Bill Calculator |
| 3 | Temperature Converter |
| 4 | Sensor Data Processor |
| 5 | Operator Demonstration |

