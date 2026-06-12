use std::collections::HashMap;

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
}
