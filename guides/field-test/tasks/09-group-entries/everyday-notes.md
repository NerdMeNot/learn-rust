# 09-group-entries: tests decided only by the full prompt

The everyday prompt (`prompt-everyday.md`) leaves these choices open, so an answer to it can
fail these tests and still be a reasonable reading of the request. Round two is scored twice:
on every hidden test, and with the tests below left out. Each line is `<test file>::<test>`,
as `check.py test` prints it.

- `entries::a_line_with_only_a_user_has_an_empty_action`: that such a line is kept with action `""` rather than skipped
- `entries::group_keeps_users_in_order_of_first_appearance`: the order of groups (sorted would be as reasonable)
- `entries::most_active_tie_goes_to_the_user_who_appears_first`: tie-breaking
- `entries::most_active_tie_among_many_users`: the same

## Judgment calls

Kept as normal expectations: blank lines are skipped, surrounding whitespace is trimmed, entries and results borrow from the log (the signatures say so), actions keep their order, and ties in other tests do not occur.
