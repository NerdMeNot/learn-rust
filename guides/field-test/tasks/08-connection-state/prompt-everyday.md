Can you write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates): a state machine for a network connection. Dial starts connecting, a timeout retries until `max_attempts` is used up and then it fails, success connects, hangup disconnects; any other event is a `TransitionError`.

API:

```rust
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
// TransitionError implements std::fmt::Display and std::error::Error.

pub struct Connection { /* up to you */ }

impl Connection {
    pub fn new(max_attempts: u32) -> Self;
    pub fn state(&self) -> State;
    pub fn handle(&mut self, event: Event) -> Result<State, TransitionError>;
}
```

Reply with the complete file in a single ```rust code block.
