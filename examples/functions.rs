fn main() {
    start_server();
    check_health();
    for attempt in 1..=3 {
        println!("Attempt {attempt}");
        connect_server();
    }
    check_capacity(80, 100);
    check_capacity(100, 100);
    check_capacity(45, 100);
    stop_server();

    display(10);
    display(20);
    display(30);
    println!("Sum: {}", add(10, 20));
    println!("Sum: {}", add(50, 30));
}

fn start_server() {
    println!("Starting server");
}

fn check_health() {
    println!("Server is healthy");
}

fn connect_server() {
    println!("Connecting to server...");
}

fn check_capacity(active: i32, maximum: i32) {
    if active < maximum {
        println!("Accepting requests");
    } else {
        println!("Server capacity reached");
    }
}

fn stop_server() {
    println!("Server stopped");
}

fn display(number: i32) {
    println!("Number: {number}");
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}
