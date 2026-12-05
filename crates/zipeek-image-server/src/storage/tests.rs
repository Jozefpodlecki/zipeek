use super::*;
use std::env::temp_dir;
use std::fs;

#[tokio::test]
async fn metadata_conflict_leaves_existing_metadata_unchanged() {
    let dir = temp_dir().join(format!("zipeek-image-test-{}", Uuid::new_v4()));
    let store = ImageStore::new(dir.clone()).await.unwrap();
    let image = StoredImage {
        id: Uuid::new_v4(),
        media_type: "image/png".into(),
        prompt: "apple".into(),
        width: 512,
        height: 512,
    };
    let metadata = store.path(image.id, "json");
    fs::write(&metadata, b"existing metadata").unwrap();
    assert_eq!(
        store.put(&image, b"png").await.unwrap_err().kind(),
        ErrorKind::AlreadyExists
    );
    assert!(!store.path(image.id, "png").exists());
    assert_eq!(fs::read(metadata).unwrap(), b"existing metadata");
    fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn roundtrip_image_bytes() {
    let dir = temp_dir().join(format!("zipeek-image-test-{}", Uuid::new_v4()));
    let store = ImageStore::new(dir.clone()).await.unwrap();
    let image = StoredImage {
        id: Uuid::new_v4(),
        media_type: "image/svg+xml".into(),
        prompt: "apple".into(),
        width: 512,
        height: 512,
    };
    store.put(&image, b"<svg/>").await.unwrap();
    assert_eq!(store.get(image.id).await.unwrap().unwrap().1, b"<svg/>");
    assert!(store.get(Uuid::new_v4()).await.unwrap().is_none());
    let png = StoredImage {
        id: Uuid::new_v4(),
        media_type: "image/png".into(),
        prompt: "apple".into(),
        width: 512,
        height: 512,
    };
    store.put(&png, b"png-bytes").await.unwrap();
    assert_eq!(store.get(png.id).await.unwrap().unwrap().1, b"png-bytes");
    assert_eq!(
        store.put(&png, b"replacement").await.unwrap_err().kind(),
        ErrorKind::AlreadyExists
    );
    assert_eq!(store.get(png.id).await.unwrap().unwrap().1, b"png-bytes");
    tokio::fs::remove_dir_all(dir).await.unwrap();
}
