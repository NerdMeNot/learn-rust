```rust
//! A small state machine modelling a network connection.
//!
//! Transitions:
//!
//! | From                     | Event                 | To                                   |
//! |--------------------------|-----------------------|--------------------------------------|
//! | `Disconnected`, `Failed` | `Dial`                | `Connecting { attempt: 1 }`          |
//! | `Connecting { n }`       | `TimedOut`, n < max   | `Connecting { attempt: n + 1 }`      |
//! | `Connecting { n }`       | `TimedOut`, n >= max  | `Failed`                             |
//! | `Connecting { .. }`      | `Succeeded { s }`     | `Connected { session: s }`           |
//! | `Connected { .. }`       | `Hangup`              | `Disconnected`                       |
//!
//! Any other combination yields a [`TransitionError`] and leaves the state unchanged.
//!
//! If `max_attempts` is `0`, no attempt is permitted, so `Dial` moves straight to `Failed`.

use std::error::Error;
use std::fmt;

/// The state of a [`Connection`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Disconnected,
    Connecting { attempt: u32 },
    Connected { session: u64 },
    Failed,
}

/// An input to the [`Connection`] state machine.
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

/// A network connection state machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    state: State,
    max_attempts: u32,
}

impl Connection {
    /// Creates a new connection in the `Disconnected` state that will make at
    /// most `max_attempts` connection attempts per dial.
    pub fn new(max_attempts: u32) -> Self {
        Self {
            state: State::Disconnected,
            max_attempts,
        }
    }

    /// Returns the current state.
    pub fn state(&self) -> State {
        self.state
    }

    /// Applies `event`, returning the new state on success.
    ///
    /// On error the state is left unchanged.
    pub fn handle(&mut self, event: Event) -> Result<State, TransitionError> {
        let next = match (self.state, event) {
            (State::Disconnected | State::Failed, Event::Dial) => {
                if self.max_attempts == 0 {
                    State::Failed
                } else {
                    State::Connecting { attempt: 1 }
                }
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
            (State::Connecting { .. }, Event::Succeeded { session }) => {
                State::Connected { session }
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
    fn dial_then_succeed_then_hangup() {
        let mut c = Connection::new(3);
        assert_eq!(c.handle(Event::Dial), Ok(State::Connecting { attempt: 1 }));
        assert_eq!(
            c.handle(Event::Succeeded { session: 42 }),
            Ok(State::Connected { session: 42 })
        );
        assert_eq!(c.handle(Event::Hangup), Ok(State::Disconnected));
    }

    #[test]
    fn retries_until_exhausted_then_fails() {
        let mut c = Connection::new(3);
        c.handle(Event::Dial).unwrap();
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Connecting { attempt: 2 }));
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Connecting { attempt: 3 }));
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
    }

    #[test]
    fn single_attempt_fails_on_first_timeout() {
        let mut c = Connection::new(1);
        c.handle(Event::Dial).unwrap();
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
    }

    #[test]
    fn zero_attempts_fails_immediately() {
        let mut c = Connection::new(0);
        assert_eq!(c.handle(Event::Dial), Ok(State::Failed));
    }

    #[test]
    fn can_redial_after_failure() {
        let mut c = Connection::new(1);
        c.handle(Event::Dial).unwrap();
        c.handle(Event::TimedOut).unwrap();
        assert_eq!(c.handle(Event::Dial), Ok(State::Connecting { attempt: 1 }));
    }

    #[test]
    fn succeed_on_later_attempt() {
        let mut c = Connection::new(3);
        c.handle(Event::Dial).unwrap();
        c.handle(Event::TimedOut).unwrap();
        assert_eq!(
            c.handle(Event::Succeeded { session: 7 }),
            Ok(State::Connected { session: 7 })
        );
    }

    #[test]
    fn invalid_transitions_error_and_preserve_state() {
        let mut c = Connection::new(2);
        let err = c.handle(Event::Hangup).unwrap_err();
        assert_eq!(
            err,
            TransitionError {
                from: State::Disconnected,
                event: Event::Hangup
            }
        );
        assert_eq!(c.state(), State::Disconnected);

        c.handle(Event::Dial).unwrap();
        assert!(c.handle(Event::Dial).is_err());
        assert!(c.handle(Event::Hangup).is_err());
        assert_eq!(c.state(), State::Connecting { attempt: 1 });

        c.handle(Event::Succeeded { session: 1 }).unwrap();
        assert!(c.handle(Event::Dial).is_err());
        assert!(c.handle(Event::TimedOut).is_err());
        assert!(c.handle(Event::Succeeded { session: 2 }).is_err());
        assert_eq!(c.state(), State::Connected { session: 1 });
    }

    #[test]
    fn error_display_and_trait() {
        let err = TransitionError {
            from: State::Failed,
            event: Event::Hangup,
        };
        let msg = err.to_string();
        assert!(msg.contains("Hangup"));
        assert!(msg.contains("Failed"));
        let _: &dyn Error = &err;
    }
}
```

Choices I made where the spec was open:

- **`Dial` from `Failed`** is allowed and restarts at attempt 1. If you want `Failed` to be terminal, remove `| State::Failed` from the `Dial` arm.
- **`max_attempts == 0`**: `Dial` goes straight to `Failed`, because no attempts are permitted.
- **`Hangup` while `Connecting`** is a `TransitionError`. This follows "any other event is an error" literally.
- **On error** the state is left unchanged.