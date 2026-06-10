use std::fmt;

pub(crate) type NodeId = usize;

pub(crate) const NIL: NodeId = usize::MAX;

// nodes sit in a Vec and point at each other by index instead of by reference
#[derive(Clone)]
pub(crate) struct Node {
    pub(crate) key: i32,
    pub(crate) value: i32,
    pub(crate) prev: NodeId,
    pub(crate) next: NodeId,
}

impl Node {
    pub(crate) fn new(key: i32, value: i32) -> Self {
        Node {
            key,
            value,
            prev: NIL,
            next: NIL,
        }
    }
}

impl fmt::Debug for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Node(key={}, value={})", self.key, self.value)
    }
}
