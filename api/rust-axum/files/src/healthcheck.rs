//! The `--healthcheck` flag: a dependency-free probe of `/health`, used by the
//! container HEALTHCHECK (the runtime image has no curl).

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(2);

/// Turns a listen address (SERVER_ADDR, e.g. ":8080") into the "host:port" the
/// probe connects to. Wildcard hosts map to 127.0.0.1.
pub fn target(addr: &str) -> Result<String, String> {
    let (host, port) = addr
        .rsplit_once(':')
        .ok_or_else(|| format!("SERVER_ADDR {addr:?} has no port"))?;
    if port.is_empty() {
        return Err(format!("SERVER_ADDR {addr:?} has no port"));
    }
    let host = match host {
        "" | "0.0.0.0" | "[::]" | "::" => "127.0.0.1",
        h => h,
    };
    Ok(format!("{host}:{port}"))
}

/// GETs /health over a raw HTTP/1.0 connection; Ok only on a 200 answer
/// within a couple of seconds.
pub fn probe(target: &str) -> Result<(), String> {
    let addr = target
        .to_socket_addrs()
        .map_err(|e| format!("{target}: {e}"))?
        .next()
        .ok_or_else(|| format!("{target}: no address"))?;
    let mut stream =
        TcpStream::connect_timeout(&addr, TIMEOUT).map_err(|e| format!("{target}: {e}"))?;
    stream
        .set_read_timeout(Some(TIMEOUT))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(TIMEOUT))
        .map_err(|e| e.to_string())?;
    stream
        .write_all(format!("GET /health HTTP/1.0\r\nHost: {target}\r\n\r\n").as_bytes())
        .map_err(|e| format!("{target}: {e}"))?;
    let mut buf = Vec::new();
    // HTTP/1.0: the server closes the connection after the response. A read
    // timeout after the status line has arrived is fine.
    let _ = stream.take(512).read_to_end(&mut buf);
    let head = String::from_utf8_lossy(&buf);
    let status = head.lines().next().unwrap_or_default();
    if status.split_whitespace().nth(1) == Some("200") {
        Ok(())
    } else {
        Err(format!("{target}/health returned {status:?}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{router, AppState};
    use crate::item::MemoryStore;
    use std::sync::Arc;

    #[test]
    fn target_maps_wildcards() {
        assert_eq!(target(":8080").unwrap(), "127.0.0.1:8080");
        assert_eq!(target("0.0.0.0:9090").unwrap(), "127.0.0.1:9090");
        assert_eq!(target("[::]:8080").unwrap(), "127.0.0.1:8080");
    }

    #[test]
    fn target_keeps_explicit_host() {
        assert_eq!(target("10.1.2.3:8080").unwrap(), "10.1.2.3:8080");
        assert_eq!(target("localhost:3000").unwrap(), "localhost:3000");
    }

    #[test]
    fn target_rejects_missing_port() {
        assert!(target("localhost").is_err());
        assert!(target("localhost:").is_err());
        assert!(target("").is_err());
    }

    #[tokio::test]
    async fn probe_ok_against_live_router() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let app = router(
            AppState {
                items: Arc::new(MemoryStore::new()),
                cache: Arc::new(crate::cache::Cache::memory()),
                service: "svc".into(),
            },
            &[],
        );
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let t = addr.to_string();
        tokio::task::spawn_blocking(move || probe(&t))
            .await
            .unwrap()
            .unwrap();
    }

    #[test]
    fn probe_fails_on_closed_port() {
        let port = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            l.local_addr().unwrap().port()
        };
        assert!(probe(&format!("127.0.0.1:{port}")).is_err());
    }
}
