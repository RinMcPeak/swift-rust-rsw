/*
 Plain Rust that consumes the Swift-declared Weather enum. The @interop marker
 asks ./build to expose a function to Swift, where the names turn camelCase:
 typicalCelsius(_:) and adviceFor(_:).
*/

use crate::Weather;

// @interop
pub fn typical_celsius(weather: Weather) -> i32 {
    match weather {
        Weather::Sunny => 24,
        Weather::Rainy => 12,
        Weather::Snowy => -6,
    }
}

// @interop
pub fn advice_for(weather: Weather) -> String {
    let advice = match weather {
        Weather::Sunny => "wear sunglasses",
        Weather::Rainy => "bring an umbrella",
        Weather::Snowy => "find your warmest boots",
    };
    format!("{advice} ({weather:?} received from Swift)")
}
