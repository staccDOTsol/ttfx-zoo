pub type EasingFunction = fn(f64) -> f64;

pub fn linear(t: f64) -> f64 {
    t
}

pub fn in_quad(t: f64) -> f64 {
    t * t
}

pub fn out_quad(t: f64) -> f64 {
    t * (2.0 - t)
}

pub fn in_out_quad(t: f64) -> f64 {
    if t < 0.5 {
        2.0 * t * t
    } else {
        -1.0 + (4.0 - 2.0 * t) * t
    }
}

pub fn named(name: &str) -> Option<EasingFunction> {
    match name {
        "linear" => Some(linear),
        "in_quad" => Some(in_quad),
        "out_quad" => Some(out_quad),
        "in_out_quad" => Some(in_out_quad),
        _ => None,
    }
}
