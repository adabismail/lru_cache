use lru_cache::LruCache;

const RESET: &str = "\x1b[0m";
const GREEN: &str = "\x1b[92m";
const RED: &str = "\x1b[91m";
const CYAN: &str = "\x1b[96m";
const YELLOW: &str = "\x1b[93m";
const BOLD: &str = "\x1b[1m";

enum Op {
    Put(i32, i32),
    Get(i32),
}

use Op::{Get, Put};

fn run(label: &str, capacity: usize, ops: &[Op]) {
    let rule = "─".repeat(55);
    println!("\n{BOLD}{CYAN}{rule}{RESET}");
    println!("{BOLD}{CYAN}  {label}{RESET}");
    println!("{BOLD}{CYAN}{rule}{RESET}");

    let mut cache = LruCache::new(capacity).expect("demo capacities are positive");
    println!("  Initialized  LruCache(capacity={capacity})\n");

    for op in ops {
        match *op {
            Put(key, value) => {
                cache.put(key, value);
                println!("  {YELLOW}put({key}, {value}){RESET}  →  {cache}");
            }
            Get(key) => {
                let (color, shown) = match cache.get(key) {
                    Some(value) => (GREEN, value),
                    None => (RED, -1),
                };
                println!("  {YELLOW}get({key}){RESET}     →  {color}{shown}{RESET}   {cache}");
            }
        }
    }

    println!();
}

fn main() {
    run(
        "LeetCode Example (capacity = 2)",
        2,
        &[
            Put(1, 1),
            Put(2, 2),
            Get(1),
            Put(3, 3),
            Get(2),
            Put(4, 4),
            Get(1),
            Get(3),
            Get(4),
        ],
    );

    run(
        "Update Refreshes Usage Order (capacity = 2)",
        2,
        &[
            Put(1, 10),
            Put(2, 20),
            Put(1, 99),
            Put(3, 30),
            Get(2),
            Get(1),
            Get(3),
        ],
    );

    run(
        "Capacity = 1 Edge Case",
        1,
        &[Put(1, 100), Get(1), Put(2, 200), Get(1), Get(2)],
    );

    run(
        "Eviction Chain (capacity = 3)",
        3,
        &[
            Put(1, 10),
            Put(2, 20),
            Put(3, 30),
            Get(1),
            Put(4, 40),
            Get(2),
            Put(5, 50),
            Get(3),
            Get(1),
            Get(4),
            Get(5),
        ],
    );

    println!("{BOLD}All demos complete.{RESET}\n");
}
