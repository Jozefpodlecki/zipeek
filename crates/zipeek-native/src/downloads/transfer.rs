use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use tokio::runtime::Handle;

use reqwest::{
    Client, Response, StatusCode,
    header::{ACCEPT_ENCODING, CONTENT_RANGE, IF_RANGE, RANGE},
    redirect::Policy,
};
use sha2::{Digest, Sha256};

use super::{
    catalog::{ModelFile, https_url},
    error::{DownloadError, Result},
    storage,
};

pub fn client() -> Result<Client> {
    Ok(Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(24 * 60 * 60))
        .redirect(Policy::custom(|attempt| {
            let target = attempt.url();
            let previous = attempt.previous();
            let allowed = previous
                .first()
                .and_then(|url| url.host_str())
                .is_some_and(|origin| {
                    target.host_str() == Some(origin)
                        || origin == "huggingface.co"
                            && target.host_str().is_some_and(|host| {
                                host.ends_with(".huggingface.co") || host.ends_with(".hf.co")
                            })
                });
            if previous.len() >= 8
                || target.scheme() != "https"
                || !target.username().is_empty()
                || target.password().is_some()
                || !allowed
            {
                attempt.error("Untrusted model download redirect")
            } else {
                attempt.follow()
            }
        }))
        .build()?)
}

fn cancelled(cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Acquire) {
        Err(DownloadError::Cancelled)
    } else {
        Ok(())
    }
}

pub fn verify(path: &Path, file: &ModelFile, cancel: &AtomicBool) -> Result<()> {
    if storage::regular(path)? != Some(file.size) {
        return Err(DownloadError::Invalid(format!(
            "Incorrect size: {}",
            file.path
        )));
    }
    let mut input = File::open(path)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0u8; 1024 * 1024];
    loop {
        cancelled(cancel)?;
        let read = input.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hash.update(&buffer[..read]);
    }
    if hexadecimal(&hash.finalize()) != file.sha256.to_ascii_lowercase() {
        return Err(DownloadError::Invalid(format!(
            "Checksum verification failed: {}",
            file.path
        )));
    }
    Ok(())
}

pub fn hexadecimal(value: &[u8]) -> String {
    value.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn range_start(header: &str, offset: u64, size: u64) -> bool {
    let Some((range, total)) = header
        .strip_prefix("bytes ")
        .and_then(|s| s.split_once('/'))
    else {
        return false;
    };
    let Some((start, end)) = range.split_once('-') else {
        return false;
    };
    matches!((start.parse::<u64>(), end.parse::<u64>(), total.parse::<u64>()),
        (Ok(start), Ok(end), Ok(total)) if start == offset && end == size - 1 && total == size && start <= end)
}

fn read_etag(response: &Response) -> Option<String> {
    response
        .headers()
        .get("etag")
        .and_then(|s| s.to_str().ok())
        .filter(|s| s.starts_with('"') && s.ends_with('"') && s.len() <= 512)
        .map(str::to_owned)
}

pub fn download(
    client: &Client,
    file: &ModelFile,
    path: &Path,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64),
) -> Result<()> {
    https_url(&file.url)?;
    download_from(client, file, path, cancel, &mut progress)
}

fn download_from(
    client: &Client,
    file: &ModelFile,
    path: &Path,
    cancel: &AtomicBool,
    progress: &mut impl FnMut(u64),
) -> Result<()> {
    Handle::current().block_on(download_async(client, file, path, cancel, progress))
}

async fn download_async(
    client: &Client,
    file: &ModelFile,
    path: &Path,
    cancel: &AtomicBool,
    progress: &mut impl FnMut(u64),
) -> Result<()> {
    cancelled(cancel)?;
    let etag_path = path.with_extension("download-etag");
    let etag_size = storage::regular(&etag_path)?;
    let etag = if etag_size.is_some_and(|size| size <= 512) {
        fs::read_to_string(&etag_path)
            .ok()
            .filter(|s| s.starts_with('"') && s.ends_with('"'))
    } else {
        None
    };
    let existing = storage::regular(path)?.unwrap_or(0);
    let already_verified = if existing == file.size {
        match verify(path, file, cancel) {
            Ok(()) => true,
            Err(DownloadError::Cancelled) => return Err(DownloadError::Cancelled),
            Err(_) => false,
        }
    } else {
        false
    };
    if already_verified {
        progress(file.size);
        if etag_path.exists() {
            fs::remove_file(etag_path)?;
        }
        return Ok(());
    }
    let offset = if existing < file.size && etag.is_some() {
        existing
    } else {
        0
    };
    let mut request = client.get(&file.url).header(ACCEPT_ENCODING, "identity");
    if offset > 0 {
        request = request
            .header(RANGE, format!("bytes={offset}-"))
            .header(IF_RANGE, etag.as_deref().unwrap_or_default());
    }
    let mut response = request.send().await?;
    let append = response.status() == StatusCode::PARTIAL_CONTENT && offset > 0;
    if append {
        let range = response
            .headers()
            .get(CONTENT_RANGE)
            .and_then(|s| s.to_str().ok())
            .unwrap_or("");
        if !range_start(range, offset, file.size) || read_etag(&response) != etag {
            if etag_path.exists() {
                fs::remove_file(&etag_path)?;
            }
            return Err(DownloadError::Invalid(
                "Server returned an invalid resume range or changed object identity".into(),
            ));
        }
    } else if response.status() != StatusCode::OK {
        return Err(DownloadError::Network(format!(
            "HTTP {} while downloading {}",
            response.status().as_u16(),
            file.path
        )));
    }
    let mut received = if append { offset } else { 0 };
    if let Some(length) = response.content_length()
        && length != file.size - received
    {
        return Err(DownloadError::Invalid(format!(
            "Unexpected download length: {}",
            file.path
        )));
    }
    if let Some(etag) = read_etag(&response) {
        fs::write(&etag_path, etag)?;
    } else if etag_path.exists() {
        fs::remove_file(&etag_path)?;
    }
    let mut output = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(!append)
        .append(append)
        .open(path)?;
    let mut last = Instant::now();
    progress(received);
    loop {
        cancelled(cancel)?;
        let next = loop {
            tokio::select! {
                result = response.chunk() => break result?,
                _ = tokio::time::sleep(Duration::from_millis(100)) => cancelled(cancel)?,
            }
        };
        let Some(buffer) = next else {
            break;
        };
        let read = buffer.len();
        if read as u64 > file.size - received {
            return Err(DownloadError::Invalid(
                "Download exceeds the pinned size".into(),
            ));
        }
        output.write_all(&buffer)?;
        received += read as u64;
        if last.elapsed() >= Duration::from_millis(200) {
            progress(received);
            last = Instant::now();
        }
    }
    output.sync_all()?;
    progress(received);
    verify(path, file, cancel)?;
    if etag_path.exists() {
        fs::remove_file(etag_path)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "transfer_tests.rs"]
mod tests;
