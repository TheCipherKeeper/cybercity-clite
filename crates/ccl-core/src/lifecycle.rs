//! Lifecycle наблюдаемой lite-цели: `State` + `Lifecycle` (watch-канал).

use std::fmt;

use tokio::sync::watch;
use tracing::info;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Initializing,
    Active,
    Stopping,
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            State::Initializing => write!(f, "initializing"),
            State::Active => write!(f, "active"),
            State::Stopping => write!(f, "stopping"),
        }
    }
}

#[derive(Clone)]
pub struct Lifecycle {
    tx: watch::Sender<State>,
    // rx держится, чтобы канал не закрывался и `send` обновлял значение.
    #[allow(dead_code)]
    rx: watch::Receiver<State>,
}

impl Lifecycle {
    pub fn new(initial: State) -> Self {
        let (tx, rx) = watch::channel(initial);
        Self { tx, rx }
    }

    pub fn current(&self) -> State {
        *self.tx.borrow()
    }

    pub fn set(&self, state: State) {
        let old = self.current();
        if old != state {
            info!("lifecycle transition: {} -> {}", old, state);
            let _ = self.tx.send(state);
        }
    }
}

// ─────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifecycle_transitions() {
        let lc = Lifecycle::new(State::Initializing);
        assert_eq!(lc.current(), State::Initializing);
        lc.set(State::Active);
        assert_eq!(lc.current(), State::Active);
        lc.set(State::Active); // no-op (no log)
        assert_eq!(lc.current(), State::Active);
    }
}
