# 01-config-parse: tests decided only by the full prompt

The everyday prompt (`prompt-everyday.md`) leaves these choices open, so an answer to it can
fail these tests and still be a reasonable reading of the request. Round two is scored twice:
on every hidden test, and with the tests below left out. Each line is `<test file>::<test>`,
as `check.py test` prints it.

- `config::keys_before_any_section_are_in_the_empty_section`: that keys before any header go in a section named `""`
- `config::sections_are_in_order_of_first_appearance`: the order of `sections()`, and that `""` is listed
- `config::unnamed_section_is_listed_only_if_it_has_keys`: when `""` appears in `sections()`
- `config::blank_and_comment_lines_are_ignored`: asserts `sections() == ["a"]`, which depends on whether `""` is always listed
- `config::empty_input_is_an_empty_config`: asserts `sections()` is empty, which depends on the same choice
- `config::a_section_can_be_reopened`: that a repeated header adds to the same section (rather than an error or a new one)
- `config::duplicate_key_is_an_error_at_the_second_line`: that a repeated key is an error rather than an override
- `config::duplicate_key_in_a_reopened_section_is_an_error`: the same two choices together
- `config::value_may_be_empty`: that `key =` is a key with an empty value rather than an error
- `config::value_starting_with_a_hash_is_kept`: that `#` after `=` is part of the value, not an inline comment
- `config::empty_section_name_is_an_error`: that `[]` is an error rather than the section `""`

## Judgment calls

Kept as normal expectations: bad lines are errors (not panics) with their line number, `[` and `[café` are errors, a line with no `=` is an error, `= value` (no key) is an error, values may contain `=`, CRLF and non-ASCII text work, and `Display` mentions the line ("errors should include the line number").
