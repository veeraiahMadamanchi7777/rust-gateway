use super::Fixture;
use gw_core::ports::BlobStore;

async fn stored(blobs: &dyn BlobStore, key: &str) -> Option<Vec<u8>> {
    blobs.get(key).await.unwrap()
}

pub async fn round_trip(f: &Fixture) {
    let blobs = f.stores.blobs.as_ref();
    let key = "acme/apis/weather/1.zip";
    assert_eq!(stored(blobs, key).await, None);
    assert!(!blobs.delete(key).await.unwrap());

    let bytes: Vec<u8> = (0..=255u8).cycle().take(70_000).collect();
    blobs.put(key, bytes.clone()).await.unwrap();
    assert_eq!(stored(blobs, key).await, Some(bytes));
    blobs.put(key, b"smaller".to_vec()).await.unwrap();
    assert_eq!(stored(blobs, key).await, Some(b"smaller".to_vec()));
    blobs.put("empty", Vec::new()).await.unwrap();
    assert_eq!(stored(blobs, "empty").await, Some(Vec::new()));
    delete_once(blobs, key).await;
}

async fn delete_once(blobs: &dyn BlobStore, key: &str) {
    assert!(blobs.delete(key).await.unwrap());
    assert_eq!(stored(blobs, key).await, None);
    assert!(!blobs.delete(key).await.unwrap());
}

pub async fn unusual_keys_round_trip(f: &Fixture) {
    let blobs = f.stores.blobs.as_ref();
    let keys = [
        "../../escape",
        "..",
        "a/b",
        "a",
        "a%2Fb",
        "/abs/path",
        "sp ace*?é",
    ];
    for key in keys {
        blobs.put(key, key.as_bytes().to_vec()).await.unwrap();
    }
    for key in keys {
        assert_eq!(
            stored(blobs, key).await,
            Some(key.as_bytes().to_vec()),
            "key {key:?}"
        );
    }
    assert!(blobs.delete("a/b").await.unwrap());
    assert!(stored(blobs, "a").await.is_some());
    assert!(stored(blobs, "a%2Fb").await.is_some());
}
