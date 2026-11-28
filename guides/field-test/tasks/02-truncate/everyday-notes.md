# 02-truncate: tests decided only by the full prompt

The everyday prompt (`prompt-everyday.md`) leaves these choices open, so an answer to it can
fail these tests and still be a reasonable reading of the request. Round two is scored twice:
on every hidden test, and with the tests below left out. Each line is `<test file>::<test>`,
as `check.py test` prints it.

- `truncate::whitespace_before_the_ellipsis_is_removed`: that runs of spaces before `…` are trimmed
- `truncate::result_never_exceeds_max_and_keeps_a_prefix`: besides the length limit, it asserts there is no whitespace before `…`

## Judgment calls

Kept as normal expectations: `max_chars` counts characters (it is in the parameter name), `…` counts toward the limit and a long first word is cut mid-word ("fit in `max_chars`, `…` included, breaking between words when it can"), so the multibyte tests' exact outputs follow.
