//! Allocation-free interpolation helpers for normalized animation progress.

/// Clamp normalized progress to [0, 1]. A NaN is treated as the start.
pub fn progress(value: f32) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}

/// Linearly interpolate using clamped normalized progress.
pub fn lerp(start: f32, end: f32, t: f32) -> f32 {
    let t = progress(t);
    start * (1.0 - t) + end * t
}

/// Smoothly interpolate from zero to one, with zero slope at both ends.
pub fn smoothstep(t: f32) -> f32 {
    let t = progress(t);
    t * t * (3.0 - 2.0 * t)
}

/// Quadratic ease-in on normalized progress.
pub fn ease_in(t: f32) -> f32 {
    let t = progress(t);
    t * t
}

/// Quadratic ease-out on normalized progress.
pub fn ease_out(t: f32) -> f32 {
    let t = progress(t);
    t * (2.0 - t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_is_clamped_and_nan_starts_at_zero() {
        assert_eq!(progress(-1.0), 0.0);
        assert_eq!(progress(f32::INFINITY), 1.0);
        assert_eq!(progress(f32::NAN), 0.0);
        assert_eq!(lerp(2.0, 6.0, 0.5), 4.0);
        assert_eq!(lerp(2.0, 6.0, 2.0), 6.0);
    }

    #[test]
    fn curves_have_expected_endpoints_and_midpoints() {
        for curve in [smoothstep as fn(f32) -> f32, ease_in, ease_out] {
            assert_eq!(curve(-1.0), 0.0);
            assert_eq!(curve(2.0), 1.0);
        }
        assert_eq!(smoothstep(0.5), 0.5);
        assert_eq!(ease_in(0.5), 0.25);
        assert_eq!(ease_out(0.5), 0.75);
    }
}
