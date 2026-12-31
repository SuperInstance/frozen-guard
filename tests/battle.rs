use frozen_guard::{bit_named, check, eval, pack_named, Expr};

fn play_allow() -> Expr {
    // bit0 request, bit1 fix_ok, bit2 depth_ok, bit3 fault
    Expr::and(
        Expr::and(Expr::bit(0), Expr::bit(1)),
        Expr::and(Expr::bit(2), Expr::negate(Expr::bit(3))),
    )
}

#[test]
fn width_limits_are_enforced() {
    let expr = Expr::bit(0);
    assert!(check(&expr, 0, |_| false).is_err());
    assert!(check(&expr, 17, |_| false).is_err());
    assert!(
        check(&expr, 16, |encoding| encoding & 1 == 1)
            .unwrap()
            .passed
    );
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

#[test]
fn pack_named_play_values_are_0b0111_and_allow() {
    let names = ["request", "fix_ok", "depth_ok", "fault"];
    let encoding = pack_named(&names, &[true, true, true, false]).unwrap();
    assert_eq!(encoding, 0b0111);
    assert!(eval(&play_allow(), encoding));
}

#[test]
fn pack_named_length_mismatch_is_an_error() {
    let names = ["request", "fix_ok", "depth_ok", "fault"];
    let err = pack_named(&names, &[true, true, true]).unwrap_err();
    assert!(err.contains("length"), "{err}");
}

#[test]
fn bit_named_recovers_each_packed_name() {
    let names = ["request", "fix_ok", "depth_ok", "fault"];
    let values = [true, true, true, false];
    let encoding = pack_named(&names, &values).unwrap();
    for (name, value) in names.iter().zip(values.iter()) {
        assert_eq!(bit_named(encoding, &names, name), Some(*value), "{name}");
    }
}

#[test]
fn pack_named_rejects_length_0_and_17() {
    assert!(pack_named(&[], &[]).is_err());
    let names17 = [
        "b0", "b1", "b2", "b3", "b4", "b5", "b6", "b7", "b8", "b9", "b10", "b11", "b12", "b13",
        "b14", "b15", "b16",
    ];
    let values17 = [false; 17];
    assert!(pack_named(&names17, &values17).is_err());
}

#[test]
fn pack_named_rejects_duplicate_names() {
    let names = ["request", "fix_ok", "request", "fault"];
    let err = pack_named(&names, &[true, true, true, false]).unwrap_err();
    assert!(err.contains("request"), "{err}");
}

#[test]
fn pack_named_rejects_an_empty_name() {
    let names = ["request", "", "depth_ok", "fault"];
    let err = pack_named(&names, &[true, true, true, false]).unwrap_err();
    assert!(err.contains("empty"), "{err}");
}

#[test]
fn pack_named_swapped_names_keep_names0_as_bit0() {
    let names = ["request", "fix_ok", "depth_ok", "fault"];
    let values = [true, true, true, false];
    let encoding = pack_named(&names, &values).unwrap();
    assert_eq!(encoding, 0b0111);
    assert!(eval(&play_allow(), encoding));

    // names[0] is bit 0 even when "request" is not first.
    let swapped = ["fault", "depth_ok", "fix_ok", "request"];
    let swapped_values = [false, true, true, true];
    let swapped_encoding = pack_named(&swapped, &swapped_values).unwrap();
    assert_eq!(swapped_encoding, 0b1110);
    assert_eq!(bit_named(swapped_encoding, &swapped, "fault"), Some(false));
    assert_eq!(bit_named(swapped_encoding, &swapped, "request"), Some(true));
    for (name, value) in swapped.iter().zip(swapped_values.iter()) {
        assert_eq!(
            bit_named(swapped_encoding, &swapped, name),
            Some(*value),
            "{name}"
        );
    }

    // play_allow is positional: bit0 request, bit1 fix_ok, bit2 depth_ok,
    // bit3 fault. After the names move, those same bit indexes no longer
    // name the play sample, so the positional predicate is false on 0b1110.
    assert!(!eval(&play_allow(), swapped_encoding));

    // The same allow policy, read back by name, still accepts the sample.
    let request = bit_named(swapped_encoding, &swapped, "request").unwrap();
    let fix_ok = bit_named(swapped_encoding, &swapped, "fix_ok").unwrap();
    let depth_ok = bit_named(swapped_encoding, &swapped, "depth_ok").unwrap();
    let fault = bit_named(swapped_encoding, &swapped, "fault").unwrap();
    assert!(request && fix_ok && depth_ok && !fault);

    let err = pack_named(&names, &[true, true, true]).unwrap_err();
    assert!(err.contains("length"), "{err}");
}
