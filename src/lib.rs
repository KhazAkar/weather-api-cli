extern crate serde_json;
extern crate ureq;

#[derive(Default)]
pub struct Weather {
    town: String,
    api_key: String,
    weather: String,
    last_update: String,
    current_temp: f32,
    rose_temp: f32,
    co: f32,
    no2: f32,
    o3: f32,
    so2: f32,
    pm10: f32,
    pm2_5: f32,
    defra_index_gb: u32,
    epa_index_us: u32,
    cloud_coverity: u8,
    wind_speed: f32,
    heat_index: f32,
    percip: f32,
}

impl Weather {
    pub fn new(api_key: String, town: String) -> Weather {
        Weather {
            town,
            api_key,
            ..Weather::default()
        }
    }
    pub fn read_weather_data(&mut self) {
        let url = format!(
            "http://api.weatherapi.com/v1/current.json?key={}&q={}&aqi=yes",
            self.api_key, self.town
        );
        let response = ureq::get(&url).call();
        let data: serde_json::Value = match response {
            Ok(resp) => serde_json::from_reader(resp.into_reader()).unwrap(),
            Err(e) => panic!("Response unavailable, reason: {e}"),
        };
        self.weather = data["current"]["condition"]["text"].to_string();
    }
}
