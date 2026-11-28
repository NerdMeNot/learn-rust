```rust
//! A small state machine modelling the lifecycle of a network connection.
//!
//! Transitions:
//!
//! | From                      | Event                   | To                              |
//! |---------------------------|-------------------------|---------------------------------|
//! | `Disconnected`            | `Dial`                  | `Connecting { attempt: 1 }` (*) |
//! | `Connecting { attempt }`  | `TimedOut`              | `Connecting { attempt + 1 }` if attempts remain, else `Failed` |
//! | `Connecting { .. }`       | `Succeeded { session }` | `Connected { session }`         |
//! | `Connected { .. }`        | `Hangup`                | `Disconnected`                  |
//!
//! (*) If `max_attempts` is 0 there is no attempt to make, so `Dial` goes
//! straight to `Failed`.
//!
//! Every other (state, event) pair is rejected with a [`TransitionError`] and
//! leaves the state unchanged. In particular, `Failed` is terminal.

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
    max_attempts: u32,
}

impl Connection {
    /// Creates a connection in the `Disconnected` state that will make at
    /// most `max_attempts` connection attempts per dial before failing.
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

    /// Applies `event`, returning the new state on success. On error the
    /// state is left unchanged.
    pub fn handle(&mut self, event: Event) -> Result<State, TransitionError> {
        let next = match (self.state, event) {
            (State::Disconnected, Event::Dial) => {
                if self.max_attempts == 0 {
                    State::Failed
                } else {
                    State::Connecting { attempt: 1 }
                }
            }
            (State::Connecting { attempt }, Event::TimedOut) => {
                if attempt < self.max_attempts {
                    // Cannot overflow: attempt < max_attempts <= u32::MAX.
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
    fn happy_path() {
        let mut c = Connection::new(3);
        assert_eq!(c.state(), State::Disconnected);
        assert_eq!(c.handle(Event::Dial), Ok(State::Connecting { attempt: 1 }));
        assert_eq!(
            c.handle(Event::Succeeded { session: 42 }),
            Ok(State::Connected { session: 42 })
        );
        assert_eq!(c.handle(Event::Hangup), Ok(State::Disconnected));
        assert_eq!(c.handle(Event::Dial), Ok(State::Connecting { attempt: 1 }));
    }

    #[test]
    fn retries_then_fails() {
        let mut c = Connection::new(3);
        c.handle(Event::Dial).unwrap();
        assert_eq!(
            c.handle(Event::TimedOut),
            Ok(State::Connecting { attempt: 2 })
        );
        assert_eq!(
            c.handle(Event::TimedOut),
            Ok(State::Connecting { attempt: 3 })
        );
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
        assert_eq!(c.state(), State::Failed);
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
    fn single_attempt_fails_on_first_timeout() {
        let mut c = Connection::new(1);
        c.handle(Event::Dial).unwrap();
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
    }

    #[test]
    fn zero_attempts_fails_on_dial() {
        let mut c = Connection::new(0);
        assert_eq!(c.handle(Event::Dial), Ok(State::Failed));
    }

    #[test]
    fn invalid_events_error_and_preserve_state() {
        let mut c = Connection::new(1);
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

        c.handle(Event::TimedOut).unwrap();
        for event in [
            Event::Dial,
            Event::Succeeded { session: 1 },
            Event::TimedOut,
            Event::Hangup,
        ] {
            assert_eq!(
                c.handle(event),
                Err(TransitionError {
                    from: State::Failed,
                    event
                })
            );
        }
        assert_eq!(c.state(), State::Failed);
    }

    #[test]
    fn error_is_displayable() {
        let err = TransitionError {
            from: State::Failed,
            event: Event::Dial,
        };
        let _: &dyn Error = &err;
        assert!(err.to_string().contains("Failed"));
        assert!(err.to_string().contains("Dial"));
    }
}
```

I haven't compiled this or run the tests, and I didn't write the file to disk since you asked for it in the reply.

I read the spec strictly, which leaves three behaviours you may want changed:

- **`Failed` is terminal:** `Dial` from `Failed` is an error, so a failed connection can't be redialled.
- **`Hangup` only works from `Connected`:** hanging up while `Connecting` is an error, so an in-progress dial can't be cancelled.
- **`max_attempts == 0`:** `Dial` goes straight to `Failed`, since there is no attempt to make.

Each of these is a one-line change in the `match` if you want the more permissive behaviour.