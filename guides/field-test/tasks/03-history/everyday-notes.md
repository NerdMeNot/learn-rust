# 03-history: tests decided only by the full prompt

The everyday prompt (`prompt-everyday.md`) leaves these choices open, so an answer to it can
fail these tests and still be a reasonable reading of the request. Round two is scored twice:
on every hidden test, and with the tests below left out. Each line is `<test file>::<test>`,
as `check.py test` prints it.

- `history::a_repeat_of_the_latest_entry_is_not_added`: skipping an immediate repeat (bash calls it `ignoredups`; it is not the default)
- `history::a_repeat_of_the_latest_does_not_evict_anything`: the same rule
- `history::search_lists_each_entry_once_at_its_most_recent_use`: de-duplicating search results
- `history::search_with_an_empty_prefix_lists_every_distinct_entry`: the same rule

## Judgment calls

Kept as normal expectations: `iter()` is oldest first (as a shell lists its history), `back(0)` is the latest (stated), search is newest first (stated), capacity 0 keeps nothing, `back` past the start is `None`, and prefixes are matched on characters without panicking.
