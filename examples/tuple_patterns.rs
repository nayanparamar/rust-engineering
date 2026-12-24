fn main() {
    let mut server = (101, 8080, true);
    let (id, port, online) = server;
    println!("Server {id} on port {port}, online: {online}");

    server.1 = 9090;
    server.2 = false;
    println!("Updated server: {server:?}");

    let (successful, failed) = request_statistics();
    println!("Successful requests: {successful}");
    println!("Failed requests: {failed}");
}

fn request_statistics() -> (i32, i32) {
    (90, 10)
}
