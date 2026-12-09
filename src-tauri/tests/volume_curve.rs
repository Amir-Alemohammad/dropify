use dropify_lib::player::VolumeCurve;

const EPSILON: f32 = 1e-6;

#[test]
fn silence_at_zero() {
    assert!(VolumeCurve::amplitude(0.0).abs() < EPSILON);
}

#[test]
fn full_amplitude_at_one_hundred() {
    assert!((VolumeCurve::amplitude(100.0) - 1.0).abs() < EPSILON);
}

#[test]
fn half_way_is_the_logarithmic_point() {
    let expected = (10f32.powf(1.0) - 1.0) / 99.0;
    assert!((VolumeCurve::amplitude(50.0) - expected).abs() < EPSILON);
}

#[test]
fn rises_monotonically() {
    let amplitudes: Vec<f32> = (0..=100)
        .map(|level| VolumeCurve::amplitude(level as f32))
        .collect();
    assert!(amplitudes.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn levels_outside_the_range_are_clamped() {
    assert!(VolumeCurve::amplitude(-5.0).abs() < EPSILON);
    assert!((VolumeCurve::amplitude(150.0) - 1.0).abs() < EPSILON);
}

#[test]
fn a_level_that_is_not_a_number_is_silent() {
    assert_eq!(VolumeCurve::amplitude(f32::NAN), 0.0);
}
