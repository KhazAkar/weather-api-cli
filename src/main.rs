use std::env;
use weather_api_cli::Weather;
fn main() {
    let mut args = env::args();
    args.next();
    let town = match args.next() {
        Some(arg) => arg,
        None => panic!("No town provided"),
    };
    let key = env::var("WEATHER_API_KEY").unwrap_or_default();
    let weather = Weather::new(key, town);
    // println!("{}", response["location"]);
}
