// // fn main() {
// //     // Immutable variables
// //     let name = "Nayan";
// //     let age: u32 = 25;
// //
// //     println!("My name is {} and age is {}", name, age);
// //
// //     // Mutable variable
// //     let mut my_city = "New York";
// //     println!("Original city: {}", my_city);
// //
// //     my_city = "Ahmedabad";
// //     println!("Updated city: {}", my_city);
// //
// //     // Shadowing
// //     let m: u32 = 10;
// //     let m = m + 5;
// //     let m = m * 3;
// //
// //     println!("Value of m: {}", m);
// //
// //     // Basic types
// //     let rust_is_fun: bool = true;
// //     let rating: f32 = 6.9;
// //     let grade: char = 'B';
// //
// //     println!("Rust is fun: {}", rust_is_fun);
// //     println!("My rating is: {}", rating);
// //     println!("My grade is: {}", grade);
// //
// //     // Type inference
// //     let projects = 5;
// //     let temperature = 31;
// //     let price = 99;
// //
// //     println!(
// //         "Projects: {}, Temperature: {}, Price: {}",
// //         projects, temperature, price
// //     );
// //
// //     // Another mutable variable
// //     let mut friend_name = "Riya";
// //     println!("Original name: {}", friend_name);
// //
// //     friend_name = "Shreya";
// //     println!("Updated name: {}", friend_name);
// // }
//
//
//
// // fn main() {
// //       let developer_name = "nayan";
// //       println!("my name is {}", developer_name);
// //       let developer_age: i32 = 25;
// //       println!("my age is {}", developer_age);
// //       let mut projects_completed = 0;
// //
// //       println!("Projects completed initially: {}", projects_completed);
// //
// //       projects_completed = 3;
// //
// //       println!("Projects completed now: {}", projects_completed);
// //       let is_learning_rust: bool = true;
// //       let hours_per_day: f64 = 4.5;
// //       let grade: char = 'a';
// //       let _country = "India";
// //       let x =10;
// //       let x = x + 5;
// //       let x = x * 2;
// //      println!("Learning Rust: {}", is_learning_rust);
// //      println!("Hours per day: {}", hours_per_day);
// //      println!("Grade: {}", grade);
// //      println!("Country: {}", _country);
// //
// //
// //
// //       println!("Final shadowed value: {}", x);
// //
// // }
//
//
// // conditional statements
//
// fn main() {
//       let marks = 82;
//       if marks >= 33
//       {
//             println!("You have passed the exam.");
//       }
//       else
//        {
//             println!("You have failed the exam.");
//       }
// }
// fn main ()   {
//       let name = "Nayan";
//       let age = 25;
//       let country = "India";
//       let language = "Rust";
//       let mut  completed_projects = 6;
//             completed_projects = 7;
//       const days_in_a_week: u32 = 7;
//       let study_hours_per_day: f64 = 4.5;
//       let total_study_hours_per_week = study_hours_per_day * days_in_a_week as f64;
//       let is_learning_rust: bool = true;
//       let character_grade: char = 'A';
//
//
//
//
//       println!("My name is {} and my  age is {}", name, age);
//       println!("I am from {}", country);
//       println!("I am learning {}", language);
//       println!("I have completed {} projects", completed_projects);
//       println!("Total study hours per week: {}", total_study_hours_per_week);
//       println!("Is learning Rust: {}", is_learning_rust);
//       println!("Character grade: {}", character_grade);
//
// }

// fn main() {
//    let age = 25;
//    if age >= 18 {
//       println!("you are eligible to vote");
//    }
// }
//
//

// fn main(){
//       let marks = 22;
//       if marks >= 90 && marks <= 100 {
//             println!("excellent");
//       }
//       else if marks >= 75 && marks <= 89 {
//             println!("very good");
//       }
//       else if marks >= 60 && marks <= 74 {
//             println!("good");
//       }
//       else if marks >= 33 && marks <= 59 {
//             println!("pass");
//       }
//       else {
//             println!("fail");
//
//       }
//       }
//
//
//

//
fn main() {
    let is_logged_in = true;
    let has_permission = false;

    if is_logged_in {
        if has_permission {
            println!("Access granted");
        } else {
            println!("Access denied");
        }
    } else {
        println!("Please log in");
    }
}
