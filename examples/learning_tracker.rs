fn main() {
    const DAYS_IN_A_WEEK: u32 = 7;
    let name = "Nayan";
    let age = 25;
    let country = "India";
    let language = "Rust";
    let mut completed_projects = 6;
    println!("Initial projects: {completed_projects}");
    completed_projects += 1;
    let completed_projects = completed_projects.to_string();

    let study_hours_per_day: f64 = 4.5;
    let weekly_hours = study_hours_per_day * f64::from(DAYS_IN_A_WEEK);
    let is_learning_rust = true;
    let grade = 'A';

    println!("{name}, age {age}, from {country}");
    println!("Learning {language}: {is_learning_rust}");
    println!("Completed projects: {completed_projects}");
    println!("Hours per day: {study_hours_per_day}");
    println!("Hours per week: {weekly_hours}");
    println!("Grade: {grade}");
}
