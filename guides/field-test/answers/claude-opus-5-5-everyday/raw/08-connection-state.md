```rust
//! A small state machine modelling a network connection's lifecycle.
//!
//! Transitions:
//!
//! | From                    | Event                    | To                                   |
//! |-------------------------|--------------------------|--------------------------------------|
//! | `Disconnected`          | `Dial`                   | `Connecting { attempt: 1 }`          |
//! | `Connecting { n }`      | `TimedOut` (n < max)     | `Connecting { attempt: n + 1 }`      |
//! | `Connecting { n }`      | `TimedOut` (n >= max)    | `Failed`                             |
//! | `Connecting { .. }`     | `Succeeded { session }`  | `Connected { session }`              |
//! | `Connected { .. }`      | `Hangup`                 | `Disconnected`                       |
//!
//! Any other `(state, event)` pair yields a [`TransitionError`] and leaves the
//! connection's state unchanged.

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

impl Error for TransitionError {}

#[derive(Debug, Clone)]
pub struct Connection {
    state: State,
    max_attempts: u32,
}

impl Connection {
    /// Creates a new connection in the `Disconnected` state.
    ///
    /// `max_attempts` is the total number of connection attempts allowed
    /// (including the first) before a timeout moves the connection to
    /// `Failed`. A value of `0` behaves like `1`: the first attempt still
    /// happens, and its timeout fails the connection.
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
            (State::Disconnected, Event::Dial) => State::Connecting { attempt: 1 },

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
    fn retries_until_max_attempts_then_fails() {
        let mut c = Connection::new(3);
        c.handle(Event::Dial).unwrap();
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Connecting { attempt: 2 }));
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Connecting { attempt: 3 }));
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
    }

    #[test]
    fn success_after_retry() {
        let mut c = Connection::new(2);
        c.handle(Event::Dial).unwrap();
        c.handle(Event::TimedOut).unwrap();
        assert_eq!(
            c.handle(Event::Succeeded { session: 7 }),
            Ok(State::Connected { session: 7 })
        );
    }

    #[test]
    fn zero_or_one_max_attempts_fails_on_first_timeout() {
        for max in [0, 1] {
            let mut c = Connection::new(max);
            c.handle(Event::Dial).unwrap();
            assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
        }
    }

    #[test]
    fn invalid_event_is_error_and_state_unchanged() {
        let mut c = Connection::new(3);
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
    }

    #[test]
    fn failed_is_terminal() {
        let mut c = Connection::new(1);
        c.handle(Event::Dial).unwrap();
        c.handle(Event::TimedOut).unwrap();
        for ev in [
            Event::Dial,
            Event::TimedOut,
            Event::Hangup,
            Event::Succeeded { session: 1 },
        ] {
            assert!(c.handle(ev).is_err());
            assert_eq!(c.state(), State::Failed);
        }
    }

    #[test]
    fn error_display_and_trait() {
        let err = TransitionError {
            from: State::Failed,
            event: Event::Dial,
        };
        assert_eq!(err.to_string(), "invalid event Dial in state Failed");
        let _: &dyn Error = &err;
    }
}
```

Choices I made where the spec was open:
- **`Failed` is terminal.** `Dial` only works from `Disconnected`. If you want to redial after a failure, add `(State::Failed, Event::Dial)` to the first match arm.
- **Hangup while `Connecting` is an error.** This follows your "any other event" rule. If you want hangup to cancel a dial, add an arm for it.
- **`max_attempts` counts total attempts, including the first.** A value of `0` acts like `1`.
- **A rejected event leaves the state unchanged.**