fn main() {
    let server = (101, "localhost", 8080, true);

    println!("Server ID: {}", server.0);
    println!("Server host: {}", server.1);
    println!("Server port: {}", server.2);
    println!("Server is running: {}", server.3);
}
