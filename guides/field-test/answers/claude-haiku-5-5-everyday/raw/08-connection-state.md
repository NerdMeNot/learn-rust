```rust
//! A state machine for a network connection.
//!
//! Transitions:
//! - `Disconnected` --`Dial`--> `Connecting { attempt: 1 }`
//! - `Connecting` --`Succeeded`--> `Connected`
//! - `Connecting` --`TimedOut`--> `Connecting { attempt + 1 }` while attempts remain,
//!   otherwise `Failed`
//! - `Connected` --`Hangup`--> `Disconnected`
//!
//! Any other (state, event) pair is rejected with a [`TransitionError`] and leaves
//! the state unchanged. `Failed` is terminal.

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionError {
    pub from: State,
    pub event: Event,
}

impl fmt::Display for TransitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid event {:?} in state {:?}", self.event, self.from)
    }
}

impl std::error::Error for TransitionError {}

pub struct Connection {
    state: State,
    max_attempts: u32,
}

impl Connection {
    /// Creates a new connection in `Disconnected`.
    ///
    /// `max_attempts` is the total number of connection attempts allowed,
    /// including the first one started by `Dial`. A value of 0 is treated as 1,
    /// since `Dial` always starts at least one attempt.
    pub fn new(max_attempts: u32) -> Self {
        Self {
            state: State::Disconnected,
            max_attempts: max_attempts.max(1),
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    /// Applies `event` to the current state.
    ///
    /// On success, the new state is stored and returned. On failure, the state
    /// is left unchanged and a [`TransitionError`] is returned.
    pub fn handle(&mut self, event: Event) -> Result<State, TransitionError> {
        let next = match (self.state, event) {
            (State::Disconnected, Event::Dial) => State::Connecting { attempt: 1 },
            (State::Connecting { .. }, Event::Succeeded { session }) => {
                State::Connected { session }
            }
            (State::Connecting { attempt }, Event::TimedOut) => {
                if attempt < self.max_attempts {
                    State::Connecting {
                        attempt: attempt + 1,
                    }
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
    fn dial_then_succeed_then_hangup() {
        let mut c = Connection::new(3);
        assert_eq!(c.state(), State::Disconnected);
        assert_eq!(c.handle(Event::Dial), Ok(State::Connecting { attempt: 1 }));
        assert_eq!(
            c.handle(Event::Succeeded { session: 7 }),
            Ok(State::Connected { session: 7 })
        );
        assert_eq!(c.handle(Event::Hangup), Ok(State::Disconnected));
    }

    #[test]
    fn timeouts_retry_until_max_attempts_then_fail() {
        let mut c = Connection::new(3);
        c.handle(Event::Dial).unwrap();
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Connecting { attempt: 2 }));
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Connecting { attempt: 3 }));
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
        assert_eq!(c.state(), State::Failed);
    }

    #[test]
    fn zero_max_attempts_still_makes_one_attempt() {
        let mut c = Connection::new(0);
        c.handle(Event::Dial).unwrap();
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
    }

    #[test]
    fn invalid_events_are_rejected_without_changing_state() {
        let mut c = Connection::new(2);
        let err = c.handle(Event::Hangup).unwrap_err();
        assert_eq!(
            err,
            TransitionError {
                from: State::Disconnected,
                event: Event::Hangup,
            }
        );
        assert_eq!(c.state(), State::Disconnected);

        c.handle(Event::Dial).unwrap();
        assert!(c.handle(Event::Dial).is_err());
        assert!(c.handle(Event::Hangup).is_err());
        assert_eq!(c.state(), State::Connecting { attempt: 1 });
    }

    #[test]
    fn failed_is_terminal() {
        let mut c = Connection::new(1);
        c.handle(Event::Dial).unwrap();
        c.handle(Event::TimedOut).unwrap();
        assert_eq!(c.state(), State::Failed);
        assert!(c.handle(Event::Dial).is_err());
        assert!(c.handle(Event::Succeeded { session: 1 }).is_err());
        assert!(c.handle(Event::Hangup).is_err());
        assert_eq!(c.state(), State::Failed);
    }

    #[test]
    fn error_implements_display_and_error() {
        let err = TransitionError {
            from: State::Failed,
            event: Event::Dial,
        };
        let _: &dyn std::error::Error = &err;
        assert!(err.to_string().contains("Dial"));
    }
}
```

The file is std-only and not compiled or tested here. Two choices to be aware of: `max_attempts` counts the first attempt started by `Dial`, and `Connection::new(0)` is clamped to 1 because `Dial` always starts an attempt.