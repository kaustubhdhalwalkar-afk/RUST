
# DAY 02 - COMPLETE TECHNICAL NOTES

# 1. Variables in Rust

A variable is a named storage location
used to hold a value.

Example:

```rust
fn main() {
    let age = 18;
    println!("Age: {}", age);
}
```

# 2. let and mut

Rust variables are immutable by default.

Immutable variable:

```rust
let number = 10;
```

Mutable variable:

```rust
let mut number = 10;
number = 20;
```

The `mut` keyword allows a variable's
value to be changed.

# 3. Constants

Constants use the `const` keyword.

```rust
const PI: f64 = 3.14159;

fn main() {
    println!("PI = {}", PI);
}
```

Important:
- Constants require an explicit type.
- Constants cannot be changed.
- They are evaluated at compile time.

# 4. Variable Shadowing

Shadowing means declaring a new variable
with the same name as an earlier variable.

```rust
fn main() {
    let number = 10;
    let number = number + 5;

    println!("{}", number);
}
```

Shadowing can also change the variable's type.

# 5. Data Types

Rust is a statically typed language.

The compiler determines the type of
each variable during compilation.

## A. Integer Types

| Type | Size |
|---|---|
| i8 | 8-bit signed |
| i16 | 16-bit signed |
| i32 | 32-bit signed |
| i64 | 64-bit signed |
| i128 | 128-bit signed |
| isize | Architecture-dependent |
| u8 | 8-bit unsigned |
| u16 | 16-bit unsigned |
| u32 | 32-bit unsigned |
| u64 | 64-bit unsigned |
| u128 | 128-bit unsigned |
| usize | Architecture-dependent |

Signed integers support negative
and positive values.

Unsigned integers support zero
and positive values.

## B. Floating-Point Types

Rust provides:

- f32
- f64

Example:

```rust
let temperature: f32 = 36.5;
let voltage: f64 = 230.75;
```

## C. Boolean Type

Boolean values are:

- true
- false

Example:

```rust
let is_active: bool = true;
```

## D. Character Type

Rust char represents a Unicode scalar value.

```rust
let grade: char = 'A';
let symbol: char = '₹';
```

# 6. Compound Data Types

## A. Tuple

A tuple groups multiple values
of potentially different types.

```rust
let student = ("Alex", 18, 85.5);
```

Access tuple elements:

```rust
println!("{}", student.0);
println!("{}", student.1);
```

## B. Array

An array stores multiple values
of the same type.

```rust
let marks = [80, 85, 90, 95];

println!("{}", marks[0]);
```

Arrays have a fixed length.

# 7. Type Inference

Rust can determine a variable's type
from the value assigned to it.

```rust
let age = 20;
```

Here, Rust infers the integer type.

# 8. Type Annotations

We can explicitly specify a type.

```rust
let age: u32 = 20;
let price: f64 = 99.50;
```

# 9. Type Conversion and Casting

The `as` keyword performs certain
primitive type conversions.

```rust
fn main() {
    let number: i32 = 100;
    let converted: f64 = number as f64;

    println!("{}", converted);
}
```

Note:
Casting can lose information when
the destination type has a smaller range.

# 10. String Parsing

Parsing converts text into another type.

```rust
fn main() {
    let text = "100";

    let number: i32 = text.parse().unwrap();

    println!("{}", number);
}
```

For real applications, handle parsing
errors instead of relying blindly on unwrap().

# 11. Arithmetic Operators

| Operator | Meaning |
|---|---|
| + | Addition |
| - | Subtraction |
| * | Multiplication |
| / | Division |
| % | Remainder |

Example:

```rust
let a = 20;
let b = 5;

println!("{}", a + b);
println!("{}", a - b);
println!("{}", a * b);
println!("{}", a / b);
println!("{}", a % b);
```

# 12. Comparison Operators

| Operator | Meaning |
|---|---|
| == | Equal |
| != | Not equal |
| > | Greater than |
| < | Less than |
| >= | Greater than or equal |
| <= | Less than or equal |

Comparison expressions return bool.

# 13. Logical Operators

| Operator | Meaning |
|---|---|
| && | Logical AND |
| || | Logical OR |
| ! | Logical NOT |

Example:

```rust
let a = true;
let b = false;

println!("{}", a && b);
println!("{}", a || b);
println!("{}", !a);
```

# 14. Assignment Operators

Examples:

```rust
let mut number = 10;

number += 5;
number -= 2;
number *= 2;
number /= 2;
number %= 3;
```

These operators update a mutable variable.

# 15. Bitwise Operators

| Operator | Meaning |
|---|---|
| & | Bitwise AND |
| | | Bitwise OR |
| ^ | Bitwise XOR |
| ! | Bitwise NOT |
| << | Left shift |
| >> | Right shift |

Bitwise operations work on integer values.

# 16. Operator Precedence

Operator precedence determines
the order in which expressions are evaluated.

Example:

```rust
let result = 10 + 5 * 2;
```

Multiplication is evaluated before addition.

Result: 20.

Parentheses can make the intended
evaluation order explicit.

# 17. Integer Overflow

Integer overflow occurs when an arithmetic
result exceeds the representable range
of the integer type.

Rust's behavior depends on the operation
and build configuration.

Use checked arithmetic when you need
to detect overflow explicitly.

Example:

```rust
let result = 100u8.checked_add(200);
println!("{:?}", result);
```

# 18. Floating-Point Precision

Floating-point numbers cannot represent
every decimal value exactly.

For example:

```rust
let value = 0.1_f64 + 0.2_f64;
println!("{}", value);
```

Do not rely on direct equality comparisons
for many floating-point calculations.

# DAY 02 SUMMARY

Today we studied:

- Variables
- Mutability
- Constants
- Shadowing
- Scalar and compound types
- Type inference
- Type conversion
- Operators
- Overflow
- Floating-point precision
