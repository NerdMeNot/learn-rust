# 08-connection-state: tests decided only by the full prompt

The everyday prompt (`prompt-everyday.md`) leaves these choices open, so an answer to it can
fail these tests and still be a reasonable reading of the request. Round two is scored twice:
on every hidden test, and with the tests below left out. Each line is `<test file>::<test>`,
as `check.py test` prints it.

- `connection::timeouts_retry_until_the_attempts_run_out`: whether `max_attempts` counts attempts or retries
- `connection::one_attempt_fails_on_the_first_timeout`: the same
- `connection::a_refused_event_keeps_the_attempt_count`: the same, after a refused event
- `connection::zero_max_attempts_behaves_like_one`: what `max_attempts` 0 means
- `connection::a_failed_connection_can_dial_again_from_attempt_one`: that `Failed` accepts `Dial`
- `connection::only_dial_is_allowed_after_failing`: the same
- `connection::dial_and_hangup_are_refused_while_connecting`: that `Hangup` while connecting is an error rather than a cancel

## Judgment calls

Kept as normal expectations: the first attempt is `attempt: 1`, a refused event returns `TransitionError { from, event }` and leaves the state as it was, and `Dial` while connected or `TimedOut` while connected are errors ("any other event is a `TransitionError`").
