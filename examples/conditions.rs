fn main() {
    let age = 20;
    if age >= 18 {
        println!("Eligible to vote");
    } else {
        println!("Too young to vote");
    }

    let temperature = 35;
    let weather = if temperature > 30 { "Hot" } else { "Moderate" };
    println!("Weather: {weather}");

    let marks = 82;
    let grade = if marks >= 90 {
        "A+"
    } else if marks >= 75 {
        "A"
    } else if marks >= 60 {
        "B"
    } else if marks >= 33 {
        "C"
    } else {
        "F"
    };
    println!("Your grade is: {grade}");

    let correct_pin = false;
    let balance = 5000;
    let withdraw_amount = 20000;
    if correct_pin {
        if balance >= withdraw_amount {
            println!("Withdrawal successful");
        } else {
            println!("Insufficient balance");
        }
    } else {
        println!("Incorrect PIN");
    }
}
