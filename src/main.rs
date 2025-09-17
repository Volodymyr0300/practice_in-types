use std::collections::HashMap;

fn main() {    
    
    tuple_examples();
    array_examples();
    struct_examples();
    enum_examples();
    vector_examples();
    hashmap_examples();
}

fn tuple_examples() {
    println!("Tuple Examples:");
    println!("
    Fixed size and types. 
    \nCan hold different types. 
    \nNo methods to add or remove elements.");
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    
    let (x, y, z) = tup;
    println!("x: {}, y: {}, z: {}", x, y, z); // tuple by destructuring
    
    println!("tup.0: {}, tup.1: {}, tup.2: {}", tup.0, tup.1, tup.2); // tuple by index

    for i in [tup.0, tup.1 as i32, tup.2 as i32] {
        println!("i: {}", i);
    } // tuple in loop by converting to array
    
    let t = make_tuple();
    println!("Tuple from function: {:?}", t); // Tuple from function

    let (a, b) = swap(10, 20);
    println!("Swapped: a = {}, b = {}", a, b); // Returning multiple values from a function using a tuple
    
    fn make_tuple() -> (i32, char) {
        (42, 'a')
    }
    
    // Function returning multiple values using a tuple
    fn swap(x: i32, y: i32) -> (i32, i32) {
        (y, x)
    }
}

fn array_examples() {
    println!("\nArray Examples:");
    println!("
    Fixed size and types. 
    \nCan only hold one type. 
    \nNo methods to add or remove elements.");
    let arr: [i32; 3] = [500, 640, 1];
    
    // Accessing array elements by index
    println!("arr[0]: {}, arr[1]: {}, arr[2]: {}", arr[0], arr[1], arr[2]);

    // Iterating over array elements
    for i in arr {
        println!("i: {}", i);
    }

    // Passing array to a function and returning a value
    let sum = sum_array(&arr);
    println!("Sum of array: {}", sum);

    // Swapping two elements in an array (returns a new array)
    let swapped = swap_array(arr, 0, 2);
    println!("Swapped array: {:?}", swapped);

    // Destructuring array (only works for fixed-size arrays)
    let [a, b, c] = arr;
    println!("Destructured: a = {}, b = {}, c = {}", a, b, c);

    fn sum_array(arr: &[i32; 3]) -> i32 {
        arr[0] + arr[1] + arr[2]
    }

    fn swap_array(mut arr: [i32; 3], i: usize, j: usize) -> [i32; 3] {
        arr.swap(i, j);
        arr
    }
}

fn struct_examples() {
    println!("\nStruct Examples:");
    println!("
    Custom data types with named fields. 
    \nCan hold different types. 
    \nNo methods to add or remove fields.");

    // Define a struct
    struct User {
        username: String,
        email: String,
        sign_in_count: u64,
        active: bool,
    }

    // Create an instance of the struct
    let mut user1 = User {
        username: String::from("alice"),
        email: String::from("alice@example.com"),
        sign_in_count: 1,
        active: true,
    };
    
    // Access struct fields
    println!("User1: {}, {}, {}, {}", 
    user1.username, 
    user1.email, 
    user1.sign_in_count, 
    user1.active);
    
    // Modify fields (if mutable)
    user1.username = String::from("alice_updated");
    user1.email = String::from("alice_updated@example.com");
    user1.sign_in_count = 2;
    user1.active = false;

    println!("User1: {}, {}, {}, {}", 
    user1.username, 
    user1.email, 
    user1.sign_in_count, 
    user1.active);

    // Struct update syntax
    let user2 = User {
        username: String::from("bob"),
        ..user1
    };
    println!("User2 Username: {}", user2.username);
    println!("User2 Email: {}", user2.email);
    println!("User2 Sign-in Count: {}", user2.sign_in_count);
    println!("User2 Active: {}", user2.active);

    // Pass struct to a function
    print_user(&user2);

    // Function that takes a struct reference
    fn print_user(user: &User) {
        println!("User: {}, Email: {}", user.username, user.email);
    }



}

fn enum_examples() {
    println!("\nEnum Examples:");
    println!("
    Custom data types with named variants. 
    \nCan hold different types in each variant. 
    \nNo methods to add or remove variants at runtime.");

    // Define an enum
    enum Message {
        Quit,
        Move { x: i32, y: i32 },
        Write(String),
        ChangeColor(i32, i32, i32),
    }

    // Create instances of the enum
    let m1 = Message::Quit;
    let m2 = Message::Move { x: 10, y: 20 };
    let m3 = Message::Write(String::from("hello"));
    let m4 = Message::ChangeColor(255, 0, 0);

    // Match on enum variants
    for msg in [m1, m2, m3, m4] {
        print_message(msg);
    }

    // Function to handle enum variants
    fn print_message(msg: Message) {
        match msg {
            Message::Quit => println!("Quit message"),
            Message::Move { x, y } => println!("Move to ({}, {})", x, y),
            Message::Write(text) => println!("Write: {}", text),
            Message::ChangeColor(r, g, b) => println!("Change color to RGB({}, {}, {})", r, g, b),
        }
    }
}

fn vector_examples() {
    println!("\nVector Examples:");
    println!("
    Dynamic size. 
    \nCan only hold one type. 
    \nMethods to add or remove elements.");

    // Create a new vector
    let mut v: Vec<i32> = Vec::new();
    v.push(10);
    v.push(20);
    v.push(30);

    // Access elements by index
    println!("v[0]: {}", v[0]);

    // Safe access using get
    match v.get(2) {
        Some(value) => println!("v[2]: {}", value),
        None => println!("No value at index 2"),
    }

    // Iterate over elements
    for i in &v {
        println!("i: {}", i);
    }

    // Remove last element
    v.pop();
    println!("After pop: {:?}", v);

    // Remove element at index
    v.remove(0);
    println!("After remove index 0: {:?}", v);

    // Modify elements
    if let Some(first) = v.get_mut(0) {
        *first = 99;
    }
    println!("After modification: {:?}", v);

    // Create a vector with initial values
    let v2 = vec![1, 2, 3, 4];
    println!("v2: {:?}", v2);

    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }
    let row = vec![
        SpreadsheetCell::Int(10),
        SpreadsheetCell::Float(3.14),
        SpreadsheetCell::Text(String::from("hello")),
    ];
    for i in &row {
        match i {
            SpreadsheetCell::Int(value) => println!("Int: {}", value),
            SpreadsheetCell::Float(value) => println!("Float: {}", value),
            SpreadsheetCell::Text(value) => println!("Text: {}", value),
        }
    }
}

fn hashmap_examples() {
    println!("\nHashMap Examples:");
    println!("
    Dynamic size. 
    \nStores key-value pairs. 
    \nMethods to add, remove, and access items.");

    // Create a new HashMap
    let mut scores = HashMap::new();

    // Insert key-value pairs
    scores.insert(String::from("Alice"), 10);
    scores.insert(String::from("Bob"), 20);
    println!("Initial scores: {:?}", scores);

    scores.entry(String::from("Charlie")).or_insert(30);
    let x = scores.entry(String::from("Charlie")).or_insert(30);
    println!("{}", x);
    println!("After inserting Charlie: {:?}", scores);

    // Access a value by key
    if let Some(score) = scores.get("Alice") {
        println!("Alice's score: {}", score);
    }

    // Iterate over key-value pairs
    for (key, value) in &scores {
        println!("{}: {}", key, value);
    }

    // Update a value
    scores.insert(String::from("Alice"), 15);
    println!("Updated Alice's score: {:?}", scores.get("Alice"));

    // Remove a key
    scores.remove("Bob");
    println!("After removing Bob: {:?}", scores);

    // Check if a key exists
    println!("Contains Alice? {}", scores.contains_key("Alice"));
    println!("Contains Bob? {}", scores.contains_key("Bob"));
}