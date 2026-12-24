fn main() {
    let total_servers = 3;
    let max_attempts = 3;

    for server_id in 1..=total_servers {
        println!("Checking server {server_id}");
        for attempt in 1..=max_attempts {
            println!("  Attempt {attempt} for server {server_id}");
        }
        println!("Server {server_id} checks completed");
    }
    println!("All servers checked");

    let mut processed_requests = 0;
    let max_requests = 5;
    let result = loop {
        if processed_requests == max_requests {
            break processed_requests;
        }
        processed_requests += 1;
        println!("Request {processed_requests} processed");
    };
    println!("Total processed requests: {result}");

    // A labeled break stops the entire search on the first simulated success.
    'servers: for server_id in 1..=5 {
        for attempt in 1..=max_attempts {
            println!("Server {server_id} - Attempt {attempt}");
            if server_id == 3 && attempt == 2 {
                println!("Connection successful");
                break 'servers;
            }
        }
    }
    println!("Search completed");
}
