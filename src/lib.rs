use std::fmt::Display;

extern crate serde_json;
extern crate ureq;

#[derive(Default)]
pub struct Weather {
    town: String,
    api_key: String,
    weather: String,
    last_update: String,
    current_temp: f64,
    dew_point: f64,
    co: f64,
    no2: f64,
    o3: f64,
    so2: f64,
    pm10: f64,
    pm2_5: f64,
    defra_index_gb: u64,
    epa_index_us: u64,
    cloud_coverity: u64,
    wind_speed: f64,
    heat_index: f64,
    percip: f64,
    uv_index: f64,
}
impl Display for Weather {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "
====BASIC DATA====
Town: {}
Weather: {}
Last update time: {}
Current temperature (C): {}
Dew point (C): {}
====AIR QUALITY====
CO level: {}
NO2 level: {}
O3 level: {}
SO2 level: {}
PM10 level: {}
PM 2.5 level: {}
DEFRA Index (GB): {}
EPA Index (US): {}
====MISC====
Cloud coverity (%): {}
Wind speed (km/h): {}
Heat index: {}
Percipation (mm): {}
UV Index: {}",
            self.town,
            self.weather,
            self.last_update,
            self.current_temp,
            self.dew_point,
            self.co,
            self.no2,
            self.o3,
            self.so2,
            self.pm10,
            self.pm2_5,
            self.defra_index_gb,
            self.epa_index_us,
            self.cloud_coverity,
            self.wind_speed,
            self.heat_index,
            self.percip,
            self.uv_index
        )
    }
}
impl Weather {
    pub fn new(api_key: String, town: String) -> Weather {
        Weather {
            town,
            api_key,
            ..Weather::default()
        }
    }
    fn parse_json_data(&mut self, json_data: serde_json::Value) {
        self.weather = json_data["current"]["condition"]["text"].to_string();
        self.last_update = json_data["current"]["last_updated"].to_string();
        self.current_temp = json_data["current"]["temp_c"].as_f64().unwrap_or_default();
        self.dew_point = json_data["current"]["dewpoint_c"]
            .as_f64()
            .unwrap_or_default();
        self.co = json_data["current"]["air_quality"]["co"]
            .as_f64()
            .unwrap_or_default();
        self.no2 = json_data["current"]["air_quality"]["no2"]
            .as_f64()
            .unwrap_or_default();
        self.o3 = json_data["current"]["air_quality"]["o3"]
            .as_f64()
            .unwrap_or_default();
        self.so2 = json_data["current"]["air_quality"]["so2"]
            .as_f64()
            .unwrap_or_default();
        self.pm10 = json_data["current"]["air_quality"]["pm10"]
            .as_f64()
            .unwrap_or_default();
        self.pm2_5 = json_data["current"]["air_quality"]["pm2_5"]
            .as_f64()
            .unwrap_or_default();
        self.defra_index_gb = json_data["current"]["air_quality"]["gb-defra-index"]
            .as_u64()
            .unwrap_or_default();
        self.epa_index_us = json_data["current"]["air_quality"]["us-epa-index"]
            .as_u64()
            .unwrap_or_default();
        self.cloud_coverity = json_data["current"]["cloud"].as_u64().unwrap_or_default();
        self.wind_speed = json_data["current"]["wind_kph"]
            .as_f64()
            .unwrap_or_default();
        self.heat_index = json_data["current"]["heatindex_c"]
            .as_f64()
            .unwrap_or_default();
        self.percip = json_data["current"]["precip_mm"]
            .as_f64()
            .unwrap_or_default();
        self.uv_index = json_data["current"]["uv"].as_f64().unwrap_or_default();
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
        self.parse_json_data(data);
    }
}
