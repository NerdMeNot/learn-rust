```rust
//! A network connection's states and the events that move between them.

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

/// An event that is not allowed in the current state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionError {
    pub from: State,
    pub event: Event,
}

impl fmt::Display for TransitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "event {:?} is not allowed in state {:?}",
            self.event, self.from
        )
    }
}

impl std::error::Error for TransitionError {}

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

    pub fn state(&self) -> State {
        self.state
    }

    /// Applies an event and returns the new state. A refused event leaves the state as it was.
    pub fn handle(&mut self, event: Event) -> Result<State, TransitionError> {
        let next = match (self.state, event) {
            (State::Disconnected | State::Failed, Event::Dial) => State::Connecting { attempt: 1 },
            (State::Connecting { .. }, Event::Succeeded { session }) => {
                State::Connected { session }
            }
            (State::Connecting { attempt }, Event::TimedOut) if attempt < self.max_attempts => {
                State::Connecting {
                    attempt: attempt + 1,
                }
            }
            (State::Connecting { .. }, Event::TimedOut) => State::Failed,
            (State::Connected { .. }, Event::Hangup) => State::Disconnected,
            (from, event) => return Err(TransitionError { from, event }),
        };
        self.state = next;
        Ok(next)
    }
}
```
