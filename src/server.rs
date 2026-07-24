use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

// ── HTML page the browser receives ───────────────────────────────────
fn get_page(filename: &str) -> String {
     
    // Create a path to the desired file
    let path = Path::new(filename);
    let display = path.display();

    // Open the path in read-only mode, returns `io::Result<File>`
    let mut file = match File::open(&path) {
        Err(why) => panic!("couldn't open {}: {}", display, why),
        Ok(file) => file,
    };

    // Read the file contents into a string, returns `io::Result<usize>`
    let mut s = String::new();
    match file.read_to_string(&mut s) {
        Err(why) => panic!("couldn't read {}: {}", display, why),
        Ok(_) => return s,

    }

}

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
        http_response("200 OK", "text/html; charset=utf-8", &get_page("homepage.html"))
    } else if request_line.starts_with("GET /api/server") {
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
