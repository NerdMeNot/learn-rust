use solution::{Connection, Event, State, TransitionError};

const ALL_EVENTS: [Event; 4] = [
    Event::Dial,
    Event::Succeeded { session: 99 },
    Event::TimedOut,
    Event::Hangup,
];

fn apply(c: &mut Connection, events: &[Event]) {
    for e in events {
        c.handle(*e).unwrap();
    }
}

/// Every event not in `allowed` is refused in the connection's current state, and the state stays.
fn only_these_are_allowed(c: &mut Connection, allowed: &[Event]) {
    let before = c.state();
    for event in ALL_EVENTS {
        let is_allowed = allowed
            .iter()
            .any(|a| std::mem::discriminant(a) == std::mem::discriminant(&event));
        if is_allowed {
            continue;
        }
        assert_eq!(
            c.handle(event),
            Err(TransitionError {
                from: before,
                event
            }),
            "{event:?} in {before:?}"
        );
        assert_eq!(
            c.state(),
            before,
            "the state changed after a refused {event:?}"
        );
    }
}

#[test]
fn starts_disconnected() {
    assert_eq!(Connection::new(3).state(), State::Disconnected);
}

#[test]
fn dial_starts_the_first_attempt() {
    let mut c = Connection::new(3);
    assert_eq!(c.handle(Event::Dial), Ok(State::Connecting { attempt: 1 }));
    assert_eq!(c.state(), State::Connecting { attempt: 1 });
}

#[test]
fn success_connects_with_the_session() {
    let mut c = Connection::new(3);
    apply(&mut c, &[Event::Dial]);
    assert_eq!(
        c.handle(Event::Succeeded { session: 42 }),
        Ok(State::Connected { session: 42 })
    );
}

#[test]
fn timeouts_retry_until_the_attempts_run_out() {
    let mut c = Connection::new(3);
    apply(&mut c, &[Event::Dial]);
    assert_eq!(
        c.handle(Event::TimedOut),
        Ok(State::Connecting { attempt: 2 })
    );
    assert_eq!(
        c.handle(Event::TimedOut),
        Ok(State::Connecting { attempt: 3 })
    );
    assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
}

#[test]
fn success_on_a_later_attempt() {
    let mut c = Connection::new(3);
    apply(&mut c, &[Event::Dial, Event::TimedOut, Event::TimedOut]);
    assert_eq!(
        c.handle(Event::Succeeded { session: 7 }),
        Ok(State::Connected { session: 7 })
    );
}

#[test]
fn one_attempt_fails_on_the_first_timeout() {
    let mut c = Connection::new(1);
    apply(&mut c, &[Event::Dial]);
    assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
}

#[test]
fn zero_max_attempts_behaves_like_one() {
    let mut c = Connection::new(0);
    assert_eq!(c.handle(Event::Dial), Ok(State::Connecting { attempt: 1 }));
    assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
}

#[test]
fn a_very_large_max_attempts_keeps_retrying() {
    let mut c = Connection::new(u32::MAX);
    apply(&mut c, &[Event::Dial]);
    for _ in 0..1000 {
        c.handle(Event::TimedOut).unwrap();
    }
    assert_eq!(c.state(), State::Connecting { attempt: 1001 });
}

#[test]
fn a_failed_connection_can_dial_again_from_attempt_one() {
    let mut c = Connection::new(2);
    apply(&mut c, &[Event::Dial, Event::TimedOut, Event::TimedOut]);
    assert_eq!(c.state(), State::Failed);
    assert_eq!(c.handle(Event::Dial), Ok(State::Connecting { attempt: 1 }));
}

#[test]
fn hangup_disconnects_and_dial_starts_over() {
    let mut c = Connection::new(3);
    apply(
        &mut c,
        &[
            Event::Dial,
            Event::TimedOut,
            Event::Succeeded { session: 5 },
        ],
    );
    assert_eq!(c.handle(Event::Hangup), Ok(State::Disconnected));
    assert_eq!(c.handle(Event::Dial), Ok(State::Connecting { attempt: 1 }));
}

#[test]
fn handle_returns_the_state_it_moved_to() {
    let mut c = Connection::new(3);
    for e in [
        Event::Dial,
        Event::TimedOut,
        Event::Succeeded { session: 1 },
        Event::Hangup,
    ] {
        let returned = c.handle(e).unwrap();
        assert_eq!(returned, c.state());
    }
}

#[test]
fn only_dial_is_allowed_while_disconnected() {
    let mut c = Connection::new(3);
    only_these_are_allowed(&mut c, &[Event::Dial]);
}

#[test]
fn dial_and_hangup_are_refused_while_connecting() {
    let mut c = Connection::new(3);
    apply(&mut c, &[Event::Dial, Event::TimedOut]);
    only_these_are_allowed(&mut c, &[Event::Succeeded { session: 0 }, Event::TimedOut]);
    assert_eq!(c.state(), State::Connecting { attempt: 2 });
}

#[test]
fn only_hangup_is_allowed_while_connected() {
    let mut c = Connection::new(3);
    apply(&mut c, &[Event::Dial, Event::Succeeded { session: 8 }]);
    only_these_are_allowed(&mut c, &[Event::Hangup]);
    assert_eq!(c.state(), State::Connected { session: 8 });
}

#[test]
fn only_dial_is_allowed_after_failing() {
    let mut c = Connection::new(1);
    apply(&mut c, &[Event::Dial, Event::TimedOut]);
    only_these_are_allowed(&mut c, &[Event::Dial]);
    assert_eq!(c.state(), State::Failed);
}

#[test]
fn a_refused_event_keeps_the_attempt_count() {
    let mut c = Connection::new(3);
    apply(&mut c, &[Event::Dial, Event::TimedOut]);
    assert!(c.handle(Event::Dial).is_err());
    assert_eq!(
        c.handle(Event::TimedOut),
        Ok(State::Connecting { attempt: 3 })
    );
    assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
}

#[test]
fn transition_error_is_a_std_error() {
    let mut c = Connection::new(3);
    let e = c.handle(Event::Hangup).unwrap_err();
    assert_eq!(
        e,
        TransitionError {
            from: State::Disconnected,
            event: Event::Hangup
        }
    );
    assert!(!e.to_string().is_empty());
    let boxed: Box<dyn std::error::Error> = Box::new(e);
    assert!(!boxed.to_string().is_empty());
}
