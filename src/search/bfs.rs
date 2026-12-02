use super::SearchOrder;
use std::collections::VecDeque;

pub struct BFS<T> {
    queue: VecDeque<T>,
}

impl<T> BFS<T> {
    #[inline]
    pub fn new() -> Self {
        BFS {
            queue: VecDeque::new(),
        }
    }

    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        BFS {
            queue: VecDeque::with_capacity(capacity),
        }
    }
}

impl<T> SearchOrder<T> for BFS<T> {
    #[inline]
    fn reset_order(&mut self) {
        self.queue.clear();
    }

    #[inline]
    fn push(&mut self, value: T) {
        self.queue.push_back(value);
    }

    #[inline]
    fn pop(&mut self) -> Option<T> {
        self.queue.pop_front()
    }
}
