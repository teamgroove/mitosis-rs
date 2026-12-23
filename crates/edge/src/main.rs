//! HTTP service on Wasmer Edge, deployed as a WASIX HTTP server (proxy mode).
//!
//! History: the first attempt used WCGI (`cgi` crate, `wasm32-wasip1`). The Edge WCGI runner
//! did not deliver any CGI environment variables (no `REQUEST_METHOD`, no `PATH_INFO`; the
//! `cgi` crate panicked with `InvalidUri(Empty)`), and the official WCGI example was down
//! with the same `workload_failure` — so the service moved to WASIX + axum, which is the
//! documented "Rust HTTP server" path and keeps one instance for many requests.
//!
//! All logic lives in [`api::route`] and is therefore also testable natively.
//! `main` is only the HTTP shell: unpack the request, call the route, write the JSON response.

mod api;

use axum::{
    body::{Body, Bytes},
    http::{Method, Uri},
    response::Response,
    Router,
};

async fn handle(method: Method, uri: Uri, body: Bytes) -> Response {
    let (status, payload) =
        api::route(method.as_str(), uri.path(), &String::from_utf8_lossy(&body));
    Response::builder()
        .status(status)
        .header("content-type", "application/json; charset=utf-8")
        .body(Body::from(payload))
        .expect("response builder")
}

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(80);
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let app = Router::new().fallback(handle);
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind listener");
    eprintln!("mitosis-api listening on http://{addr}");
    axum::serve(listener, app).await.expect("serve");
}
