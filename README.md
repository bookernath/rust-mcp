# rust-mcp

A hello-world [MCP](https://modelcontextprotocol.io) server in Rust, built with the official
[rust-sdk](https://github.com/modelcontextprotocol/rust-sdk) (`rmcp`). Its one tool, `hello`,
returns a JSON object in `structuredContent` and advertises a matching `outputSchema`.

## Run

```sh
cargo build --release
claude mcp add rust-mcp -- "$PWD/target/release/rust-mcp"   # Claude Code
npx @modelcontextprotocol/inspector ./target/release/rust-mcp # or the MCP Inspector
```

The server speaks MCP over stdio. Run the tests with `cargo test`.

## How it works

The tool returns `Json<T>`, where `T` derives `Serialize` and `JsonSchema`. The SDK generates
`outputSchema` from the type and serializes the value into `structuredContent`:

```rust
#[tool(description = "Say hello and return the greeting as structured JSON")]
fn hello(&self, Parameters(req): Parameters<HelloRequest>) -> Json<HelloResponse>
```

Calling `hello` with `{"name": "Ferris"}` returns:

```json
{
  "content": [
    { "type": "text", "text": "{\"length\":14,\"message\":\"Hello, Ferris!\",\"name\":\"Ferris\"}" }
  ],
  "structuredContent": { "length": 14, "message": "Hello, Ferris!", "name": "Ferris" },
  "isError": false
}
```

The SDK also includes the JSON as text, for clients that don't read `structuredContent`.
