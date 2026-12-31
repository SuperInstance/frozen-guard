use frozen_guard::{check, eval, Expr};

#[test]
fn width_limits_are_enforced() {
    let expr = Expr::bit(0);
    assert!(check(&expr, 0, |_| false).is_err());
    assert!(check(&expr, 17, |_| false).is_err());
    assert!(check(&expr, 16, |encoding| encoding & 1 == 1).unwrap().passed);
}

#[test]
fn every_four_bit_function_of_and_or_not_matches_its_table() {
    let expr = Expr::or(
        Expr::and(Expr::bit(0), Expr::negate(Expr::bit(1))),
        Expr::and(Expr::bit(2), Expr::bit(3)),
    );
    let result = check(&expr, 4, |encoding| {
        let b0 = encoding & 1 != 0;
        let b1 = encoding & 2 != 0;
        let b2 = encoding & 4 != 0;
        let b3 = encoding & 8 != 0;
        (b0 && !b1) || (b2 && b3)
    })
    .unwrap();
    assert!(result.passed);
    assert_eq!(result.vectors, 16);
}

#[test]
fn a_bit_index_past_the_encoding_does_not_panic() {
    let expr = Expr::bit(40);
    assert!(!eval(&expr, 0));
    let err = check(&expr, 4, |_| false).unwrap_err();
    assert!(err.contains("bit 40"), "{err}");
}

#[test]
fn counterexample_is_the_first_disagreement() {
    let expr = Expr::bit(0);
    let result = check(&expr, 3, |encoding| encoding & 1 == 1 && encoding != 1).unwrap();
    assert!(!result.passed);
    assert_eq!(result.counterexample, Some(1));
}
