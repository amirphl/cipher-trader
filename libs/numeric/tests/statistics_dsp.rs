use cipher_numeric::{VarianceKind, fir_filter, mean, rolling_sum, variance};

#[test]
fn statistics_compute_mean_and_population_sample_variance() {
    let values = [1.0, 2.0, 3.0];
    assert_eq!(mean(&values).unwrap(), 2.0);
    assert_eq!(
        variance(&values, VarianceKind::Population).unwrap(),
        2.0 / 3.0
    );
    assert_eq!(variance(&values, VarianceKind::Sample).unwrap(), 1.0);
    assert!(mean(&[]).is_err());
    assert!(variance(&[1.0], VarianceKind::Sample).is_err());
    assert!(mean(&[1.0, f64::INFINITY]).is_err());
}

#[test]
fn dsp_produces_reference_rolling_sum_and_fir_output() {
    let input = [1.0, 2.0, 3.0, 4.0];
    assert_eq!(rolling_sum(&input, 3).unwrap(), vec![6.0, 9.0]);
    assert_eq!(
        fir_filter(&input, &[1.0, 1.0]).unwrap(),
        vec![1.0, 3.0, 5.0, 7.0]
    );
    assert!(rolling_sum(&input, 0).is_err());
    assert!(rolling_sum(&[1.0, f64::NAN], 1).is_err());
    assert!(fir_filter(&input, &[]).is_err());
    assert!(fir_filter(&input, &[f64::INFINITY]).is_err());
}
