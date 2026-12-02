use super::SearchOrder;

/// DFS is a glorified wrapper around a stack that makes it explicit that I'm doing DFS.
pub struct DFS<T> {
    stack: Vec<T>,
}

impl<T> DFS<T> {
    #[inline]
    pub fn new() -> Self {
        DFS { stack: Vec::new() }
    }

    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        DFS {
            stack: Vec::with_capacity(capacity),
        }
    }
}

impl<T> SearchOrder<T> for DFS<T> {
    #[inline]
    fn reset_order(&mut self) {
        self.stack.clear();
    }

    #[inline]
    fn push(&mut self, value: T) {
        self.stack.push(value);
    }

    #[inline]
    fn pop(&mut self) -> Option<T> {
        self.stack.pop()
    }
}
