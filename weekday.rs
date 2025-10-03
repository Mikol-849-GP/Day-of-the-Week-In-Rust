// weekday.rs — Prints today's weekday
use chrono::Local;
fn main() {
    let day = Local::now().format("%A");
    println!("📅 Today is: {}", day);
}
