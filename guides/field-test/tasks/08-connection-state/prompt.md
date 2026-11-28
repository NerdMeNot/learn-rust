Please write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates) that models a network connection as a state machine.

The public API should be exactly:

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
    /// Starts Disconnected. `max_attempts` is how many attempts a connection gets
    /// (0 behaves like 1).
    pub fn new(max_attempts: u32) -> Self;
    pub fn state(&self) -> State;
    /// Applies an event and returns the new state.
    pub fn handle(&mut self, event: Event) -> Result<State, TransitionError>;
}
```

The transitions:

- `Disconnected` or `Failed` + `Dial` → `Connecting { attempt: 1 }`
- `Connecting` + `Succeeded { session }` → `Connected { session }`
- `Connecting { attempt }` + `TimedOut` → `Connecting { attempt: attempt + 1 }` while attempts are left, otherwise `Failed`. With `max_attempts` 3 there are attempts 1, 2 and 3, and the timeout of attempt 3 fails.
- `Connected` + `Hangup` → `Disconnected`
- Anything else is an error, and the state does not change.

Reply with the complete file in a single ```rust code block.
