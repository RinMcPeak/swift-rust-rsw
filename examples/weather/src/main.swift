/*
 Entry point of the example, as a plain Swift file. Weather is declared in the
 Swift half of weather.rsw; the two functions are the Rust half, reached
 through the generated glue.
*/

for weather in Weather.allCases {
    let celsius = typicalCelsius(weather)
    let advice = adviceFor(weather)
    print("\(weather): \(celsius)°C. Rust says: \(advice)")
}
