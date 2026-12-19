// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
//! Minimal read-only viewer bound to 127.0.0.1 (GET only, no uploads).

use std::net::SocketAddr;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::State;
use axum::http::{header, HeaderValue, Method, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Router;
use serde_json::Value;

use crate::report::{format_markdown, format_text};

const INDEX: &str = include_str!("../../../../blood_panel_dx/static/index.html");
const APP_JS: &str = include_str!("../../../../blood_panel_dx/static/app.js");
const STYLE: &str = include_str!("../../../../blood_panel_dx/static/style.css");

fn with_security(mut resp: Response) -> Response {
    let h = resp.headers_mut();
    h.insert(
        "Content-Security-Policy",
        HeaderValue::from_static(
            "default-src 'self'; script-src 'self'; style-src 'self'; frame-ancestors 'none'",
        ),
    );
    h.insert(
        "X-Content-Type-Options",
        HeaderValue::from_static("nosniff"),
    );
    h.insert("Referrer-Policy", HeaderValue::from_static("no-referrer"));
    h.insert("Cache-Control", HeaderValue::from_static("no-store"));
    h.insert("X-Frame-Options", HeaderValue::from_static("DENY"));
    resp
}

fn send(code: StatusCode, data: Vec<u8>, ctype: &'static str) -> Response {
    let mut resp = Response::new(Body::from(data));
    *resp.status_mut() = code;
    resp.headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(ctype));
    with_security(resp)
}

async fn handle(State(state): State<Arc<Value>>, req: Request<Body>) -> Response {
    if req.method() != Method::GET {
        return send(
            StatusCode::METHOD_NOT_ALLOWED,
            b"not found".to_vec(),
            "text/plain",
        );
    }
    let path = req.uri().path();
    if path == "/api/state" {
        let body = serde_json::to_vec(state.as_ref()).unwrap_or_else(|_| b"{}".to_vec());
        return send(StatusCode::OK, body, "application/json");
    }
    if path == "/" {
        return send(
            StatusCode::OK,
            INDEX.as_bytes().to_vec(),
            "text/html; charset=utf-8",
        );
    }
    if path == "/app.js" {
        return send(
            StatusCode::OK,
            APP_JS.as_bytes().to_vec(),
            "text/javascript; charset=utf-8",
        );
    }
    if path == "/style.css" {
        return send(
            StatusCode::OK,
            STYLE.as_bytes().to_vec(),
            "text/css; charset=utf-8",
        );
    }
    if let Some(rest) = path.strip_prefix("/report/") {
        if rest.ends_with(".md") || rest.ends_with(".txt") {
            let pid = urlencoding_decode(rest.rsplit_once('.').map(|(a, _)| a).unwrap_or(rest));
            if state.get("patients").and_then(|p| p.get(&pid)).is_some() {
                let body = if rest.ends_with(".md") {
                    format_markdown(state.as_ref(), Some(&pid), None)
                } else {
                    format_text(state.as_ref(), Some(&pid), None)
                };
                return send(
                    StatusCode::OK,
                    body.into_bytes(),
                    "text/plain; charset=utf-8",
                );
            }
        }
    }
    send(StatusCode::NOT_FOUND, b"not found".to_vec(), "text/plain")
}

fn urlencoding_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = &s[i + 1..i + 3];
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn router(state: Value) -> Router {
    Router::new().fallback(handle).with_state(Arc::new(state))
}

pub async fn serve(state: Value, port: u16) -> Result<SocketAddr, String> {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port))
        .await
        .map_err(|e| e.to_string())?;
    let addr = listener.local_addr().map_err(|e| e.to_string())?;
    let app = router(state);
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    Ok(addr)
}

pub fn serve_blocking(state: Value, port: u16) -> Result<(), String> {
    let rt = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    rt.block_on(async move {
        let addr = serve(state, port).await?;
        println!(
            "viewer: http://127.0.0.1:{}/  (Ctrl-C to stop)",
            addr.port()
        );
        tokio::signal::ctrl_c().await.map_err(|e| e.to_string())?;
        Ok(())
    })
}

// silence unused import if Method handling uses IntoResponse
#[allow(dead_code)]
fn _keep() {
    let _ = StatusCode::OK.into_response();
}
