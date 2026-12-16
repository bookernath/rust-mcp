# rust-mcp

The same hello-world [MCP](https://modelcontextprotocol.io) server, written with two Rust libraries:

| Folder | Library |
|---|---|
| [`rmcp/`](rmcp/src/main.rs) | [rmcp](https://github.com/modelcontextprotocol/rust-sdk), the official SDK |
| [`turbomcp/`](turbomcp/src/main.rs) | [TurboMCP](https://github.com/Epistates/turbomcp) 4.0 (release candidate) |

Each has one tool, `hello`, which returns a JSON object in `structuredContent` and advertises a
matching `outputSchema` in `tools/list`.

## Run

Requires Rust 1.95 or later. Both servers speak MCP over stdio.

```sh
cargo test --workspace
cargo build --release

# Claude Code
claude mcp add hello-rmcp -- "$PWD/target/release/hello-rmcp"
claude mcp add hello-turbomcp -- "$PWD/target/release/hello-turbomcp"

# or the MCP Inspector
npx @modelcontextprotocol/inspector ./target/release/hello-rmcp
```

## What differs

In both, returning `Json<T>` generates `outputSchema` from `T` and fills in `structuredContent`.
The main difference is how tool input is declared.

rmcp takes a struct, whose derived schema becomes `inputSchema`:

```rust
fn hello(&self, Parameters(req): Parameters<HelloRequest>) -> Json<HelloResponse>
```

TurboMCP builds `inputSchema` from the function's parameters:

```rust
async fn hello(
    &self,
    #[description("Who to greet. Defaults to \"world\".")] name: Option<String>,
) -> McpResult<Json<HelloResponse>>
```

## Result

Calling `hello` with `{"name": "Ferris"}` returns this from either server. The text block repeats
the JSON for clients that don't read `structuredContent`; its key order may vary.

```json
{
  "content": [
    { "type": "text", "text": "{\"length\":14,\"message\":\"Hello, Ferris!\",\"name\":\"Ferris\"}" }
  ],
  "structuredContent": { "length": 14, "message": "Hello, Ferris!", "name": "Ferris" },
  "isError": false
}
```
