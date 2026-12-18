use ara1815::{demo_result, grafico_svg, parse_input, plan, result_json};
use std::io::{Read, Write};
use std::net::TcpListener;

const PORT: u16 = 18150;
const PAGINA: &str = include_str!("pagina.html");

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = if code == 200 { "OK" } else if code == 400 { "Bad Request" } else { "Not Found" };
    let msg = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, status, ctype, body.len(), body
    );
    let _ = stream.write_all(msg.as_bytes());
}

fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1");
    println!("ARA 1815 Jet Lag Planner at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        let mut header_end = None;
        let mut content_length = 0usize;
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    if header_end.is_none() {
                        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            header_end = Some(pos + 4);
                            let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                            for line in head.lines() {
                                if let Some(v) = line.strip_prefix("content-length:") {
                                    content_length = v.trim().parse().unwrap_or(0);
                                }
                            }
                        }
                    }
                    if let Some(end) = header_end {
                        if buf.len() >= end + content_length {
                            break;
                        }
                    }
                }
                Err(_) => break,
            }
        }
        let text = String::from_utf8_lossy(&buf).to_string();
        let mut parts = text.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.lines().next().unwrap_or("").split_whitespace();
        let method = line.next().unwrap_or("");
        let path = line.next().unwrap_or("");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
            ("GET", "/api/health") => respond(&mut stream, 200, "application/json",
                "{\"ok\":true,\"agente\":\"ara1815\",\"porta\":18150}"),
            ("GET", "/api/demo") => respond(&mut stream, 200, "application/json", &result_json(&demo_result())),
            ("POST", "/api/plan") => match parse_input(body).and_then(|i| plan(&i)) {
                Ok(r) => respond(&mut stream, 200, "application/json", &result_json(&r)),
                Err(e) => respond(&mut stream, 400, "application/json",
                    &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
            },
            _ => respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}"),
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1815 1.0.0"),
        "demo" => println!("{}", result_json(&demo_result())),
        "plan" => {
            let file = match args.get(2) {
                Some(f) => f,
                None => {
                    eprintln!("usage: ara1815 plan <file.json>");
                    std::process::exit(2);
                }
            };
            let src = std::fs::read_to_string(file).expect("read input file");
            match parse_input(&src).and_then(|i| plan(&i)) {
                Ok(r) => println!("{}", result_json(&r)),
                Err(e) => {
                    eprintln!("{}", e);
                    std::process::exit(1);
                }
            }
        }
        "grafico" => {
            let file = match args.get(2) {
                Some(f) => f,
                None => {
                    eprintln!("usage: ara1815 grafico <file.svg>");
                    std::process::exit(2);
                }
            };
            std::fs::write(file, grafico_svg()).expect("write chart");
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | plan <file.json> | grafico <file.svg> | serve | --version");
            std::process::exit(2);
        }
    }
}
