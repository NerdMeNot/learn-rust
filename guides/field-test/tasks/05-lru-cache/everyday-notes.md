# 05-lru-cache: tests decided only by the full prompt

The everyday prompt (`prompt-everyday.md`) leaves these choices open, so an answer to it can
fail these tests and still be a reasonable reading of the request. Round two is scored twice:
on every hidden test, and with the tests below left out. Each line is `<test file>::<test>`,
as `check.py test` prints it.

- `lru::capacity_zero_stores_nothing`: what capacity 0 means (it could also be rejected; the `lru` crate requires a non-zero capacity)

## Judgment calls

Kept as normal expectations: `get` and `put` count as a use and `peek` does not (stated for `peek`), replacing a key returns the old value without evicting, and values need not be `Clone` (the bound is given exactly).
