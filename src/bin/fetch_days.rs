use std::{
    env, fs,
    ops::RangeInclusive,
    time::{self, Duration, UNIX_EPOCH},
};

fn main() {
    dotenvy::dotenv().unwrap();
    let session_id = env::var("SESSION_ID").expect("need SESSION_ID in env");

    for day_num in available_days() {
        let Some(input) = get_day_input(&session_id, day_num) else {
            eprintln!("failed to download day {}", day_num);
            continue;
        };

        let file_path = format!("input/day{:02}.txt", day_num);
        fs::write(&file_path, input).expect("failed to write file");
    }
}

fn available_days() -> RangeInclusive<u8> {
    let date = time::SystemTime::now();

    // aoc releases at 05:00 UTC the day of
    let puzzle_2026 = UNIX_EPOCH + Duration::from_secs(1796101200);
    let duration_since_release = date.duration_since(puzzle_2026).unwrap();

    let full_days_since = duration_since_release.as_secs() / (60 * 60 * 24);

    1..=(full_days_since as u8 + 1)
}

fn get_day_input(session_id: &str, day: u8) -> Option<String> {
    let client = reqwest::blocking::Client::new();
    client
        .get(format!("https://adventofcode.com/2026/day/{}/input", day))
        .header("Cookie", format!("session={}", session_id))
        .send()
        .and_then(|it| it.text())
        .ok()
}
