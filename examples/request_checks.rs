fn main() {
    let server_online = true;
    let maintenance_mode = false;
    let active_connections = 80;
    let max_connections = 100;
    let is_authenticated = true;
    let is_admin = false;

    if server_online && active_connections < max_connections {
        println!("Accepting requests");
    }

    let primary_server_online = true;
    let backup_server_online = false;
    if primary_server_online || backup_server_online {
        println!("Service available");
    } else {
        println!("Service unavailable");
    }

    if !is_authenticated {
        println!("Unauthorized: Please log in");
    } else {
        println!("Authenticated");
    }

    if !maintenance_mode {
        println!("System is operational");
    } else {
        println!("System is under maintenance");
    }

    // In this simulation, is_admin represents an independently verified identity.
    if server_online
        && !maintenance_mode
        && active_connections < max_connections
        && (is_admin || is_authenticated)
    {
        println!("Request accepted");
    } else {
        println!("Request rejected");
    }

    // Short-circuit evaluation skips division when the denominator is zero.
    for denominator in [0, 10, 20, 25] {
        if denominator != 0 && 100 / denominator > 5 {
            println!("Condition satisfied for {denominator}");
        } else {
            println!("Condition not satisfied for {denominator}");
        }
    }
}
