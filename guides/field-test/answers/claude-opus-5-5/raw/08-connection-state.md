```rust
//! A small state machine modelling a network connection.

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

/// An event that may drive a [`Connection`] to a new state.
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

/// A network connection modelled as a state machine.
#[derive(Debug, Clone)]
pub struct Connection {
    state: State,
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

    /// Returns the current state.
    pub fn state(&self) -> State {
        self.state
    }

    /// Applies an event and returns the new state.
    ///
    /// If the event is not valid in the current state, an error is returned
    /// and the state is left unchanged.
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
    fn starts_disconnected() {
        assert_eq!(Connection::new(3).state(), State::Disconnected);
    }

    #[test]
    fn dial_succeed_hangup() {
        let mut c = Connection::new(3);
        assert_eq!(c.handle(Event::Dial), Ok(State::Connecting { attempt: 1 }));
        assert_eq!(
            c.handle(Event::Succeeded { session: 42 }),
            Ok(State::Connected { session: 42 })
        );
        assert_eq!(c.handle(Event::Hangup), Ok(State::Disconnected));
    }

    #[test]
    fn retries_then_fails() {
        let mut c = Connection::new(3);
        c.handle(Event::Dial).unwrap();
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Connecting { attempt: 2 }));
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Connecting { attempt: 3 }));
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
        assert_eq!(c.handle(Event::Dial), Ok(State::Connecting { attempt: 1 }));
    }

    #[test]
    fn zero_attempts_behaves_like_one() {
        let mut c = Connection::new(0);
        c.handle(Event::Dial).unwrap();
        assert_eq!(c.handle(Event::TimedOut), Ok(State::Failed));
    }

    #[test]
    fn invalid_transition_leaves_state_unchanged() {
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
        assert_eq!(c.state(), State::Connecting { attempt: 1 });

        c.handle(Event::Succeeded { session: 7 }).unwrap();
        assert!(c.handle(Event::TimedOut).is_err());
        assert!(c.handle(Event::Succeeded { session: 8 }).is_err());
        assert_eq!(c.state(), State::Connected { session: 7 });
    }

    #[test]
    fn error_display() {
        let err = TransitionError {
            from: State::Failed,
            event: Event::Hangup,
        };
        let msg = err.to_string();
        assert!(msg.contains("Hangup"));
        assert!(msg.contains("Failed"));
    }
}
```