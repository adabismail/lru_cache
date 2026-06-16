use lru_cache::LruCache;

#[test]
fn get_missing_key_returns_none() {
    let mut cache = LruCache::new(2).unwrap();
    assert_eq!(cache.get(1), None);
}

#[test]
fn put_and_get() {
    let mut cache = LruCache::new(2).unwrap();
    cache.put(1, 10);
    assert_eq!(cache.get(1), Some(10));
}

#[test]
fn put_updates_existing_key() {
    let mut cache = LruCache::new(2).unwrap();
    cache.put(1, 10);
    cache.put(1, 99);
    assert_eq!(cache.get(1), Some(99));
    assert_eq!(cache.len(), 1);
}

#[test]
fn multiple_keys() {
    let mut cache = LruCache::new(3).unwrap();
    cache.put(1, 10);
    cache.put(2, 20);
    cache.put(3, 30);
    assert_eq!(cache.get(1), Some(10));
    assert_eq!(cache.get(2), Some(20));
    assert_eq!(cache.get(3), Some(30));
}

#[test]
fn new_cache_is_empty() {
    let cache = LruCache::new(2).unwrap();
    assert!(cache.is_empty());
    assert_eq!(cache.len(), 0);
    assert_eq!(cache.capacity(), 2);
}
