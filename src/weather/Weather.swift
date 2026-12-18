/*
 The enum is owned by Swift. The @interop marker asks ./build to mirror it into
 Rust, where the cases become Weather::Sunny, Weather::Rainy and Weather::Snowy.
*/

// @interop
enum Weather: CaseIterable {
    case sunny
    case rainy
    case snowy
}
