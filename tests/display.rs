use lru_cache::LruCache;

#[test]
fn display_shows_lru_to_mru_order() {
    let mut cache = LruCache::new(3).unwrap();
    cache.put(1, 1);
    cache.put(2, 2);
    cache.put(3, 3);
    assert_eq!(cache.to_string(), "LruCache([1:1 → 2:2 → 3:3], capacity=3)");
}

#[test]
fn display_after_access_reorders() {
    let mut cache = LruCache::new(3).unwrap();
    cache.put(1, 1);
    cache.put(2, 2);
    cache.put(3, 3);
    cache.get(1);
    assert_eq!(cache.to_string(), "LruCache([2:2 → 3:3 → 1:1], capacity=3)");
}

#[test]
fn display_empty_cache() {
    let cache = LruCache::new(2).unwrap();
    assert_eq!(cache.to_string(), "LruCache([], capacity=2)");
}

#[test]
fn debug_matches_display() {
    let mut cache = LruCache::new(2).unwrap();
    cache.put(7, 70);
    assert_eq!(format!("{cache:?}"), cache.to_string());
}
