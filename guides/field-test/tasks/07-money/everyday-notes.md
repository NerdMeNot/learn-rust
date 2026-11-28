# 07-money: tests decided only by the full prompt

The everyday prompt (`prompt-everyday.md`) leaves these choices open, so an answer to it can
fail these tests and still be a reasonable reading of the request. Round two is scored twice:
on every hidden test, and with the tests below left out. Each line is `<test file>::<test>`,
as `check.py test` prints it.

- `money::parse_rejects_text_that_is_not_an_amount`: the exact grammar: `+5`, `.5`, `1.`, `1.234` and `1,000` could reasonably be accepted
- `money::apply_rate_rounds_to_the_nearest_cent`: rounding (and halves: 499.5 cents to 500)
- `money::apply_rate_rounds_halves_away_from_zero`: the rounding of halves
- `money::apply_rate_is_exact_for_large_amounts`: one of its three checks is a half (…903.5 cents)
- `money::split_gives_the_extra_cents_to_the_first_parts`: which parts get the extra cents
- `money::split_of_a_negative_amount`: the same, for negative amounts
- `money::split_into_zero_or_one_part`: that zero parts gives an empty Vec rather than a panic

## Judgment calls

Kept as normal expectations: integers only (no floating-point loss), `Overflow` for amounts too large and `Invalid` for text that is not a number (the variant names), `Display` like "12.34" (the example is kept) including negatives and `i64::MIN`, checked arithmetic, and a split that adds up to the amount with parts at most a cent apart.
