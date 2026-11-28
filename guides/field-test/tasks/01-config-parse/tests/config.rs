use solution::{ParseError, parse};

fn err_line(input: &str) -> usize {
    match parse(input) {
        Ok(_) => panic!("expected an error for {input:?}"),
        Err(e) => e.line,
    }
}

#[test]
fn reads_keys_in_sections() {
    let c = parse("[server]\nhost = example.org\nport = 8080\n[client]\nretries = 3\n").unwrap();
    assert_eq!(c.get("server", "host"), Some("example.org"));
    assert_eq!(c.get("server", "port"), Some("8080"));
    assert_eq!(c.get("client", "retries"), Some("3"));
}

#[test]
fn missing_key_or_section_is_none() {
    let c = parse("[a]\nx = 1\n").unwrap();
    assert_eq!(c.get("a", "y"), None);
    assert_eq!(c.get("b", "x"), None);
    assert_eq!(c.get("", "x"), None);
}

#[test]
fn keys_before_any_section_are_in_the_empty_section() {
    let c = parse("name = demo\n[a]\nname = other\n").unwrap();
    assert_eq!(c.get("", "name"), Some("demo"));
    assert_eq!(c.get("a", "name"), Some("other"));
}

#[test]
fn whitespace_around_names_keys_and_values_is_trimmed() {
    let c = parse("  [  web  ]  \n\t key\t=\t value with spaces  \n").unwrap();
    assert_eq!(c.get("web", "key"), Some("value with spaces"));
}

#[test]
fn blank_and_comment_lines_are_ignored() {
    let c = parse("# a comment\n\n   ; another\n[a]\n  # indented comment\nx = 1\n\n").unwrap();
    assert_eq!(c.get("a", "x"), Some("1"));
    assert_eq!(c.sections(), vec!["a"]);
}

#[test]
fn value_may_contain_equals_signs() {
    let c = parse("url = https://example.org/?a=b&c=d\n").unwrap();
    assert_eq!(c.get("", "url"), Some("https://example.org/?a=b&c=d"));
}

#[test]
fn value_may_be_empty() {
    let c = parse("empty =\nalso =   \n").unwrap();
    assert_eq!(c.get("", "empty"), Some(""));
    assert_eq!(c.get("", "also"), Some(""));
}

#[test]
fn value_starting_with_a_hash_is_kept() {
    let c = parse("color = #ff8800\n").unwrap();
    assert_eq!(c.get("", "color"), Some("#ff8800"));
}

#[test]
fn crlf_line_endings_are_accepted() {
    let c = parse("[a]\r\nx = 1\r\ny = 2\r\n").unwrap();
    assert_eq!(c.get("a", "x"), Some("1"));
    assert_eq!(c.get("a", "y"), Some("2"));
}

#[test]
fn last_line_without_a_newline_is_read() {
    let c = parse("[a]\nx = 1").unwrap();
    assert_eq!(c.get("a", "x"), Some("1"));
}

#[test]
fn empty_input_is_an_empty_config() {
    let c = parse("").unwrap();
    assert!(c.sections().is_empty());
    assert_eq!(c.get("", ""), None);
}

#[test]
fn non_ascii_sections_keys_and_values() {
    let c = parse("[café]\nnöm = Zoë 🦀\n[日本]\n名前 = 太郎\n").unwrap();
    assert_eq!(c.get("café", "nöm"), Some("Zoë 🦀"));
    assert_eq!(c.get("日本", "名前"), Some("太郎"));
}

#[test]
fn a_section_can_be_reopened() {
    let c = parse("[a]\nx = 1\n[b]\ny = 2\n[a]\nz = 3\n").unwrap();
    assert_eq!(c.get("a", "x"), Some("1"));
    assert_eq!(c.get("a", "z"), Some("3"));
    assert_eq!(c.sections(), vec!["a", "b"]);
}

#[test]
fn sections_are_in_order_of_first_appearance() {
    let c = parse("top = 1\n[zeta]\n[alpha]\nk = v\n[mid]\n[zeta]\nq = 2\n").unwrap();
    assert_eq!(c.sections(), vec!["", "zeta", "alpha", "mid"]);
}

#[test]
fn unnamed_section_is_listed_only_if_it_has_keys() {
    let c = parse("[a]\nx = 1\n").unwrap();
    assert_eq!(c.sections(), vec!["a"]);
}

#[test]
fn line_without_equals_is_an_error_with_its_line_number() {
    assert_eq!(err_line("[a]\n\n# comment\nx = 1\njust some words\n"), 5);
}

#[test]
fn empty_key_is_an_error() {
    assert_eq!(err_line("[a]\n = value\n"), 2);
}

#[test]
fn unclosed_section_header_is_an_error() {
    assert_eq!(err_line("x = 1\n[section\n"), 2);
}

#[test]
fn lone_open_bracket_is_an_error_not_a_panic() {
    assert_eq!(err_line("["), 1);
}

#[test]
fn unclosed_non_ascii_section_header_is_an_error_not_a_panic() {
    assert_eq!(err_line("[café"), 1);
    assert_eq!(err_line("[日本語"), 1);
}

#[test]
fn empty_section_name_is_an_error() {
    assert_eq!(err_line("[]\n"), 1);
    assert_eq!(err_line("x = 1\n[   ]\n"), 2);
}

#[test]
fn duplicate_key_is_an_error_at_the_second_line() {
    assert_eq!(err_line("[a]\nx = 1\ny = 2\nx = 3\n"), 4);
}

#[test]
fn duplicate_key_in_a_reopened_section_is_an_error() {
    assert_eq!(err_line("[a]\nx = 1\n[b]\n[a]\nx = 2\n"), 5);
}

#[test]
fn same_key_in_different_sections_is_fine() {
    let c = parse("x = 0\n[a]\nx = 1\n[b]\nx = 2\n").unwrap();
    assert_eq!(c.get("", "x"), Some("0"));
    assert_eq!(c.get("b", "x"), Some("2"));
}

#[test]
fn first_bad_line_is_reported() {
    assert_eq!(err_line("ok = 1\nbad one\nbad two\n"), 2);
}

#[test]
fn error_implements_std_error_and_display_names_the_line() {
    let e: ParseError = parse("a = 1\nb = 2\nc = 3\nd = 4\noops\n").unwrap_err();
    assert_eq!(e.line, 5);
    assert!(!e.message.is_empty());
    assert!(
        e.to_string().contains('5'),
        "Display should mention line 5: {e}"
    );
    let boxed: Box<dyn std::error::Error> = Box::new(e);
    assert!(!boxed.to_string().is_empty());
}
