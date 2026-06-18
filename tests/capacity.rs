use lru_cache::{CapacityError, LruCache};

#[test]
fn capacity_one() {
    let mut cache = LruCache::new(1).unwrap();
    cache.put(1, 1);
    assert_eq!(cache.get(1), Some(1));
    cache.put(2, 2);
    assert_eq!(cache.get(1), None);
    assert_eq!(cache.get(2), Some(2));
}

#[test]
fn capacity_one_repeated_updates() {
    let mut cache = LruCache::new(1).unwrap();
    cache.put(1, 1);
    cache.put(1, 2);
    cache.put(1, 3);
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.get(1), Some(3));
}

#[test]
fn size_never_exceeds_capacity() {
    let cap = 5;
    let mut cache = LruCache::new(cap).unwrap();
    for i in 0..20 {
        cache.put(i, i);
        assert!(cache.len() <= cap);
    }
    assert_eq!(cache.len(), cap);
}

#[test]
fn zero_capacity_is_rejected() {
    assert_eq!(LruCache::new(0).err(), Some(CapacityError));
}

#[test]
fn capacity_error_message() {
    assert_eq!(
        CapacityError.to_string(),
        "Capacity must be a positive integer."
    );
}
