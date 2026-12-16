//! A hello-world MCP server whose tool returns `structuredContent`
//! and advertises a matching `outputSchema`.

use rmcp::{
    Json, ServerHandler, ServiceExt, handler::server::wrapper::Parameters, tool, tool_handler,
    tool_router, transport::stdio,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Tool input. The derived schema becomes the tool's `inputSchema`.
#[derive(Debug, Deserialize, JsonSchema)]
struct HelloRequest {
    /// Who to greet. Defaults to "world".
    name: Option<String>,
}

/// Tool output. The derived schema becomes the tool's `outputSchema`.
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

#[tool_router]
impl HelloServer {
    // Returning `Json<T>` is what fills `structuredContent` and `outputSchema`.
    #[tool(description = "Say hello and return the greeting as structured JSON")]
    fn hello(
        &self,
        Parameters(HelloRequest { name }): Parameters<HelloRequest>,
    ) -> Json<HelloResponse> {
        let name = name.unwrap_or_else(|| "world".to_string());
        let message = format!("Hello, {name}!");
        Json(HelloResponse {
            length: message.chars().count(),
            message,
            name,
        })
    }
}

#[tool_handler(name = "hello-rmcp", version = "0.1.0")]
impl ServerHandler for HelloServer {}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // stdout carries the protocol, so any logging must go to stderr.
    let service = HelloServer.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rmcp::model::CallToolRequestParams;
    use serde_json::json;

    #[tokio::test]
    async fn hello_returns_structured_content_and_schema() -> anyhow::Result<()> {
        let (server_io, client_io) = tokio::io::duplex(4096);
        let server = tokio::spawn(async move {
            HelloServer.serve(server_io).await?.waiting().await?;
            anyhow::Ok(())
        });
        let client = ().serve(client_io).await?;

        let tools = client.list_all_tools().await?;
        let schema = tools[0].output_schema.as_ref().expect("output schema");
        assert_eq!(schema["type"], "object");
        assert_eq!(schema["required"], json!(["message", "name", "length"]));

        let args = json!({ "name": "Ferris" }).as_object().unwrap().clone();
        let result = client
            .call_tool(CallToolRequestParams::new("hello").with_arguments(args))
            .await?;
        assert_eq!(
            result.structured_content,
            Some(json!({ "message": "Hello, Ferris!", "name": "Ferris", "length": 14 }))
        );

        client.cancel().await?;
        server.await??;
        Ok(())
    }
}
