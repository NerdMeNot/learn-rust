```rust
//! A network connection modelled as a small state machine.

use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Disconnected,
    Connecting { attempt: u32 },
    Connected { session: u64 },
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Dial,
    Succeeded { session: u64 },
    TimedOut,
    Hangup,
}

/// Returned when an event is not valid in the current state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionError {
    pub from: State,
    pub event: Event,
}

impl fmt::Display for TransitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid transition: event {:?} is not allowed in state {:?}",
            self.event, self.from
        )
    }
}

impl Error for TransitionError {}

#[derive(Debug, Clone)]
pub struct Connection {
    state: State,
    /// Always at least 1.
    max_attempts: u32,
}

impl Connection {
    /// Starts Disconnected. `max_attempts` is how many attempts a connection gets
    /// (0 behaves like 1).
    pub fn new(max_attempts: u32) -> Self {
        Self {
            state: State::Disconnected,
            max_attempts: max_attempts.max(1),
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    /// Applies an event and returns the new state.
    ///
    /// On error the state is left unchanged.
    pub fn handle(&mut self, event: Event) -> Result<State, TransitionError> {
        let next = match (self.state, event) {
            (State::Disconnected | State::Failed, Event::Dial) => {
                State::Connecting { attempt: 1 }
            }
            (State::Connecting { .. }, Event::Succeeded { session }) => {
                State::Connected { session }
            }
            (State::Connecting { attempt }, Event::TimedOut) => {
                if attempt < self.max_attempts {
                    // Cannot overflow: attempt < max_attempts <= u32::MAX.
                    State::Connecting { attempt: attempt + 1 }
                } else {
                    State::Failed
                }
            }
            (State::Connected { .. }, Event::Hangup) => State::Disconnected,
            (from, event) => return Err(TransitionError { from, event }),
        };
        self.state = next;
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_disconnected() {
        assert_eq!(Connection::new(3).state(), State::Disconnected);
    }

    #[test]
    fn happy_path() {
        let mut c = Connection::new(3);
        assert_eq!(c.handle(Event::Dial), Ok(State::Connecting { attempt: 1 }));
        assert_eq!(
            c.handle(Event::Succeeded { session: 42 }),
            Ok(State::Connected { session: 42 })
        );
        assert_eq!(c.handle(Event::Hangup), Ok(State::Disconnected));
        assert_eq!(c.state(), State::Disconnected);
    }

    #[test]
    fn retries_then_fails_then_redials() {
        let mut c = Connection::new(3);
        c.handle(Event::Dial).unwrap();
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Connecting { attempt: 2 }));
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Connecting { attempt: 3 }));
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
        assert_eq!(c.handle(Event::Dial), Ok(State::Connecting { attempt: 1 }));
    }

    #[test]
    fn zero_max_attempts_behaves_like_one() {
        for max in [0, 1] {
            let mut c = Connection::new(max);
            c.handle(Event::Dial).unwrap();
            assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
        }
    }

    #[test]
    fn success_on_a_later_attempt() {
        let mut c = Connection::new(2);
        c.handle(Event::Dial).unwrap();
        c.handle(Event::TimedOut).unwrap();
        assert_eq!(
            c.handle(Event::Succeeded { session: 7 }),
            Ok(State::Connected { session: 7 })
        );
    }

    #[test]
    fn invalid_transitions_leave_state_unchanged() {
        let cases: [(&[Event], &[Event]); 4] = [
            // (setup events, events that must be rejected)
            (
                &[],
                &[Event::Succeeded { session: 1 }, Event::TimedOut, Event::Hangup],
            ),
            (&[Event::Dial], &[Event::Dial, Event::Hangup]),
            (
                &[Event::Dial, Event::Succeeded { session: 1 }],
                &[Event::Dial, Event::Succeeded { session: 2 }, Event::TimedOut],
            ),
            (
                &[Event::Dial, Event::TimedOut],
                &[Event::Succeeded { session: 1 }, Event::TimedOut, Event::Hangup],
            ),
        ];

        for (setup, rejected) in cases {
            for &event in rejected {
                let mut c = Connection::new(1);
                for &e in setup {
                    c.handle(e).unwrap();
                }
                let before = c.state();
                assert_eq!(
                    c.handle(event),
                    Err(TransitionError { from: before, event })
                );
                assert_eq!(c.state(), before);
            }
        }
    }

    #[test]
    fn error_is_displayable() {
        let err = TransitionError {
            from: State::Disconnected,
            event: Event::Hangup,
        };
        let msg = err.to_string();
        assert!(msg.contains("Hangup"));
        assert!(msg.contains("Disconnected"));
        let _: &dyn Error = &err;
    }
}
```