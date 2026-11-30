use std::{env, process};

#[derive(Debug)]
struct Settings {
    video_file: String,
    subtitles: bool,
    high_definition: bool,
}

fn main() {
    let settings = collect_settings();
    println!("{settings:#?}"); // {:?} 또는 {:#?} 사용
}

fn collect_settings() -> Settings {
    // 1. next()를 부르기 위해 mut 필수!
    let mut args = env::args().skip(1).take(3);

    let video_file = args.next().unwrap_or_else(|| {
        eprintln!("No video file specified");
        process::exit(1);
    });

    let subtitles = args
        .next()
        .map(|s| s.parse().unwrap_or(false))
        .unwrap_or(false);

    let high_definition = args
        .next()
        .map(|s| s.parse().unwrap_or(false))
        .unwrap_or(false);

    // 2. Settings 구조체 반환
    Settings {
        video_file,
        subtitles,
        high_definition,
    }
}
