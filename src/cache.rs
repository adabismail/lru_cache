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

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_links_consistent(cache: &LruCache) {
        let forward: Vec<NodeId> = {
            let mut ids = Vec::new();
            let mut cur = cache.nodes[HEAD].next;
            while cur != TAIL {
                ids.push(cur);
                cur = cache.nodes[cur].next;
            }
            ids
        };
        let mut backward: Vec<NodeId> = {
            let mut ids = Vec::new();
            let mut cur = cache.nodes[TAIL].prev;
            while cur != HEAD {
                ids.push(cur);
                cur = cache.nodes[cur].prev;
            }
            ids
        };
        backward.reverse();

        assert_eq!(forward, backward);
        assert_eq!(forward.len(), cache.map.len());
        for id in forward {
            assert_eq!(cache.map[&cache.nodes[id].key], id);
        }
    }

    #[test]
    fn arena_never_grows_past_capacity_plus_sentinels() {
        let mut cache = LruCache::new(3).unwrap();
        for i in 0..100 {
            cache.put(i, i);
            assert!(cache.nodes.len() <= cache.capacity + 2);
        }
    }

    #[test]
    fn links_stay_consistent_under_mixed_operations() {
        let mut cache = LruCache::new(4).unwrap();
        for i in 0..50 {
            cache.put(i % 7, i);
            cache.get((i * 3) % 7);
            assert_links_consistent(&cache);
        }
    }

    #[test]
    fn detached_node_has_nil_links() {
        let mut cache = LruCache::new(2).unwrap();
        cache.put(1, 1);
        let id = cache.map[&1];
        cache.detach(id);
        assert_eq!(cache.nodes[id].prev, NIL);
        assert_eq!(cache.nodes[id].next, NIL);
    }

    #[test]
    fn node_debug_format() {
        assert_eq!(format!("{:?}", Node::new(1, 10)), "Node(key=1, value=10)");
    }
}
