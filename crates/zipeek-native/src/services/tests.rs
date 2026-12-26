use super::registry::*;
use super::{
    NativeServices, ServiceError, health::*, managed_child::ContainedChild, output::OutputTail,
    registry::*,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
use std::time::Instant;
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    process::{Command, Stdio},
    sync::Arc,
    thread,
};
use zipeek_local_tls::{TlsFixture, service::*};

#[test]
fn service_error_serialization_keeps_category() {
    let missing = ServiceError::ExecutableMissing("missing binary".into());
    assert_eq!(
        serde_json::to_value(missing).expect("serialize"),
        serde_json::json!({"kind": "executable_missing", "details": "missing binary"})
    );
    assert_eq!(
        serde_json::to_value(ServiceError::RegistryUnavailable).expect("serialize"),
        serde_json::json!({"kind": "registry_unavailable"})
    );
}

#[test]
fn clearing_one_service_selection_removes_cached_paths_and_preserves_other_services() {
    let services = NativeServices::default();
    services
        .configure_models(
            "ai",
            HashMap::from([("ZIPEEK_AI_MODEL_PATH".into(), PathBuf::from("chosen.gguf"))]),
        )
        .unwrap();
    services
        .configure_models(
            "speech",
            HashMap::from([(
                "ZIPEEK_CANDLE_STT_MODEL".into(),
                PathBuf::from("model.safetensors"),
            )]),
        )
        .unwrap();
    services.configure_models("ai", HashMap::new()).unwrap();
    let models = services.0.models.lock().unwrap();
    assert!(!models.contains_key("ZIPEEK_AI_MODEL_PATH"));
    assert!(models.contains_key("ZIPEEK_CANDLE_STT_MODEL"));
}

#[test]
fn known_service_names_and_loopback_addresses() {
    for kind in ServiceKey::ALL {
        assert_eq!(ServiceKey::parse(kind.name()), Ok(kind));
        assert!(kind.address().ip().is_loopback());
    }
    assert!(ServiceKey::parse("../server").is_err());
}

#[test]
fn empty_registry_rejects_unowned_services() {
    let services = NativeServices::default();
    assert!(services.stop_blocking("ai").is_err());
    assert!(services.stop_blocking("image").is_err());
    assert!(services.stop_blocking("speech").is_err());
}

#[test]
fn clones_share_one_registry_owner() {
    let services = NativeServices::default();
    let clone = services.clone();
    assert!(Arc::ptr_eq(&services.0, &clone.0));
    assert_eq!(
        clone.status_blocking("speech").unwrap().service,
        ServiceKind::Speech
    );
}

#[test]
fn occupied_external_port_is_not_owned_or_stopped() {
    let address = ServiceKey::parse("image").unwrap().address();
    let Ok(listener) = TcpListener::bind(address) else {
        return;
    };
    let services = NativeServices::default();
    assert!(services.start_blocking("image").is_err());
    let failure = services.status_blocking("image").unwrap().failure.unwrap();
    assert_eq!(failure.kind, ServiceFailureKind::Start);
    assert!(failure.details.contains("Port"));
    assert_eq!(
        services.status_blocking("image").unwrap().failure,
        Some(failure)
    );
    assert!(services.stop_blocking("image").is_err());
    services
        .shutdown()
        .expect("shutdown leaves external listener alone");
    assert!(TcpStream::connect_timeout(&address, HEALTH_TIMEOUT).is_ok());
    drop(listener);
}

#[test]
fn non_health_http_response_is_not_readiness() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
    let address = listener.local_addr().expect("listener address");
    let fixture = TlsFixture::new().expect("isolated TLS");
    let tls = fixture.server.clone();
    let worker = thread::spawn(move || {
        let (socket, _) = listener.accept().expect("accept connection");
        socket.set_read_timeout(Some(HEALTH_TIMEOUT)).unwrap();
        socket.set_write_timeout(Some(HEALTH_TIMEOUT)).unwrap();
        let mut stream = tls.wrap(socket).unwrap();
        let mut request = [0; 256];
        let _ = stream.read(&mut request);
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 16\r\n\r\n{\"status\":\"bad\"}")
            .expect("write response");
        stream.flush().unwrap();
        stream.conn.send_close_notify();
        stream.flush().unwrap();
    });
    assert!(!health_ready_with_tls(
        ServiceKey::parse("image").unwrap(),
        address,
        fixture.client.clone()
    ));
    worker.join().expect("join worker");
}

#[test]
fn speech_tls_health_identity_is_accepted() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
    let address = listener.local_addr().expect("listener address");
    let fixture = TlsFixture::new().expect("isolated TLS");
    let tls = fixture.server.clone();
    let worker = thread::spawn(move || {
        let (socket, _) = listener.accept().expect("accept connection");
        socket.set_read_timeout(Some(HEALTH_TIMEOUT)).unwrap();
        socket.set_write_timeout(Some(HEALTH_TIMEOUT)).unwrap();
        let mut stream = tls.wrap(socket).unwrap();
        let mut request = [0; 256];
        let _ = stream.read(&mut request);
        write_health(&mut stream, ServiceKind::Speech);
        stream.flush().unwrap();
        stream.conn.send_close_notify();
        stream.flush().unwrap();
    });
    assert!(health_ready_with_tls(
        ServiceKey::parse("speech").unwrap(),
        address,
        fixture.client.clone()
    ));
    worker.join().expect("join worker");
}

#[test]
fn shutdown_reaps_only_owned_children() {
    #[cfg(windows)]
    let mut command = {
        let mut command = Command::new("powershell");
        command.args(["-NoProfile", "-Command", "Start-Sleep -Seconds 30"]);
        command
    };
    #[cfg(not(windows))]
    let mut command = {
        let mut command = Command::new("sleep");
        command.arg("30");
        command
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let child = ContainedChild::spawn(command).expect("spawn owned test child");
    let services = NativeServices::default();
    services.lock().expect("registry").processes.insert(
        ServiceKey::parse("image").unwrap(),
        ManagedProcess::test_child(child),
    );
    services.shutdown().expect("shutdown owned children");
    assert!(services.lock().expect("registry").processes.is_empty());
}

#[test]
fn shutdown_rejects_new_service_starts() {
    let services = NativeServices::default();
    services.begin_shutdown();
    assert!(matches!(
        services.start_blocking("image"),
        Err(ServiceError::StateTransition(_))
    ));
    assert!(matches!(
        services.launch(ServiceKey::parse("image").unwrap(), 0),
        Err(ServiceError::StateTransition(_))
    ));
    services.shutdown().expect("empty shutdown");
    services.shutdown().expect("repeated shutdown");
}

#[test]
fn valid_health_response_is_readiness() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
    let address = listener.local_addr().expect("listener address");
    let fixture = TlsFixture::new().expect("isolated TLS");
    let tls = fixture.server.clone();
    let worker = thread::spawn(move || {
        let (socket, _) = listener.accept().expect("accept connection");
        socket.set_read_timeout(Some(HEALTH_TIMEOUT)).unwrap();
        socket.set_write_timeout(Some(HEALTH_TIMEOUT)).unwrap();
        let mut stream = tls.wrap(socket).unwrap();
        let mut request = [0; 256];
        let _ = stream.read(&mut request);
        write_health(&mut stream, ServiceKind::Image);
        stream.flush().unwrap();
        stream.conn.send_close_notify();
        stream.flush().unwrap();
    });
    assert!(health_ready_with_tls(
        ServiceKey::parse("image").unwrap(),
        address,
        fixture.client.clone()
    ));
    worker.join().expect("join worker");
}

#[test]
fn healthy_external_service_is_reused_without_claiming_ownership() {
    let address = ServiceKey::parse("image").unwrap().address();
    let Ok(listener) = TcpListener::bind(address) else {
        return;
    };
    let fixture = TlsFixture::new().expect("isolated TLS");
    let tls = fixture.server.clone();
    let worker = thread::spawn(move || {
        let (socket, _) = listener.accept().expect("health probe");
        socket.set_read_timeout(Some(HEALTH_TIMEOUT)).unwrap();
        socket.set_write_timeout(Some(HEALTH_TIMEOUT)).unwrap();
        let mut stream = tls.wrap(socket).unwrap();
        let mut request = [0; 256];
        let _ = stream.read(&mut request);
        write_health(&mut stream, ServiceKind::Image);
        stream.flush().unwrap();
        stream.conn.send_close_notify();
        stream.flush().unwrap();
    });
    let services = NativeServices::default();
    *services.0.test_tls.lock().unwrap() = Some(fixture.client.clone());
    let status = services
        .start_blocking("image")
        .expect("healthy external is reusable");
    assert_eq!(status.phase, ServicePhase::External);
    assert!(status.healthy);
    assert!(!status.owned);
    worker.join().expect("health probe worker");
}

#[test]
fn contained_child_captures_both_output_streams() {
    #[cfg(windows)]
    let mut command = {
        let mut command = Command::new("cmd.exe");
        command.args([
            "/D",
            "/C",
            "echo output-marker & echo error-marker 1>&2 & exit /b 7",
        ]);
        command
    };
    #[cfg(not(windows))]
    let mut command = {
        let mut command = Command::new("sh");
        command.args(["-c", "echo output-marker; echo error-marker >&2; exit 7"]);
        command
    };
    command.stdin(Stdio::null());
    let output = OutputTail::attach(&mut command).expect("attach output capture");
    let mut child =
        ManagedChild::Spawned(ContainedChild::spawn(command).expect("spawn contained child"));
    let deadline = Instant::now() + Duration::from_secs(5);
    assert!(
        matches!(child.wait_until(deadline).expect("wait for child"), ProcessExit::Known(status) if status.code() == Some(7))
    );
    let details = output.describe_exit("fixture failure".into());
    assert!(details.contains("output-marker"), "{details}");
    assert!(details.contains("error-marker"), "{details}");
}

#[test]
fn start_preflight_failure_is_retained_in_status() {
    let services = NativeServices::default();
    services
        .record_start_preflight_failure(
            "speech",
            &ServiceError::ProcessFailure("fixture model resolution failed".into()),
        )
        .unwrap();
    for _ in 0..2 {
        let failure = services.status_blocking("speech").unwrap().failure.unwrap();
        assert_eq!(failure.kind, ServiceFailureKind::Start);
        assert_eq!(failure.details, "fixture model resolution failed");
    }
}

fn write_health(stream: &mut impl Write, kind: ServiceKind) {
    let health = ServiceControl::new(kind, "fixture").unwrap().health();
    let body = serde_json::to_vec(&health).unwrap();
    write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
    stream.write_all(&body).unwrap();
}

#[test]
fn legacy_and_wrong_service_health_are_rejected() {
    for body in [
        b"ok".to_vec(),
        br#"{"status":"ok"}"#.to_vec(),
        serde_json::to_vec(
            &ServiceControl::new(ServiceKind::Ai, "fixture")
                .unwrap()
                .health(),
        )
        .unwrap(),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let fixture = TlsFixture::new().unwrap();
        let tls = fixture.server.clone();
        let worker = thread::spawn(move || {
            let (socket, _) = listener.accept().unwrap();
            socket.set_read_timeout(Some(HEALTH_TIMEOUT)).unwrap();
            socket.set_write_timeout(Some(HEALTH_TIMEOUT)).unwrap();
            let mut stream = tls.wrap(socket).unwrap();
            let mut request = [0; 512];
            let _ = stream.read(&mut request);
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )
            .unwrap();
            stream.write_all(&body).unwrap();
            stream.flush().unwrap();
            stream.conn.send_close_notify();
            stream.flush().unwrap();
        });
        assert!(!health_ready_with_tls(
            ServiceKey::Image,
            address,
            fixture.client.clone()
        ));
        worker.join().unwrap();
    }
}
