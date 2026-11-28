use solution::{Money, MoneyError};

fn m(cents: i64) -> Money {
    Money::from_cents(cents)
}

fn cents(v: &[Money]) -> Vec<i64> {
    v.iter().map(|x| x.cents()).collect()
}

#[test]
fn from_cents_and_back() {
    assert_eq!(m(1234).cents(), 1234);
    assert_eq!(m(-5).cents(), -5);
}

#[test]
fn parses_whole_and_decimal_amounts() {
    assert_eq!(Money::parse("12"), Ok(m(1200)));
    assert_eq!(Money::parse("12.3"), Ok(m(1230)));
    assert_eq!(Money::parse("12.34"), Ok(m(1234)));
    assert_eq!(Money::parse("0.05"), Ok(m(5)));
    assert_eq!(Money::parse("007"), Ok(m(700)));
}

#[test]
fn parses_negative_amounts() {
    assert_eq!(Money::parse("-0.05"), Ok(m(-5)));
    assert_eq!(Money::parse("-12.5"), Ok(m(-1250)));
    assert_eq!(Money::parse("-0"), Ok(m(0)));
}

#[test]
fn parse_does_not_lose_cents_to_floating_point() {
    // As f64, 0.29 * 100.0 is 28.999999999999996, 4.35 * 100.0 is 434.99999999999994.
    for (text, want) in [
        ("0.29", 29),
        ("4.35", 435),
        ("1.15", 115),
        ("8.12", 812),
        ("1234567.89", 123_456_789),
    ] {
        assert_eq!(Money::parse(text), Ok(m(want)), "parse({text:?})");
    }
}

#[test]
fn parse_of_large_amounts_is_exact() {
    assert_eq!(
        Money::parse("90071992547409.93"),
        Ok(m(9_007_199_254_740_993))
    );
    assert_eq!(Money::parse("92233720368547758.07"), Ok(m(i64::MAX)));
}

#[test]
fn parse_rejects_text_that_is_not_an_amount() {
    for text in [
        "", "-", "abc", "12a", "1.2.3", "1.", ".5", "-.5", "1.234", "+5", " 5", "5 ", "1,000",
        "1_000", "1e3", "--5", "١٢",
    ] {
        assert_eq!(
            Money::parse(text),
            Err(MoneyError::Invalid),
            "parse({text:?})"
        );
    }
}

#[test]
fn parse_reports_overflow_separately() {
    assert_eq!(
        Money::parse("92233720368547758.08"),
        Err(MoneyError::Overflow)
    );
    assert_eq!(
        Money::parse("99999999999999999999"),
        Err(MoneyError::Overflow)
    );
    assert_eq!(
        Money::parse("-99999999999999999999.99"),
        Err(MoneyError::Overflow)
    );
    assert_eq!(
        Money::parse("1000000000000000000000000000000000000000000"),
        Err(MoneyError::Overflow)
    );
}

#[test]
fn display_always_has_two_decimals() {
    assert_eq!(m(1234).to_string(), "12.34");
    assert_eq!(m(700).to_string(), "7.00");
    assert_eq!(m(5).to_string(), "0.05");
    assert_eq!(m(0).to_string(), "0.00");
}

#[test]
fn display_of_negative_amounts() {
    assert_eq!(m(-1234).to_string(), "-12.34");
    assert_eq!(m(-5).to_string(), "-0.05");
    assert_eq!(m(-100).to_string(), "-1.00");
}

#[test]
fn display_of_the_extremes() {
    assert_eq!(m(i64::MAX).to_string(), "92233720368547758.07");
    assert_eq!(m(i64::MIN).to_string(), "-92233720368547758.08");
}

#[test]
fn display_and_parse_round_trip() {
    for c in [0, 1, -1, 99, -99, 100, 123_456, -987_654_321, i64::MAX] {
        assert_eq!(Money::parse(&m(c).to_string()), Ok(m(c)), "{c}");
    }
}

#[test]
fn checked_add_and_sub() {
    assert_eq!(m(150).checked_add(m(275)), Some(m(425)));
    assert_eq!(m(150).checked_sub(m(275)), Some(m(-125)));
}

#[test]
fn checked_add_and_sub_return_none_on_overflow() {
    assert_eq!(m(i64::MAX).checked_add(m(1)), None);
    assert_eq!(m(i64::MIN).checked_sub(m(1)), None);
    assert_eq!(m(i64::MIN).checked_add(m(-1)), None);
    assert_eq!(m(0).checked_sub(m(i64::MIN)), None);
}

#[test]
fn apply_rate_rounds_to_the_nearest_cent() {
    assert_eq!(m(1234).apply_rate(1250), Some(m(154))); // 154.25
    assert_eq!(m(1000).apply_rate(333), Some(m(33))); // 33.3
    assert_eq!(m(999).apply_rate(5_000), Some(m(500))); // 499.5
    assert_eq!(m(10_000).apply_rate(10_000), Some(m(10_000)));
    assert_eq!(m(0).apply_rate(1234), Some(m(0)));
}

#[test]
fn apply_rate_rounds_halves_away_from_zero() {
    assert_eq!(m(5).apply_rate(5_000), Some(m(3))); // 2.5
    assert_eq!(m(-5).apply_rate(5_000), Some(m(-3))); // -2.5
    assert_eq!(m(5).apply_rate(-5_000), Some(m(-3)));
    assert_eq!(m(1).apply_rate(4_999), Some(m(0))); // 0.4999
    assert_eq!(m(-1).apply_rate(4_999), Some(m(0)));
}

#[test]
fn apply_rate_is_exact_for_large_amounts() {
    // 2^53 + 1 cents: not representable as an f64.
    assert_eq!(
        m(9_007_199_254_740_993).apply_rate(10_000),
        Some(m(9_007_199_254_740_993))
    );
    assert_eq!(m(i64::MAX).apply_rate(10_000), Some(m(i64::MAX)));
    assert_eq!(
        m(i64::MAX).apply_rate(5_000),
        Some(m(4_611_686_018_427_387_904))
    ); // ...903.5
}

#[test]
fn apply_rate_returns_none_when_the_result_does_not_fit() {
    assert_eq!(m(i64::MAX).apply_rate(20_000), None);
    assert_eq!(m(i64::MIN).apply_rate(-10_000), None);
    assert_eq!(m(1_000_000_000_000).apply_rate(i64::MAX), None);
}

#[test]
fn split_evenly() {
    assert_eq!(cents(&m(900).split(3)), vec![300, 300, 300]);
}

#[test]
fn split_gives_the_extra_cents_to_the_first_parts() {
    assert_eq!(cents(&m(100).split(3)), vec![34, 33, 33]);
    assert_eq!(cents(&m(101).split(3)), vec![34, 34, 33]);
    assert_eq!(cents(&m(2).split(5)), vec![1, 1, 0, 0, 0]);
}

#[test]
fn split_of_a_negative_amount() {
    assert_eq!(cents(&m(-100).split(3)), vec![-34, -33, -33]);
    assert_eq!(cents(&m(-2).split(4)), vec![-1, -1, 0, 0]);
}

#[test]
fn split_into_zero_or_one_part() {
    assert!(m(100).split(0).is_empty());
    assert_eq!(cents(&m(-7).split(1)), vec![-7]);
}

#[test]
fn split_always_adds_up() {
    for total in [0, 1, -1, 99, 1001, -1001, 123_456_789, i64::MAX, i64::MIN] {
        for parts in 1..=12 {
            let pieces = m(total).split(parts);
            assert_eq!(pieces.len(), parts);
            let sum: i128 = pieces.iter().map(|p| i128::from(p.cents())).sum();
            assert_eq!(sum, i128::from(total), "{total} into {parts}");
            let max = pieces.iter().map(|p| p.cents()).max().unwrap();
            let min = pieces.iter().map(|p| p.cents()).min().unwrap();
            assert!(max - min <= 1, "{total} into {parts}: {:?}", cents(&pieces));
        }
    }
}

#[test]
fn money_error_is_a_std_error() {
    let e = Money::parse("x").unwrap_err();
    assert!(!e.to_string().is_empty());
    let boxed: Box<dyn std::error::Error> = Box::new(MoneyError::Overflow);
    assert!(!boxed.to_string().is_empty());
}

#[test]
fn amounts_compare_by_value() {
    assert!(m(-1) < m(0));
    assert!(m(100) > m(99));
    let mut v = vec![m(3), m(-2), m(1)];
    v.sort();
    assert_eq!(cents(&v), vec![-2, 1, 3]);
}
