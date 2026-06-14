use std::collections::HashMap;
use std::fmt;

use crate::error::CapacityError;
use crate::node::{NIL, Node, NodeId};

const HEAD: NodeId = 0;
const TAIL: NodeId = 1;

pub struct LruCache {
    capacity: usize,
    map: HashMap<i32, NodeId>,
    nodes: Vec<Node>,
}

impl LruCache {
    pub fn new(capacity: usize) -> Result<Self, CapacityError> {
        if capacity == 0 {
            return Err(CapacityError);
        }

        let mut nodes = Vec::with_capacity(capacity + 2);
        // dummy head and tail, so linking never has to check for a missing neighbour
        nodes.push(Node::new(0, 0));
        nodes.push(Node::new(0, 0));
        nodes[HEAD].next = TAIL;
        nodes[TAIL].prev = HEAD;

        Ok(LruCache {
            capacity,
            map: HashMap::with_capacity(capacity),
            nodes,
        })
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    fn detach(&mut self, id: NodeId) {
        let (prev, next) = (self.nodes[id].prev, self.nodes[id].next);
        self.nodes[prev].next = next;
        self.nodes[next].prev = prev;
        self.nodes[id].prev = NIL;
        self.nodes[id].next = NIL;
    }

    fn attach_to_tail(&mut self, id: NodeId) {
        let prev = self.nodes[TAIL].prev;
        self.nodes[prev].next = id;
        self.nodes[id].prev = prev;
        self.nodes[id].next = TAIL;
        self.nodes[TAIL].prev = id;
    }

    fn move_to_tail(&mut self, id: NodeId) {
        self.detach(id);
        self.attach_to_tail(id);
    }

    pub fn get(&mut self, key: i32) -> Option<i32> {
        let id = *self.map.get(&key)?;
        self.move_to_tail(id);
        Some(self.nodes[id].value)
    }

    pub fn put(&mut self, key: i32, value: i32) {
        if let Some(&id) = self.map.get(&key) {
            self.nodes[id].value = value;
            self.move_to_tail(id);
            return;
        }

        let id = if self.map.len() == self.capacity {
            // full, so drop the least recently used entry and reuse its slot
            let lru = self.nodes[HEAD].next;
            self.detach(lru);
            let evicted_key = self.nodes[lru].key;
            self.map.remove(&evicted_key);
            self.nodes[lru] = Node::new(key, value);
            lru
        } else {
            self.nodes.push(Node::new(key, value));
            self.nodes.len() - 1
        };

        self.attach_to_tail(id);
        self.map.insert(key, id);
    }

    fn iter(&self) -> impl Iterator<Item = &Node> + '_ {
        let mut cur = self.nodes[HEAD].next;
        std::iter::from_fn(move || {
            if cur == TAIL {
                return None;
            }
            let node = &self.nodes[cur];
            cur = node.next;
            Some(node)
        })
    }
}

impl fmt::Display for LruCache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LruCache([")?;
        for (i, node) in self.iter().enumerate() {
            if i > 0 {
                f.write_str(" → ")?;
            }
            write!(f, "{}:{}", node.key, node.value)?;
        }
        write!(f, "], capacity={})", self.capacity)
    }
}

impl fmt::Debug for LruCache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
