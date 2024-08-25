use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Clone, Debug)]
pub struct CancellationToken {
    state: Arc<AtomicBool>,
}

impl CancellationToken {
    #[must_use]
    pub fn cancelled(&self) -> bool {
        self.state.load(Ordering::Acquire)
    }
}

#[derive(Clone, Debug, Default)]
pub struct CancellationSource {
    state: Arc<AtomicBool>,
}

impl CancellationSource {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn token(&self) -> CancellationToken {
        CancellationToken {
            state: Arc::clone(&self.state),
        }
    }

    pub fn cancel(&self) {
        self.state.store(true, Ordering::Release);
    }
}
