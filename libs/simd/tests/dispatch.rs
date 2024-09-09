use cipher_simd::{DispatchPolicy, scalar_dot, scalar_sum, selected_sum};

#[test]
fn scalar_references_and_cached_policy_are_deterministic() {
    let values = [1.0, 2.0, 3.0];
    assert_eq!(scalar_sum(&values), 6.0);
    assert_eq!(scalar_dot(&values, &values), 14.0);
    assert_eq!(scalar_dot(&values, &[2.0]), 2.0);
    let first = DispatchPolicy::create(true);
    let second = DispatchPolicy::create(true);
    assert_eq!(first.features(), second.features());
    assert!(first.forced_scalar());
    assert_eq!(selected_sum(&values, &first), 6.0);
}
