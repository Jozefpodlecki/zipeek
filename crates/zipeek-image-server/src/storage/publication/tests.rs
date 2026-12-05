use super::*;
use std::env::temp_dir;

async fn store() -> (PathBuf, ImageStore, StoredImage) {
    let directory = temp_dir().join(format!("zipeek-publication-test-{}", Uuid::new_v4()));
    let store = ImageStore::new(directory.clone()).await.unwrap();
    let image = StoredImage {
        id: Uuid::new_v4(),
        media_type: "image/png".into(),
        prompt: "apple".into(),
        width: 512,
        height: 512,
    };
    (directory, store, image)
}

fn stage(store: &ImageStore, image: &StoredImage) -> StagedImage {
    let directory = store.root.join(format!("{PENDING_PREFIX}{}", image.id));
    fs::create_dir(&directory).unwrap();
    let staged = StagedImage::new(directory);
    staged.prepare(image, b"image bytes").unwrap();
    staged
}

#[tokio::test]
async fn ready_stage_is_recovered_before_or_after_image_publication() {
    for already_published in [false, true] {
        let (directory, store, image) = store().await;
        let staged = stage(&store, &image);
        if already_published {
            fs::hard_link(&staged.image, store.path(image.id, "png")).unwrap();
        }
        assert!(store.get(image.id).await.unwrap().is_none());
        let restarted = ImageStore::new(directory.clone()).await.unwrap();
        let (metadata, data) = restarted.get(image.id).await.unwrap().unwrap();
        assert_eq!(metadata.id, image.id);
        assert_eq!(data, b"image bytes");
        assert!(!staged.directory.exists());
        fs::remove_dir_all(directory).unwrap();
    }
}

#[tokio::test]
async fn published_stage_cleanup_does_not_replace_record() {
    let (directory, store, image) = store().await;
    let staged = stage(&store, &image);
    staged
        .publish(&store, &image, PublicationMode::Fresh)
        .unwrap();
    let restarted = ImageStore::new(directory.clone()).await.unwrap();
    assert_eq!(
        restarted.get(image.id).await.unwrap().unwrap().1,
        b"image bytes"
    );
    assert!(!staged.directory.exists());
    fs::remove_dir_all(directory).unwrap();
}

#[tokio::test]
async fn incomplete_stage_remains_unpublished() {
    let (directory, store, image) = store().await;
    let incomplete = stage(&store, &image);
    fs::remove_file(&incomplete.ready).unwrap();
    let restarted = ImageStore::new(directory.clone()).await.unwrap();
    assert!(restarted.get(image.id).await.unwrap().is_none());
    assert!(incomplete.directory.exists());
    fs::remove_dir_all(directory).unwrap();
}

#[tokio::test]
async fn conflicting_stage_remains_unpublished() {
    let (directory, store, image) = store().await;
    let conflicting = stage(&store, &image);
    fs::write(store.path(image.id, "png"), b"different bytes").unwrap();
    let restarted = ImageStore::new(directory.clone()).await.unwrap();
    assert!(restarted.get(image.id).await.unwrap().is_none());
    assert_eq!(
        fs::read(store.path(image.id, "png")).unwrap(),
        b"different bytes"
    );
    assert!(conflicting.directory.exists());
    fs::remove_dir_all(directory).unwrap();
}

#[tokio::test]
async fn concurrent_writers_cannot_replace_a_committed_record() {
    let (directory, first, image) = store().await;
    let second = ImageStore::new(directory.clone()).await.unwrap();
    let (left, right) = tokio::join!(
        first.put(&image, b"first"),
        second.put(&image, b"second"),
    );
    assert_ne!(left.is_ok(), right.is_ok());
    let expected: &[u8] = if left.is_ok() { b"first" } else { b"second" };
    assert_eq!(first.get(image.id).await.unwrap().unwrap().1, expected);
    assert_eq!(
        left.err().or_else(|| right.err()).unwrap().kind(),
        ErrorKind::AlreadyExists
    );
    fs::remove_dir_all(directory).unwrap();
}

#[tokio::test]
async fn missing_staged_metadata_rolls_back_the_image_link() {
    let (directory, store, image) = store().await;
    let staged = stage(&store, &image);
    fs::remove_file(&staged.metadata).unwrap();
    let error = staged
        .publish(&store, &image, PublicationMode::Fresh)
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert!(!store.path(image.id, "png").exists());
    assert!(store.get(image.id).await.unwrap().is_none());
    fs::remove_dir_all(directory).unwrap();
}

#[tokio::test]
async fn stage_with_wrong_metadata_identity_is_retained() {
    let (directory, store, image) = store().await;
    let staged = stage(&store, &image);
    let other = StoredImage {
        id: Uuid::new_v4(),
        ..image.clone()
    };
    fs::write(&staged.metadata, serde_json::to_vec_pretty(&other).unwrap()).unwrap();
    let restarted = ImageStore::new(directory.clone()).await.unwrap();
    assert!(restarted.get(image.id).await.unwrap().is_none());
    assert!(restarted.get(other.id).await.unwrap().is_none());
    assert!(staged.directory.exists());
    fs::remove_dir_all(directory).unwrap();
}

#[tokio::test]
async fn duplicate_id_with_different_media_type_is_rejected() {
    let (directory, store, image) = store().await;
    store.put(&image, b"image bytes").await.unwrap();
    let duplicate = StoredImage {
        media_type: "image/svg+xml".to_owned(),
        ..image.clone()
    };
    let error = store.put(&duplicate, b"<svg/>").await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::AlreadyExists);
    assert!(!store.path(image.id, "svg").exists());
    assert_eq!(store.get(image.id).await.unwrap().unwrap().1, b"image bytes");
    fs::remove_dir_all(directory).unwrap();
}
