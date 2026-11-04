//! Prints the screen data of one chart as JSON (what the app shows).
//! Usage: cargo run -p jhora-engine --example show -- <ephe folder> <chart.jhd>

use jhora_engine::chart::{Settings, calculate};
use jhora_engine::ephemeris::Ephemeris;
use jhora_engine::screens;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let ephemeris = Ephemeris::new(&args[0]).expect("the ephemeris folder");
    let birth = jhd::parse(&std::fs::read_to_string(&args[1]).expect("the chart file")).expect("a valid chart file");
    let chart = calculate(&ephemeris, &birth, &Settings::default()).expect("the chart");
    let data = screens::build(&ephemeris, &chart).expect("the screens");
    println!("{}", serde_json::to_string_pretty(&data).expect("JSON"));
}
