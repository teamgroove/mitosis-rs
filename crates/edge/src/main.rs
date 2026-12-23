//! HTTP-Dienst auf Wasmer Edge über WCGI.
//!
//! Die gesamte Logik liegt in [`api::route`] und ist damit auch nativ testbar.
//! `main` ist nur die dünne WCGI-Hülle: Request entpacken, Route aufrufen,
//! JSON-Antwort schreiben.

mod api;

fn main() {
    cgi::handle(|request: cgi::Request| -> cgi::Response {
        let method = request.method().as_str();
        let path = request.uri().path();
        let body = String::from_utf8_lossy(request.body());
        let (status, body) = api::route(method, path, &body);
        cgi::binary_response(
            status,
            Some("application/json; charset=utf-8"),
            body.into_bytes(),
        )
    });
}
