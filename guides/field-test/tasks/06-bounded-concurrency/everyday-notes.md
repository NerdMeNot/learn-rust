# 06-bounded-concurrency: tests decided only by the full prompt

The everyday prompt (`prompt-everyday.md`) leaves these choices open, so an answer to it can
fail these tests and still be a reasonable reading of the request. Round two is scored twice:
on every hidden test, and with the tests below left out. Each line is `<test file>::<test>`,
as `check.py test` prints it.

- `concurrency::limit_zero_is_treated_as_one`: what a limit of 0 means (it could also panic)

## Judgment calls

Kept as normal expectations: the limit holds and is reached, results are in input order (both stated), nothing blocks the runtime, and the function works on both runtime flavours.
