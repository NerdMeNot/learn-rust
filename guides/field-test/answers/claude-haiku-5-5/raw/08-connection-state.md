```rust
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
    fn happy_path() {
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
    fn timeouts_exhaust_attempts() {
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
    fn invalid_events_leave_state_unchanged() {
        let mut c = Connection::new(2);
        let err = c.handle(Event::Hangup).unwrap_err();
        assert_eq!(err, TransitionError { from: State::Disconnected, event: Event::Hangup });
        assert_eq!(c.state(), State::Disconnected);

        c.handle(Event::Dial).unwrap();
        assert!(c.handle(Event::Hangup).is_err());
        assert!(c.handle(Event::Dial).is_err());
        assert_eq!(c.state(), State::Connecting { attempt: 1 });
    }
}
```