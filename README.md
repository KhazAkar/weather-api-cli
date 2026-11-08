# Weather API CLI

A simple CLI to get weather data from the Weather API service (https://www.weatherapi.com/).

## Usage

```bash
WEATHER_API_KEY=<your-key> cargo run -- <town>
```

## Example 1

```bash
WEATHER_API_KEY=1234567890 cargo run -- London
```

## Example 2

```bash
WEATHER_API_KEY=1234567890 cargo run -- "Dąbrowa Górnicza"
```

### Output

```
====BASIC DATA====
Town: London
Weather: "Partly cloudy"
Last update time: "2024-11-11 12:00"
Current temperature (C): 11.3
Dew point (C): 3.6
====AIR QUALITY====
CO level: 318.2
NO2 level: 24.42
O3 level: 45
SO2 level: 6.105
PM10 level: 27.935
PM 2.5 level: 13.69
DEFRA Index (GB): 2
EPA Index (US): 1
====MISC====
Cloud coverity (%): 75
Wind speed (km/h): 13
Heat index: 11.3
Percipation (mm): 0
UV Index: 0.9
```

## License

Unless otherwise noted, the original material in this repository is licensed
under the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version (SPDX: `GPL-3.0-or-later`).
See [LICENSE](LICENSE) for the full license text.

Third-party material retains its own copyright notices and license terms.
