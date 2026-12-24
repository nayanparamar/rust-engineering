fn main() {
    let mut number = 0;
    loop {
        number += 1;
        println!("Current number: {number}");
        if number == 3 {
            break;
        }
    }
    println!("Done");

    let mut number = 5;
    loop {
        println!("Countdown: {number}");
        if number == 0 {
            break;
        }
        number -= 1;
    }
    println!("Countdown completed");

    let mut num = 2;
    loop {
        if num > 20 {
            break;
        }
        println!("Even: {num}");
        num += 2;
    }

    let mut number = 1;
    while number <= 15 {
        println!("Odd: {number}");
        number += 2;
    }
    println!("Done");
}
