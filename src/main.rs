
use std::collections::HashMap;
use std::thread;
use std::time::Duration;

// ==================== VARIABLES ====================

const MAX_USERS: usize = 100;

fn variables() {
    let x = 10;
    let mut y = 20;
    y += 5;

    let name: &str = "Rust";
    let pi: f64 = 3.14159;
    let active: bool = true;

    let shadow = 10;
    let shadow = shadow + 5;

    println!("{x}, {y}, {name}, {pi}, {active}, {shadow}");
    println!("Max users: {MAX_USERS}");
}

// ==================== TYPES ====================

fn types() {
    let integer: i32 = -42;
    let unsigned: u32 = 42;
    let float: f64 = 3.14;
    let character: char = 'R';
    let boolean: bool = true;

    let converted = integer as f64;

    let tuple: (i32, f64, char) = (10, 3.5, 'A');
    let (a, b, c) = tuple;

    let array: [i32; 4] = [1, 2, 3, 4];
    let repeated = [0; 5];

    println!("{a}, {b}, {c}");
    println!("{:?}", array);
    println!("{:?}", repeated);
    println!("{converted}, {unsigned}, {float}, {character}, {boolean}");
}

// ==================== STRINGS ====================

fn strings() {
    let string_slice: &str = "Hello";
    let mut string = String::from("World");

    string.push('!');
    string.push_str(" Rust");

    let combined = format!("{string_slice} {string}");

    let length = string.len();
    let slice = &string[0..5];

    println!("{combined}, length: {length}, slice: {slice}");
}

// ==================== COLLECTIONS ====================

fn collections() {
    let mut numbers = vec![1, 2, 3];

    numbers.push(4);
    numbers.pop();

    for number in &numbers {
        println!("{number}");
    }

    let mut users = HashMap::new();

    users.insert("Alice", 25);
    users.insert("Bob", 30);

    let age = users.get("Alice");

    println!("{:?}", age);
    println!("{:?}", numbers);
    println!("{:?}", users);
}

// ==================== CONTROL FLOW ====================

fn control_flow() {
    let number = 10;

    if number > 5 {
        println!("Greater than 5");
    } else {
        println!("5 or less");
    }

    let result = if number % 2 == 0 { "even" } else { "odd" };
    println!("{result}");

    for i in 0..5 {
        println!("for: {i}");
    }

    let mut counter = 0;

    while counter < 3 {
        println!("while: {counter}");
        counter += 1;
    }

    loop {
        if counter >= 5 {
            break;
        }
        counter += 1;
    }
}

// ==================== FUNCTIONS & CLOSURES ====================

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn functions() {
    let result = add(10, 20);

    let multiply = |a: i32, b: i32| a * b;
    let product = multiply(4, 5);

    println!("{result}, {product}");
}

// ==================== OWNERSHIP & BORROWING ====================

fn ownership() {
    let original = String::from("Hello");

    let moved = original;
    // original is no longer usable here

    println!("{moved}");

    let borrowed = String::from("Rust");

    print_length(&borrowed);

    let mut mutable = String::from("Hello");
    change_string(&mut mutable);

    println!("{mutable}");
}

fn print_length(value: &String) {
    println!("Length: {}", value.len());
}

fn change_string(value: &mut String) {
    value.push_str(" World");
}

// ==================== STRUCTS ====================

struct User {
    username: String,
    age: u32,
    active: bool,
}

impl User {
    fn new(username: String, age: u32) -> Self {
        Self {
            username,
            age,
            active: true,
        }
    }

    fn introduce(&self) {
        println!("{} is {} years old", self.username, self.age);
    }

    fn deactivate(&mut self) {
        self.active = false;
    }
}

fn structs() {
    let mut user = User::new(String::from("Alice"), 25);

    user.introduce();
    user.deactivate();

    println!("Active: {}", user.active);
}

// ==================== ENUMS & MATCH ====================

enum Direction {
    Up,
    Down,
    Left,
    Right,
}

enum Message {
    Text(String),
    Number(i32),
    Quit,
}

fn enums() {
    let direction = Direction::Up;

    match direction {
        Direction::Up => println!("Up"),
        Direction::Down => println!("Down"),
        Direction::Left => println!("Left"),
        Direction::Right => println!("Right"),
    }

    let message = Message::Text(String::from("Hello"));

    match message {
        Message::Text(text) => println!("{text}"),
        Message::Number(number) => println!("{number}"),
        Message::Quit => println!("Quit"),
    }
}

// ==================== OPTION & RESULT ====================

fn find_user(id: u32) -> Option<String> {
    if id == 1 {
        Some(String::from("Alice"))
    } else {
        None
    }
}

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Division by zero"))
    } else {
        Ok(a / b)
    }
}

fn option_result() {
    match find_user(1) {
        Some(name) => println!("Found: {name}"),
        None => println!("Not found"),
    }

    let user = find_user(2).unwrap_or(String::from("Guest"));
    println!("{user}");

    match divide(10.0, 2.0) {
        Ok(value) => println!("Result: {value}"),
        Err(error) => println!("Error: {error}"),
    }

    let result = divide(10.0, 0.0);

    if let Err(error) = result {
        println!("{error}");
    }
}

// ==================== GENERICS ====================

fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut largest = items[0];

    for &item in items {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn generics() {
    let numbers = [10, 50, 30, 20];
    let chars = ['a', 'z', 'b'];

    println!("{}", largest(&numbers));
    println!("{}", largest(&chars));
}

// ==================== TRAITS ====================

trait Greet {
    fn greet(&self);
}

struct Person {
    name: String,
}

impl Greet for Person {
    fn greet(&self) {
        println!("Hello, I'm {}", self.name);
    }
}

fn traits() {
    let person = Person {
        name: String::from("Alice"),
    };

    person.greet();
}

// ==================== LIFETIMES ====================

fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() {
        a
    } else {
        b
    }
}

fn lifetimes() {
    let first = "Rust";
    let second = "Programming";

    println!("{}", longest(first, second));
}

// ==================== ITERATORS ====================

fn iterators() {
    let numbers = vec![1, 2, 3, 4, 5];

    let doubled: Vec<i32> = numbers
        .iter()
        .map(|x| x * 2)
        .collect();

    let filtered: Vec<i32> = numbers
        .iter()
        .filter(|&&x| x > 2)
        .copied()
        .collect();

    let sum: i32 = numbers.iter().sum();

    println!("{:?}", doubled);
    println!("{:?}", filtered);
    println!("Sum: {sum}");
}

// ==================== SMART POINTERS ====================

fn smart_pointers() {
    let boxed = Box::new(42);
    println!("Box: {boxed}");

    let shared = std::rc::Rc::new(String::from("Shared"));

    let first = std::rc::Rc::clone(&shared);
    let second = std::rc::Rc::clone(&shared);

    println!("{first}, {second}");
    println!("References: {}", std::rc::Rc::strong_count(&shared));
}

// ==================== THREADS ====================

fn concurrency() {
    let handle = thread::spawn(|| {
        for i in 0..3 {
            println!("Thread: {i}");
            thread::sleep(Duration::from_millis(100));
        }
    });

    for i in 0..3 {
        println!("Main: {i}");
    }

    handle.join().unwrap();
}

// ==================== MAIN ====================

fn main() {
    variables();
    types();
    strings();
    collections();
    control_flow();
    functions();
    ownership();
    structs();
    enums();
    option_result();
    generics();
    traits();
    lifetimes();
    iterators();
    smart_pointers();
    concurrency();
}
