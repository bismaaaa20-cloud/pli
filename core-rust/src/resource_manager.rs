use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use crate::{CodeBoostError, Result};

#[derive(Clone)]
pub struct ResourceManager {
    active: Arc<AtomicUsize>,
    max_parallel: usize,
}

pub struct TaskPermit {
    active: Arc<AtomicUsize>,
}

impl ResourceManager {
    pub fn new(max_parallel: usize) -> Result<Self> {
        if max_parallel == 0 {
            return Err(CodeBoostError::new("max_parallel must be greater than zero"));
        }
        Ok(Self { active: Arc::new(AtomicUsize::new(0)), max_parallel })
    }

    pub fn try_acquire(&self) -> Result<TaskPermit> {
        let mut current = self.active.load(Ordering::Acquire);
        loop {
            if current >= self.max_parallel {
                return Err(CodeBoostError::new("Resource limit reached; retry after an active task finishes"));
            }
            match self.active.compare_exchange_weak(
                current, current + 1, Ordering::AcqRel, Ordering::Acquire
            ) {
                Ok(_) => return Ok(TaskPermit { active: Arc::clone(&self.active) }),
                Err(actual) => current = actual,
            }
        }
    }

    pub fn active_tasks(&self) -> usize {
        self.active.load(Ordering::Acquire)
    }
}

impl Drop for TaskPermit {
    fn drop(&mut self) {
        self.active.fetch_sub(1, Ordering::AcqRel);
    }
}
