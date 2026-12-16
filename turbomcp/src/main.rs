//! A hello-world MCP server whose tool returns `structuredContent`
//! and advertises a matching `outputSchema`.

use schemars::JsonSchema;
use serde::Serialize;
use turbomcp::{Json, prelude::*};

// Tool output. The derived schema becomes the tool's `outputSchema`, including
// the doc comments.
/// A greeting and who it was for.
#[derive(Debug, Serialize, JsonSchema)]
struct HelloResponse {
    /// The full greeting.
    message: String,
    /// The name that was greeted.
    name: String,
    /// Number of characters in the greeting.
    length: usize,
}

#[derive(Clone)]
struct HelloServer;

#[server(name = "hello-turbomcp", version = "0.1.0")]
impl HelloServer {
    // Returning `Json<T>` is what fills `structuredContent` and `outputSchema`.
    // The `inputSchema` comes from the function's own parameters.
    #[tool(description = "Say hello and return the greeting as structured JSON")]
    async fn hello(
        &self,
        #[description("Who to greet. Defaults to \"world\".")] name: Option<String>,
    ) -> McpResult<Json<HelloResponse>> {
        let name = name.unwrap_or_else(|| "world".to_string());
        let message = format!("Hello, {name}!");
        Ok(Json(HelloResponse {
            length: message.chars().count(),
            message,
            name,
        }))
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // stdout carries the protocol, so any logging must go to stderr.
    HelloServer.run_stdio().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use turbomcp::client::ClientBuilder;

    #[tokio::test]
    async fn hello_returns_structured_content_and_schema() -> anyhow::Result<()> {
        let client = turbomcp::testing::connect(
            HelloServer.into_server(),
            ClientBuilder::new("test", "0.1.0"),
        )
        .await?;

        let tools = client.list_tools().await?;
        let schema = serde_json::to_value(&tools.tools[0].output_schema)?;
        assert_eq!(schema["type"], "object");
        assert_eq!(schema["required"], json!(["message", "name", "length"]));

        let result = client
            .call_tool("hello")
            .arguments(json!({ "name": "Ferris" }))
            .await?;
        assert_eq!(
            result.structured_content,
            Some(json!({ "message": "Hello, Ferris!", "name": "Ferris", "length": 14 }))
        );
        Ok(())
    }
}
