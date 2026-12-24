fn main() {
    // Immutable variables
    let name = "Nayan";
    let age: u32 = 25;

    println!("My name is {} and age is {}", name, age);

    // Mutable variable
    let mut my_city = "New York";
    println!("Original city: {}", my_city);

    my_city = "Ahmedabad";
    println!("Updated city: {}", my_city);

    // Shadowing
    let m: u32 = 10;
    let m = m + 5;
    let m = m * 3;

    println!("Value of m: {}", m);

    // Basic types
    let rust_is_fun: bool = true;
    let rating: f32 = 6.9;
    let grade: char = 'B';

    println!("Rust is fun: {}", rust_is_fun);
    println!("My rating is: {}", rating);
    println!("My grade is: {}", grade);

    // Type inference
    let projects = 5;
    let temperature = 31;
    let price = 99;

    println!(
        "Projects: {}, Temperature: {}, Price: {}",
        projects, temperature, price
    );

    // Another mutable variable
    let mut friend_name = "Riya";
    println!("Original name: {}", friend_name);

    friend_name = "Shreya";
    println!("Updated name: {}", friend_name);
}
