use super::*;
pub async fn command<
    State,
    Called: std::future::Future<Output = (State, Result<String, &'static str>)>,
>(
    anthropic_url: &str,
    anthropic_api_key: &str,
    anthropic_model: &str,
    system: &str,
    tools: &serde_json::Value,
    mut messages: Vec<serde_json::Value>,
    mut state: State,
    mut tool: impl FnMut(State, String, serde_json::Value) -> Called,
) -> Result<(State, String), &'static str> {
    let client = reqwest::Client::new();
    let mut turn = 0;
    loop {
        if turn == MAX_TURNS {
            return Err("the model did not finish within 8 turns");
        }
        turn += 1;
        let response = client
            .post([anthropic_url, "/v1/messages"].concat())
            .header("x-api-key", anthropic_api_key)
            .header("anthropic-version", ANTHROPIC_VERSION)
            .header("content-type", "application/json")
            .timeout(std::time::Duration::from_secs(TIMEOUT_SECONDS))
            .body(
                serde_json::json!(
                    { "model" : anthropic_model, "max_tokens" : MAX_TOKENS,
                    "cache_control" : { "type" : "ephemeral" }, "system" : system,
                    "tools" : tools, "messages" : messages }
                )
                    .to_string(),
            )
            .send()
            .await
            .map_err(|error| {
                tracing::Span::current()
                    .record("message", tracing::field::display(&error));
                "the model could not be reached"
            })?;
        let status = response.status();
        let body = response
            .bytes()
            .await
            .map_err(|error| {
                tracing::Span::current()
                    .record("message", tracing::field::display(&error));
                "the model's answer could not be read"
            })?;
        if !status.is_success() {
            tracing::Span::current()
                .record(
                    "message",
                    tracing::field::display(
                        format_args!("{status}: {}", String::from_utf8_lossy(& body)),
                    ),
                );
            return Err("the model refused the request");
        }
        let reply: serde_json::Value = serde_json::from_slice(&body)
            .map_err(|error| {
                tracing::Span::current()
                    .record("message", tracing::field::display(&error));
                "the model's answer is not JSON"
            })?;
        let content = match reply["content"].as_array() {
            Some(content) => content,
            None => return Err("the model's answer has no content"),
        };
        if reply["stop_reason"] != "tool_use" {
            if reply["stop_reason"] == "max_tokens" {
                return Err("the model's answer was cut off at the token limit");
            }
            let answer = content
                .iter()
                .filter_map(|block| block["text"].as_str())
                .collect::<Vec<_>>()
                .join("\n");
            if answer.contains('\0') {
                return Err("the model's answer holds a zero byte");
            }
            return Ok((state, answer));
        }
        let mut results = Vec::new();
        for block in content.iter().filter(|block| block["type"] == "tool_use") {
            let outcome = match block["name"].as_str() {
                Some(name) => {
                    let (kept, outcome) = tool(
                            state,
                            name.to_string(),
                            block["input"].clone(),
                        )
                        .await;
                    state = kept;
                    outcome
                }
                None => Err("the tool call has no name"),
            };
            results
                .push(
                    match outcome {
                        Ok(text) => {
                            serde_json::json!(
                                { "type" : "tool_result", "tool_use_id" : block["id"],
                                "content" : text }
                            )
                        }
                        Err(error) => {
                            serde_json::json!(
                                { "type" : "tool_result", "tool_use_id" : block["id"],
                                "content" : error, "is_error" : true }
                            )
                        }
                    },
                );
        }
        messages.push(serde_json::json!({ "role" : "assistant", "content" : content }));
        messages.push(serde_json::json!({ "role" : "user", "content" : results }));
    }
}
