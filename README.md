# LRU Cache

LRU cache in Rust (LeetCode 146). `get` and `put` both run in O(1).

A `HashMap` maps each key to a node, and the nodes form a doubly linked list
stored in a `Vec`, ordered from least to most recently used. When the cache is
full, `put` evicts the node at the front and reuses its slot.

## Run

```
cargo run
cargo test
```

## Results

### Demo Output
![Demo](screenshots/demo_output1.png)
![Demo](screenshots/demo_output2.png)

### Test Results
![Tests](screenshots/cargo1.png)
![Tests](screenshots/cargo2.png)
