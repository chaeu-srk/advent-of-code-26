mod day1;
mod day2;

fn main() {
    let day = std::env::args().nth(1).expect("no day given");
    let day: i32 = day.parse().unwrap();

    match day {
        1 => day1::main(),
        2 => day2::main(),
        _ => print!("bad day :(\n"),
    }
}
