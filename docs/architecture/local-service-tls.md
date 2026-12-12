# Managed local AI service TLS (R818 WIP)

## Transport contract

| Service | Managed endpoint |
| --- | --- |
| Language AI | `https://localhost:1430/v1/` |
| Images | `https://localhost:1431` |
| Speech | `https://localhost:8799` |
| Live STT | `wss://localhost:8799/v1/stt/live` |

All production listeners require TLS and loopback binding. Ports, API paths, model selection and payload contracts remain unchanged. Native clients use the locally verified CA and localhost hostname, and connect through loopback IPv4. Startup/readiness requires a successful verified HTTPS health response, not a TCP connection. This authenticates the server certificate, not the client or OS process identity; existing process ownership and origin restrictions remain necessary. Native external LM Studio configuration retains the separate existing restricted HTTP contract; no automatic managed HTTP fallback. Previous exact managed IPv4 default URLs normalize on read without a preferences schema change. Existing explicit external endpoints remain separate.

## Certificate lifecycle and trust

`zipeek-local-tls` owns preparation, validation and Rustls configuration. Development and packaged services share the existing per-user constrained CA, with separate service leaf files. Windows uses `%LOCALAPPDATA%/zipeek`; Linux uses absolute `$XDG_DATA_HOME/zipeek` or `$HOME/.local/share/zipeek`; macOS uses `$HOME/Library/Application Support/zipeek`. The CA is under `development-ca/ca.pem`; service certificate and private key are under `service-tls/localhost.pem` and `service-tls/localhost-key.pem`. Trunk continues using its existing `target/certificates` leaf. CA keys stay local; no certificate material is shipped. Generation is locked across processes, Unix private files/directories use restricted permissions, and the CA permits only localhost and the two explicit loopback IPs. Leaf renewal is checked on preparation and requires restarting affected listeners; CA expiry within 14 days requires explicit removal of old trust and CA replacement. Native clients verify against the local CA without importing an OS root. The browser/WebView requires the CA to be explicitly trusted. On Windows development use `cargo make trust-certificates` if it is not already trusted; on other platforms use the documented manual trust procedure. Packaged installations require explicit user trust of the public CA in the relevant browser/OS store. Startup never changes the trust store. No certificate verification bypass or bundled shared key.

## Transport deadlines and certificate recovery

Native service HTTP requests use `HttpRequest`, `Method` and `HttpResponse` in `zipeek-native/src/services/native_http/`. Request framing is validated before opening a socket; reserved framing headers cannot be overridden by callers. Response headers and chunk metadata are bounded separately from the body. The reader consumes fixed-length, chunked or close-delimited bodies incrementally and rejects ambiguous or invalid framing. It does not wait for EOF when a valid explicit body terminator is received. The separate standalone speech client retains its speech-specific HTTP decoding and content-type checks.

A shared `DeadlineSocket` applies the remaining monotonic request budget before each blocking read, write and flush, including Rustls handshake I/O. Native HTTP and standalone speech requests include CA lock acquisition, TCP connection and TLS handshakes in their request budget, with a maximum five-second individual connection and handshake allowance. Local CA reads use a bounded lock wait. Synchronous filesystem access and certificate parsing are not forcibly interruptible. The native TLS client configuration is reused when the currently validated CA DER is identical; a changed CA rebuilds the configuration. Expired or unreadable CA material never falls back to the cached configuration. The asynchronous TLS client retains its existing combined five-second connect/handshake deadline. Server handshake admission remains bounded and failed handshake completions are counted with rate-limited summary logging.

Certificate preparation waits at most 30 seconds for the shared generation lock. Interrupted leaf replacement can leave reserved `localhost*.pem.staging` files; the next locked preparation clears those staging files before validating or renewing the leaf. The leaf key and certificate are still individually replaced, not an atomic pair. An incomplete, expired or invalid CA remains a fail-closed condition requiring explicit trust repair. A renewed leaf takes effect only when the affected service is restarted. No automatic CA trust installation or certificate validation bypass has been added.

## Images and cross-origin isolation

Desktop IPC returns the canonical HTTPS image URL. The browser uses anonymous CORS image loading; approved local application origins receive the exact Access-Control-Allow-Origin and Vary: Origin headers. Unknown origins are rejected; no wildcard CORS or broad cross-origin resource permission. COOP/COEP remain unchanged. TLS alone does not remove cross-origin isolation requirements. Public GitHub Pages is not automatically granted access to local services. Browser local-network permissions and CA trust remain runtime requirements.

## Validation and rollout

Stop old independently started HTTP sidecars yourself; they cannot satisfy new TLS readiness and will not be adopted. Rebuild all three service binaries, the native host and frontend together (`cargo make desktop-dev-with-services` for development). No dictionary regeneration is required for TLS. Existing explicitly fixture-only placeholder image and AI HTTP servers on ephemeral ports support unrelated E2E fixtures; production binaries never select these fixture paths. Speech fixture and lifecycle tests use TLS; the focused image service test checks wrong-CA rejection, disallowed origin, generated PNG bytes and allowed CORS headers over TLS. Actual browser image decode under COEP, packaged certificate trust, TLS handshakes and compilation remain unverified in this limited-toolchain checkpoint. No tests executed. HTTP 429 from speech busy/session admission is a separate outstanding issue; no queue or retry changes.
