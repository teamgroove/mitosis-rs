//! HTTP service on Wasmer Edge via WCGI.
//!
//! All logic lives in [`api::route`] and is therefore also testable natively.
//! `main` is only the thin WCGI shell: unpack the request, call the route,
//! write the JSON response.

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
