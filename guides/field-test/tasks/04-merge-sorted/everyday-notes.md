# 04-merge-sorted: tests decided only by the full prompt

The everyday prompt (`prompt-everyday.md`) leaves these choices open, so an answer to it can
fail these tests and still be a reasonable reading of the request. Round two is scored twice:
on every hidden test, and with the tests below left out. Each line is `<test file>::<test>`,
as `check.py test` prints it.

- `merge::merge_puts_equal_elements_from_a_first`: which side wins a tie
- `merge::merge_by_key_keeps_order_of_equal_keys_with_a_first`: stability and which side wins a tie
- `merge::merge_all_keeps_list_order_for_equal_elements`: stability across lists

## Judgment calls

Kept as normal expectations: ascending order, duplicates kept, empty inputs, and no `Clone` bound beyond the stated signatures (the signatures are given exactly).
