fn main() {
    // Fixed flags simulate failed connections and downloads.
    let mut attempts = 0;
    let max_attempts = 3;
    let server_connected = false;
    while attempts < max_attempts && !server_connected {
        attempts += 1;
        println!("Connection attempt: {attempts}");
    }
    if !server_connected {
        println!("Connection failed");
    }

    let mut retries = 0;
    let max_retries = 5;
    let download_successful = false;
    while retries < max_retries && !download_successful {
        retries += 1;
        println!("Download attempt: {retries}");
    }
    if !download_successful {
        println!("Download failed");
    }

    let mut processed_requests = 0;
    let max_requests = 4;
    let server_online = true;
    while server_online && processed_requests < max_requests {
        processed_requests += 1;
        println!("Request processed: {processed_requests}");
    }
    println!("Processing completed");
}
