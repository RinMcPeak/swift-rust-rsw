/*
 Entry point of the linked program.

 Weather is declared in Swift (src/weather/Weather.swift). typicalCelsius and
 adviceFor are written in Rust (src/weather/weather.rs) and arrive here through
 the generated glue, so they are called like any other Swift function.
*/

for weather in Weather.allCases {
    let celsius = typicalCelsius(weather)
    let advice = adviceFor(weather)
    print("\(weather): \(celsius)°C. Rust says: \(advice)")
}
