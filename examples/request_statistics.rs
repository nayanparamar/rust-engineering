fn main() {
    let total_requests = 10;
    let invalid_request = 5;
    let mut successful_requests = 0;
    let mut rejected_requests = 0;

    for request_id in 1..=total_requests {
        if request_id == invalid_request {
            println!("Request {request_id} is invalid");
            rejected_requests += 1;
            continue;
        }
        println!("Request {request_id} processed");
        successful_requests += 1;
    }

    assert_eq!(successful_requests + rejected_requests, total_requests);
    println!("Total requests: {total_requests}");
    println!("Successful requests: {successful_requests}");
    println!("Rejected requests: {rejected_requests}");
    println!("Batch processing completed");
}
