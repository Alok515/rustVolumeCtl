use clap::Parser;
use std::process::Command;
use std::{thread, time::Duration};

#[derive(Parser, Debug)]
#[command(name = "volumelock", version, about = "Lock system volume at fixed level")]
struct Args {
    /// Volume percentage (example: 30 means 30%)
    #[arg(short, long)]
    level: u8,

    /// Interval in seconds to reapply volume
    #[arg(short, long, default_value_t = 2)]
    interval: u64,
}

fn set_volume(level: u8) {
    let volume_str = format!("{}%", level);
    let _ = Command::new("pactl")
        .args(&["set-sink-volume", "@DEFAULT_SINK@", &volume_str])
        .output();
}

fn get_current_volume() -> Option<u8> {
    let output = Command::new("pactl")
        .args(&["get-sink-volume", "@DEFAULT_SINK@"])
        .output()
        .ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut max_volume = 0;
    for part in stdout.split_whitespace() {
        if part.ends_with("%") {
            if let Ok(v) = part.trim_end_matches('%').parse::<u8>() {
                if v > max_volume { max_volume = v; }
            }
        }
    }
    Some(max_volume)
}

fn main() {
    let args = Args::parse();
    println!(
        "Volume lock activated: {}% (checking every {}s)",
        args.level, args.interval
    );

    loop {
        if let Some(current) = get_current_volume() {
            if current != args.level {
                println!("Resetting volume from {}% to {}%", current, args.level);
                set_volume(args.level);
            }
        } else {
            println!("Could not read current volume.");
        }
        thread::sleep(Duration::from_secs(args.interval));
    }
}
