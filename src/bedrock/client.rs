use aws_sdk_bedrockruntime::error::ProvideErrorMetadata;
use aws_sdk_bedrockruntime::primitives::Blob;

pub struct BedrockClient;

impl BedrockClient {
    pub async fn call_bedrock(
        prompt: String,
        files: Vec<(String, String)>,
    ) -> Result<(String, u32, u32), Box<dyn std::error::Error>> {
        let config = aws_config::load_defaults(aws_config::BehaviorVersion::latest()).await;
        let client = aws_sdk_bedrockruntime::Client::new(&config);

        let mut full_prompt = prompt;
        if !files.is_empty() {
            let file_contents: Vec<String> = files
                .iter()
                .map(|(name, content)| format!("{name}: {content}"))
                .collect();
            full_prompt = format!(
                "Files attached:\n{}\n\nUser: {}",
                file_contents.join("\n"),
                full_prompt
            );
        }

        let body = serde_json::json!({
            "anthropic_version": "bedrock-2023-05-31",
            "max_tokens": 4000,
            "messages": [{"role": "user", "content": full_prompt}]
        });

        let response = client
            .invoke_model()
            .model_id("us.anthropic.claude-3-5-sonnet-20241022-v2:0")
            .content_type("application/json")
            .body(Blob::new(body.to_string()))
            .send()
            .await
            .map_err(|e| {
                if let Some(service_err) = e.as_service_error() {
                    format!(
                        "Bedrock service error: {} - {}",
                        service_err.code().unwrap_or("Unknown"),
                        service_err.message().unwrap_or("No message")
                    )
                } else {
                    format!("Bedrock request failed: {e:#}")
                }
            })?;

        let response_body: serde_json::Value = serde_json::from_slice(response.body.as_ref())
            .map_err(|e| format!("Failed to parse response JSON: {e}"))?;

        if let Some(error) = response_body.get("error") {
            return Err(format!("Bedrock returned error: {error}").into());
        }

        let content = response_body["content"][0]["text"]
            .as_str()
            .unwrap_or("No response content found")
            .to_string();

        // Extract token usage
        let input_tokens =
            u32::try_from(response_body["usage"]["input_tokens"].as_u64().unwrap_or(0))
                .unwrap_or(0);
        let output_tokens = u32::try_from(
            response_body["usage"]["output_tokens"]
                .as_u64()
                .unwrap_or(0),
        )
        .unwrap_or(0);

        Ok((content, input_tokens, output_tokens))
    }
}
