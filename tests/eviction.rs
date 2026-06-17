use lru_cache::LruCache;

#[test]
fn lru_evicted_on_overflow() {
    let mut cache = LruCache::new(2).unwrap();
    cache.put(1, 1);
    cache.put(2, 2);
    cache.put(3, 3);
    assert_eq!(cache.get(1), None);
    assert_eq!(cache.get(2), Some(2));
    assert_eq!(cache.get(3), Some(3));
}

#[test]
fn get_refreshes_usage_order() {
    let mut cache = LruCache::new(2).unwrap();
    cache.put(1, 1);
    cache.put(2, 2);
    cache.get(1);
    cache.put(3, 3);
    assert_eq!(cache.get(2), None);
    assert_eq!(cache.get(1), Some(1));
    assert_eq!(cache.get(3), Some(3));
}

#[test]
fn put_update_refreshes_usage_order() {
    let mut cache = LruCache::new(2).unwrap();
    cache.put(1, 1);
    cache.put(2, 2);
    cache.put(1, 100);
    cache.put(3, 3);
    assert_eq!(cache.get(2), None);
    assert_eq!(cache.get(1), Some(100));
    assert_eq!(cache.get(3), Some(3));
}

#[test]
fn eviction_chain() {
    let mut cache = LruCache::new(3).unwrap();
    for i in 1..=5 {
        cache.put(i, i * 10);
    }
    assert_eq!(cache.get(1), None);
    assert_eq!(cache.get(2), None);
    assert_eq!(cache.get(3), Some(30));
    assert_eq!(cache.get(4), Some(40));
    assert_eq!(cache.get(5), Some(50));
}

#[test]
fn missed_get_does_not_change_order() {
    let mut cache = LruCache::new(2).unwrap();
    cache.put(1, 1);
    cache.put(2, 2);
    assert_eq!(cache.get(9), None);
    cache.put(3, 3);
    assert_eq!(cache.get(1), None);
    assert_eq!(cache.get(2), Some(2));
}
