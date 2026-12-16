use std::process::id as process_id;
use std::env;
use std::path::PathBuf;
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    thread,
};
use tokio::runtime::Builder;

use super::*;

fn fixture_download(
    client: &Client,
    file: &ModelFile,
    path: &Path,
    cancel: &AtomicBool,
    progress: &mut impl FnMut(u64),
) -> Result<()> {
    Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(download_async(client, file, path, cancel, progress))
}

static NEXT: AtomicU64 = AtomicU64::new(0);

fn fixture(status: &str, headers: &str, body: &[u8]) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/file", listener.local_addr().unwrap());
    let response = format!("HTTP/1.1 {status}\r\nConnection: close\r\n{headers}\r\n");
    let body = body.to_vec();
    let worker = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut byte = [0];
        while !request.ends_with(b"\r\n\r\n") {
            stream.read_exact(&mut byte).unwrap();
            request.push(byte[0]);
        }
        stream.write_all(response.as_bytes()).unwrap();
        stream.write_all(&body).unwrap();
        String::from_utf8(request).unwrap()
    });
    (url, worker)
}

fn file(url: String) -> ModelFile {
    ModelFile {
        url,
        path: "model.bin".into(),
        size: 6,
        sha256: hexadecimal(&Sha256::digest(b"abcdef")),
    }
}

fn path() -> PathBuf {
    let directory = env::temp_dir().join(format!(
        "zipeek-transfer-{}-{}",
        process_id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&directory).unwrap();
    directory.join("model.bin")
}

#[test]
fn validates_full_resume_range_and_object_size() {
    assert!(range_start("bytes 3-5/6", 3, 6));
    for header in [
        "bytes 0-5/6",
        "bytes 3-4/6",
        "bytes 3-5/*",
        "bytes 3-5/7",
        "bytes 9-5/6",
    ] {
        assert!(!range_start(header, 3, 6), "{header}");
    }
}

#[test]
fn resumes_only_matching_strong_etag_and_exact_range() {
    let (url, worker) = fixture(
        "206 Partial Content",
        "Content-Length: 3\r\nContent-Range: bytes 3-5/6\r\nETag: \"pinned\"\r\n",
        b"def",
    );
    let path = path();
    fs::write(&path, b"abc").unwrap();
    fs::write(path.with_extension("download-etag"), "\"pinned\"").unwrap();
    fixture_download(
        &Client::new(),
        &file(url),
        &path,
        &AtomicBool::new(false),
        &mut |_| {},
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"abcdef");
    let request = worker.join().unwrap().to_ascii_lowercase();
    assert!(request.contains("range: bytes=3-"));
    assert!(request.contains("if-range: \"pinned\""));
    fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn ignored_range_restarts_without_appending_old_bytes() {
    let (url, worker) = fixture(
        "200 OK",
        "Content-Length: 6\r\nETag: \"new\"\r\n",
        b"abcdef",
    );
    let path = path();
    fs::write(&path, b"abc").unwrap();
    fs::write(path.with_extension("download-etag"), "\"old\"").unwrap();
    fixture_download(
        &Client::new(),
        &file(url),
        &path,
        &AtomicBool::new(false),
        &mut |_| {},
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"abcdef");
    worker.join().unwrap();
    fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn invalid_resume_preserves_partial_file() {
    let (url, worker) = fixture(
        "206 Partial Content",
        "Content-Length: 3\r\nContent-Range: bytes 2-4/6\r\nETag: \"pinned\"\r\n",
        b"def",
    );
    let path = path();
    fs::write(&path, b"abc").unwrap();
    fs::write(path.with_extension("download-etag"), "\"pinned\"").unwrap();
    assert!(
        fixture_download(
            &Client::new(),
            &file(url),
            &path,
            &AtomicBool::new(false),
            &mut |_| {}
        )
        .is_err()
    );
    assert_eq!(fs::read(&path).unwrap(), b"abc");
    worker.join().unwrap();
    fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn rejects_corrupt_bytes_and_cancellation() {
    let (url, worker) = fixture("200 OK", "Content-Length: 6\r\n", b"badbad");
    let path = path();
    let asset = file(url);
    assert!(
        fixture_download(
            &Client::new(),
            &asset,
            &path,
            &AtomicBool::new(false),
            &mut |_| {}
        )
        .is_err()
    );
    assert!(matches!(
        verify(&path, &asset, &AtomicBool::new(true)),
        Err(DownloadError::Cancelled)
    ));
    worker.join().unwrap();
    fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn interrupted_response_keeps_partial_bytes_for_a_retry() {
    let (url, worker) = fixture(
        "200 OK",
        "Content-Length: 6\r\nETag: \"pinned\"\r\n",
        b"abc",
    );
    let path = path();
    assert!(
        fixture_download(
            &Client::new(),
            &file(url),
            &path,
            &AtomicBool::new(false),
            &mut |_| {}
        )
        .is_err()
    );
    worker.join().unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"abc");
    assert_eq!(
        fs::read_to_string(path.with_extension("download-etag")).unwrap(),
        "\"pinned\""
    );
    fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn wrong_length_is_rejected_before_replacing_partial_data() {
    let (url, worker) = fixture("200 OK", "Content-Length: 7\r\n", b"abcdefg");
    let path = path();
    fs::write(&path, b"abc").unwrap();
    assert!(
        fixture_download(
            &Client::new(),
            &file(url),
            &path,
            &AtomicBool::new(false),
            &mut |_| {}
        )
        .is_err()
    );
    worker.join().unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"abc");
    fs::remove_dir_all(path.parent().unwrap()).unwrap();
}
