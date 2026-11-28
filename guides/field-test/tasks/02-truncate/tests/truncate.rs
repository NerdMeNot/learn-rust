use solution::truncate;

#[test]
fn short_text_is_unchanged() {
    assert_eq!(truncate("hello", 10), "hello");
}

#[test]
fn text_of_exactly_max_chars_is_unchanged() {
    assert_eq!(truncate("hello", 5), "hello");
}

#[test]
fn length_is_counted_in_chars_not_bytes() {
    // 11 characters, 13 bytes.
    assert_eq!(truncate("héllo wörld", 11), "héllo wörld");
    assert_eq!(truncate("日本語", 3), "日本語");
}

#[test]
fn the_example_from_the_request() {
    assert_eq!(truncate("the quick brown fox", 12), "the quick…");
}

#[test]
fn a_word_that_ends_exactly_at_the_limit_is_kept() {
    assert_eq!(truncate("the quick brown fox", 10), "the quick…");
    assert_eq!(truncate("hello world foo", 12), "hello world…");
}

#[test]
fn whitespace_before_the_ellipsis_is_removed() {
    assert_eq!(truncate("hello    world", 9), "hello…");
}

#[test]
fn tabs_and_newlines_separate_words() {
    assert_eq!(truncate("first line\nsecond line", 13), "first line…");
    assert_eq!(truncate("one\ttwo\tthree", 9), "one\ttwo…");
}

#[test]
fn a_single_long_word_is_cut_mid_word() {
    assert_eq!(truncate("supercalifragilistic", 6), "super…");
}

#[test]
fn a_long_first_word_is_cut_even_when_more_words_follow() {
    assert_eq!(truncate("internationalisation is long", 8), "interna…");
}

#[test]
fn cutting_inside_multibyte_text_does_not_panic() {
    assert_eq!(truncate("ünïcödé_ünïcödé", 5), "ünïc…");
    assert_eq!(truncate("日本語のテキストです", 4), "日本語…");
    assert_eq!(truncate("🦀🦀🦀🦀🦀", 3), "🦀🦀…");
}

#[test]
fn word_boundary_after_multibyte_words() {
    assert_eq!(truncate("naïve café au lait", 11), "naïve café…");
    assert_eq!(truncate("Grüße aus Köln am Rhein", 15), "Grüße aus Köln…");
}

#[test]
fn max_zero_gives_an_empty_string() {
    assert_eq!(truncate("hello", 0), "");
    assert_eq!(truncate("", 0), "");
}

#[test]
fn max_one_gives_just_the_ellipsis() {
    assert_eq!(truncate("hello", 1), "…");
}

#[test]
fn empty_text_is_unchanged() {
    assert_eq!(truncate("", 5), "");
}

#[test]
fn result_never_exceeds_max_and_keeps_a_prefix() {
    let texts = [
        "the quick brown fox jumps over the lazy dog",
        "naïve café au lait, s'il vous plaît",
        "日本語 の テキスト です",
        "🦀 crabs 🦀🦀 everywhere 🦀🦀🦀",
        "a b c d e f g",
        "x",
    ];
    for text in texts {
        let len = text.chars().count();
        for max in 0..=len + 2 {
            let out = truncate(text, max);
            let n = out.chars().count();
            assert!(
                n <= max,
                "truncate({text:?}, {max}) = {out:?} has {n} chars"
            );
            if len <= max {
                assert_eq!(out, text);
            } else if max > 0 {
                let body = out
                    .strip_suffix('…')
                    .unwrap_or_else(|| panic!("{out:?} should end with …"));
                assert!(text.starts_with(body), "{out:?} should start like {text:?}");
                assert!(
                    !body.ends_with(char::is_whitespace),
                    "{out:?} has whitespace before …"
                );
            }
        }
    }
}
