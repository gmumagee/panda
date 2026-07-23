use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

// ── HTML page the browser receives ───────────────────────────────────
const PAGE: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Rust API Server</title>
  <style>
    body { font-family: sans-serif; max-width: 600px; margin: 80px auto; padding: 0 1rem; }
    h1   { color: #b7410e; }
    code { background: #f4f4f4; padding: 2px 6px; border-radius: 4px; }
  </style>
</head>
<body>
  <h1>🦀 Rust HTTP Server</h1>
  <p>Your request reached the server successfully.</p>
  <p>This page was served by a pure <code>std</code> Rust TCP server — no frameworks.</p>
</body>
</html>"#;

// ── Build a valid HTTP/1.1 response ──────────────────────────────────
fn http_response(status: &str, content_type: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {len}\r\n\
         Connection: close\r\n\
         \r\n\
         {body}",
        status       = status,
        content_type = content_type,
        len          = body.len(),
        body         = body,
    )
}

// ── Handle a single connection ────────────────────────────────────────
fn handle(mut stream: TcpStream) {
    let reader = BufReader::new(&stream);

    // Read only the request line (first line) — enough to route
    let request_line = reader
        .lines()
        .next()
        .and_then(|l| l.ok())
        .unwrap_or_default();

    println!("→ {request_line}");

    // Simple routing: GET / → page, anything else → 404
    let response = if request_line.starts_with("GET / ") || request_line.starts_with("GET /index") {
        http_response("200 OK", "text/html; charset=utf-8", PAGE)
    } else if request_line.starts_with("GET /api/hello") {
        http_response("200 OK", "application/json", r#"{"message":"hello from Rust!"}"#)
    } else {
        http_response("404 Not Found", "text/plain", "404 Not Found")
    };

    if let Err(e) = stream.write_all(response.as_bytes()) {
        eprintln!("Write error: {e}");
    }
}

// ── Main: bind and accept in a loop ──────────────────────────────────
fn main() {
    let addr = "192.168.1.181:7878";
    let listener = TcpListener::bind(addr).expect("Failed to bind");
    println!("Listening on http://{addr}");
    println!("Open http://{addr} in your browser");

    for stream in listener.incoming() {
        match stream {
            Ok(s)  => handle(s),
            Err(e) => eprintln!("Connection error: {e}"),
        }
    }
}
