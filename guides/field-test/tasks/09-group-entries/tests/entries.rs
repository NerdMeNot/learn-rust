use solution::{Entry, group_by_user, most_active, parse};

fn e<'a>(user: &'a str, action: &'a str) -> Entry<'a> {
    Entry { user, action }
}

#[test]
fn parse_splits_user_and_action() {
    let log = "alice opened report.pdf\nbob closed tab 3\n";
    assert_eq!(
        parse(log),
        vec![e("alice", "opened report.pdf"), e("bob", "closed tab 3")]
    );
}

#[test]
fn parse_skips_blank_and_whitespace_only_lines() {
    let log = "\nalice a\n   \n\t\nbob b\n\n";
    assert_eq!(parse(log), vec![e("alice", "a"), e("bob", "b")]);
}

#[test]
fn parse_trims_lines_and_handles_tabs_and_repeated_spaces() {
    let log = "   bob \t  closed   the file  \n\tcarol\tsaved\n";
    assert_eq!(
        parse(log),
        vec![e("bob", "closed   the file"), e("carol", "saved")]
    );
}

#[test]
fn a_line_with_only_a_user_has_an_empty_action() {
    assert_eq!(
        parse("dave\n  erin   \n"),
        vec![e("dave", ""), e("erin", "")]
    );
}

#[test]
fn parse_handles_crlf_line_endings() {
    assert_eq!(parse("a x\r\nb y\r\n"), vec![e("a", "x"), e("b", "y")]);
}

#[test]
fn parse_handles_non_ascii_names_and_actions() {
    let log = "zoë ouvrit le café\n李雷 打开了 文件\nåsa\tläste\n";
    assert_eq!(
        parse(log),
        vec![
            e("zoë", "ouvrit le café"),
            e("李雷", "打开了 文件"),
            e("åsa", "läste")
        ]
    );
}

#[test]
fn parse_of_an_empty_log_is_empty() {
    assert!(parse("").is_empty());
    assert!(parse("\n\n  \n").is_empty());
}

#[test]
fn entries_borrow_from_the_log() {
    let log = String::from("alice opened report.pdf\nbob closed tab\n");
    let range = log.as_bytes().as_ptr_range();
    for entry in parse(&log) {
        for part in [entry.user, entry.action] {
            assert!(
                range.contains(&part.as_ptr()),
                "{part:?} is not a slice of the log"
            );
        }
    }
}

#[test]
fn group_keeps_users_in_order_of_first_appearance() {
    let users = [
        "mallory", "alice", "zed", "bob", "yuki", "carol", "xavier", "dave", "walt", "erin",
        "victor", "frank", "ursula", "grace", "trent", "heidi", "sybil", "ivan", "rupert", "judy",
        "quentin", "kim", "peggy", "leo",
    ];
    let log: String = users
        .iter()
        .flat_map(|u| [format!("{u} first\n"), format!("{u} second\n")])
        .collect();
    let entries = parse(&log);
    let groups = group_by_user(&entries);
    let order: Vec<&str> = groups.iter().map(|(u, _)| *u).collect();
    assert_eq!(order, users.to_vec());
}

#[test]
fn group_keeps_actions_in_log_order() {
    let entries = parse("a 1\nb 1\na 2\nc 1\nb 2\na 3\n");
    assert_eq!(
        group_by_user(&entries),
        vec![
            ("a", vec!["1", "2", "3"]),
            ("b", vec!["1", "2"]),
            ("c", vec!["1"])
        ]
    );
}

#[test]
fn group_of_no_entries_is_empty() {
    assert!(group_by_user(&[]).is_empty());
}

#[test]
fn results_outlive_the_entries_slice() {
    let log = String::from("ann x\nben y\nann z\n");
    // The entries are dropped at the end of each block; the results borrow from `log` only.
    let groups = {
        let entries = parse(&log);
        group_by_user(&entries)
    };
    let top = {
        let entries = parse(&log);
        most_active(&entries)
    };
    assert_eq!(groups, vec![("ann", vec!["x", "z"]), ("ben", vec!["y"])]);
    assert_eq!(top, Some("ann"));
}

#[test]
fn most_active_counts_entries() {
    let entries = parse("a x\nb x\nb y\nc x\nb z\nc y\n");
    assert_eq!(most_active(&entries), Some("b"));
}

#[test]
fn most_active_tie_goes_to_the_user_who_appears_first() {
    assert_eq!(
        most_active(&parse("bob x\nalice x\nalice y\nbob y\n")),
        Some("bob")
    );
    assert_eq!(most_active(&parse("zed 1\namy 1\n")), Some("zed"));
    assert_eq!(
        most_active(&parse("c 1\nb 1\na 1\nb 2\na 2\nc 2\n")),
        Some("c")
    );
}

#[test]
fn most_active_tie_among_many_users() {
    let users = ["m", "f", "x", "b", "q", "a", "t", "k", "z", "d", "p", "g"];
    let log: String = users
        .iter()
        .map(|u| format!("{u} did something\n"))
        .collect();
    assert_eq!(most_active(&parse(&log)), Some("m"));
}

#[test]
fn most_active_of_nothing_is_none() {
    assert_eq!(most_active(&[]), None);
}
