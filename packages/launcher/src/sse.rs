//! Streaming de tokens Server-Sent Events (SSE) con cola de inferencia (`Semaphore`) hacia el navegador.

use std::convert::Infallible;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::{Stream, StreamExt};
use rag_engine::SearchResult;
use serde_json::{Value, json};
use tokio::sync::{Semaphore, mpsc};

/// Guardián RAII para el contador atómico de peticiones esperando turno en la cola de inferencia.
/// Garantiza que el contador siempre se decremente aunque el cliente corte la conexión mientras espera.
pub struct QueueWaitGuard {
    counter: Arc<AtomicUsize>,
    active: bool,
}

impl QueueWaitGuard {
    pub fn enter(counter: Arc<AtomicUsize>) -> (Self, usize) {
        let position = counter.fetch_add(1, Ordering::SeqCst).saturating_add(1);
        (
            Self {
                counter,
                active: true,
            },
            position,
        )
    }

    pub fn finish(&mut self) {
        if self.active {
            self.counter.fetch_sub(1, Ordering::SeqCst);
            self.active = false;
        }
    }
}

impl Drop for QueueWaitGuard {
    fn drop(&mut self) {
        self.finish();
    }
}

/// Resultado de parsear una línea individual del flujo SSE de `llama-server`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LlamaSseLine {
    Ignore,
    Token(String),
    Done,
    UpstreamError(String),
}

/// Parsea una línea SSE emitida por `/v1/chat/completions` (`stream: true`) de `llama-server`.
pub fn parse_llama_sse_line(raw_line: &str) -> LlamaSseLine {
    let trimmed = raw_line.trim();
    if trimmed.is_empty() || trimmed.starts_with(':') || trimmed.starts_with("event:") {
        return LlamaSseLine::Ignore;
    }

    let Some(rest) = trimmed.strip_prefix("data:") else {
        return LlamaSseLine::Ignore;
    };

    let data = rest.trim();
    if data.is_empty() {
        return LlamaSseLine::Ignore;
    }

    if data == "[DONE]" {
        return LlamaSseLine::Done;
    }

    let Ok(parsed) = serde_json::from_str::<Value>(data) else {
        return LlamaSseLine::Ignore;
    };

    if let Some(err_val) = parsed.get("error") {
        let msg = err_val
            .get("message")
            .and_then(Value::as_str)
            .or_else(|| err_val.as_str())
            .unwrap_or("Error reportado por llama-server durante el stream");
        return LlamaSseLine::UpstreamError(msg.to_string());
    }

    if let Some(content) = parsed
        .pointer("/choices/0/delta/content")
        .and_then(Value::as_str)
        && !content.is_empty()
    {
        return LlamaSseLine::Token(content.to_string());
    }

    LlamaSseLine::Ignore
}

/// Crea una respuesta SSE inmediata con un único evento `error` (ej. `MissingAssets` o validación).
pub fn sse_single_error(
    error_message: String,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let (tx, rx) = mpsc::channel::<Result<Event, Infallible>>(2);
    tokio::spawn(async move {
        let payload = json!({ "error": error_message }).to_string();
        let _ = tx
            .send(Ok(Event::default().event("error").data(payload)))
            .await;
    });
    receiver_to_sse(rx)
}

/// Inicia el proxy SSE hacia `llama-server` respetando la cola de concurrencia (`Semaphore` de 1 turno).
///
/// - Si el motor está ocupado atendiendo a otro cliente LAN, emite primero un evento `queue`
///   con la posición en cola (`position`) antes de adquirir el turno.
/// - Una vez obtenido el permiso, emite `sources`, los deltas `token` y el resumen `done`.
pub fn spawn_llama_sse_proxy(
    http_client: reqwest::Client,
    engine_chat_url: String,
    upstream_payload: Value,
    sources: Vec<SearchResult>,
    inference_semaphore: Arc<Semaphore>,
    waiting_in_queue: Arc<AtomicUsize>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let (tx, rx) = mpsc::channel::<Result<Event, Infallible>>(64);

    // Intentar adquirir turno de forma inmediata antes de encolar para preservar orden exacto de llegada.
    let immediate_permit = Arc::clone(&inference_semaphore).try_acquire_owned().ok();
    let queued_ticket = if immediate_permit.is_none() {
        Some(QueueWaitGuard::enter(Arc::clone(&waiting_in_queue)))
    } else {
        None
    };

    tokio::spawn(async move {
        let _held_permit = match immediate_permit {
            Some(permit) => permit,
            None => {
                let (mut wait_guard, position) = match queued_ticket {
                    Some(ticket) => ticket,
                    None => QueueWaitGuard::enter(Arc::clone(&waiting_in_queue)),
                };

                let queue_json = json!({
                    "position": position,
                    "message": "Esperando turno en el motor..."
                })
                .to_string();

                if tx
                    .send(Ok(Event::default().event("queue").data(queue_json)))
                    .await
                    .is_err()
                {
                    return;
                }

                let acquired = tokio::select! {
                    _ = tx.closed() => {
                        tracing::info!(position, "Cliente canceló mientras esperaba turno en cola LAN");
                        return;
                    }
                    res = Arc::clone(&inference_semaphore).acquire_owned() => res,
                };

                wait_guard.finish();

                match acquired {
                    Ok(permit) => permit,
                    Err(_) => {
                        let _ = tx
                            .send(Ok(Event::default().event("error").data(
                                json!({ "error": "Cola de inferencia cerrada." }).to_string(),
                            )))
                            .await;
                        return;
                    }
                }
            }
        };

        // 1. Emitir fuentes RAG verificadas al iniciar nuestro turno real
        let sources_json = serde_json::to_string(&sources).unwrap_or_else(|_| "[]".to_string());
        if tx
            .send(Ok(Event::default().event("sources").data(sources_json)))
            .await
            .is_err()
        {
            return;
        }

        let started = Instant::now();

        let response = tokio::select! {
            _ = tx.closed() => {
                tracing::debug!("Cliente canceló el stream antes de recibir cabecera de llama-server");
                return;
            }
            res = http_client.post(&engine_chat_url).json(&upstream_payload).send() => {
                match res {
                    Ok(resp) => resp,
                    Err(err) => {
                        let msg = format!(
                            "No se pudo conectar con llama-server ({engine_chat_url}): {err}"
                        );
                        let _ = tx
                            .send(Ok(Event::default()
                                .event("error")
                                .data(json!({ "error": msg }).to_string())))
                            .await;
                        return;
                    }
                }
            }
        };

        if !response.status().is_success() {
            let code = response.status().as_u16();
            let detail = response.text().await.unwrap_or_default();
            let msg = format!("llama-server devolvió HTTP {code}: {detail}");
            let _ = tx
                .send(Ok(Event::default()
                    .event("error")
                    .data(json!({ "error": msg }).to_string())))
                .await;
            return;
        }

        let mut byte_stream = response.bytes_stream();
        let mut line_buf: Vec<u8> = Vec::with_capacity(512);
        let mut tokens: u64 = 0;
        let mut ttft_ms: Option<u64> = None;
        let mut reached_done = false;

        while !reached_done {
            tokio::select! {
                _ = tx.closed() => {
                    tracing::info!(tokens_emitidos = tokens, "Stream SSE detenido por el operador");
                    return;
                }
                maybe_chunk = byte_stream.next() => {
                    match maybe_chunk {
                        Some(Ok(bytes)) => {
                            line_buf.extend_from_slice(&bytes);

                            while let Some(nl_pos) = line_buf.iter().position(|&b| b == b'\n') {
                                let raw_bytes: Vec<u8> = line_buf.drain(..=nl_pos).collect();
                                let line_str = String::from_utf8_lossy(&raw_bytes);

                                match parse_llama_sse_line(&line_str) {
                                    LlamaSseLine::Ignore => {}
                                    LlamaSseLine::Token(delta) => {
                                        if ttft_ms.is_none() {
                                            ttft_ms = Some(
                                                u64::try_from(started.elapsed().as_millis())
                                                    .unwrap_or(u64::MAX),
                                            );
                                        }
                                        tokens = tokens.saturating_add(1);
                                        let token_json = json!({ "content": delta }).to_string();
                                        if tx
                                            .send(Ok(Event::default().event("token").data(token_json)))
                                            .await
                                            .is_err()
                                        {
                                            return;
                                        }
                                    }
                                    LlamaSseLine::UpstreamError(err_msg) => {
                                        let _ = tx
                                            .send(Ok(Event::default()
                                                .event("error")
                                                .data(json!({ "error": err_msg }).to_string())))
                                            .await;
                                        return;
                                    }
                                    LlamaSseLine::Done => {
                                        reached_done = true;
                                        break;
                                    }
                                }
                            }
                        }
                        Some(Err(err)) => {
                            let msg = format!("Fallo leyendo stream de llama-server: {err}");
                            let _ = tx
                                .send(Ok(Event::default()
                                    .event("error")
                                    .data(json!({ "error": msg }).to_string())))
                                .await;
                            return;
                        }
                        None => break,
                    }
                }
            }
        }

        if !reached_done && !line_buf.is_empty() {
            let line_str = String::from_utf8_lossy(&line_buf);
            if let LlamaSseLine::Token(delta) = parse_llama_sse_line(&line_str) {
                if ttft_ms.is_none() {
                    ttft_ms =
                        Some(u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX));
                }
                tokens = tokens.saturating_add(1);
                let token_json = json!({ "content": delta }).to_string();
                let _ = tx
                    .send(Ok(Event::default().event("token").data(token_json)))
                    .await;
            }
        }

        let elapsed = started.elapsed();
        let elapsed_ms = u64::try_from(elapsed.as_millis())
            .unwrap_or(u64::MAX)
            .max(1);
        let ttft_final = ttft_ms.unwrap_or(elapsed_ms);
        let secs = elapsed.as_secs_f64();
        let tok_per_sec = if secs > 0.001 && tokens > 0 {
            #[allow(clippy::cast_precision_loss)]
            let raw_tps = (tokens as f64) / secs;
            (raw_tps * 100.0).round() / 100.0
        } else {
            0.0
        };

        let done_json = json!({
            "tokens": tokens,
            "ttft_ms": ttft_final,
            "elapsed_ms": elapsed_ms,
            "tok_per_sec": tok_per_sec
        })
        .to_string();

        let _ = tx
            .send(Ok(Event::default().event("done").data(done_json)))
            .await;
    });

    receiver_to_sse(rx)
}

fn receiver_to_sse(
    rx: mpsc::Receiver<Result<Event, Infallible>>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let stream = futures_util::stream::unfold(rx, |mut receiver| async move {
        receiver.recv().await.map(|item| (item, receiver))
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_llama_server_sse_lines_accurately() {
        assert_eq!(parse_llama_sse_line(""), LlamaSseLine::Ignore);
        assert_eq!(parse_llama_sse_line(": keep-alive"), LlamaSseLine::Ignore);
        assert_eq!(
            parse_llama_sse_line(r#"data: {"choices":[{"delta":{"role":"assistant"}}]}"#),
            LlamaSseLine::Ignore
        );
        assert_eq!(
            parse_llama_sse_line(r#"data: {"choices":[{"delta":{"content":"Hervir"}}]}"#),
            LlamaSseLine::Token("Hervir".to_string())
        );
        assert_eq!(
            parse_llama_sse_line(r#"data: {"choices":[{"delta":{"content":" agua"}}]}"#),
            LlamaSseLine::Token(" agua".to_string())
        );
        assert_eq!(
            parse_llama_sse_line(r#"data: {"choices":[{"delta":{},"finish_reason":"stop"}]}"#),
            LlamaSseLine::Ignore
        );
        assert_eq!(parse_llama_sse_line("data: [DONE]\r\n"), LlamaSseLine::Done);
        assert_eq!(
            parse_llama_sse_line(r#"data: {"error":{"message":"context exceeded"}}"#),
            LlamaSseLine::UpstreamError("context exceeded".to_string())
        );
    }
}
