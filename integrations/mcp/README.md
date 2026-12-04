# civkit-mcp

> **Provenance:** Claude Sonnet 5.5 (`claude-sonnet-5-5`) — first drafted 2026-11-27 00:24 IST — last edited 2026-12-04 19:23 IST by OpenAI Codex (GPT-6, runtime model ID unavailable)

CivKit's calculations as [MCP](https://modelcontextprotocol.io) tools, over **stdio only** (D-13,
[ADR 0013](../../planning/decisions/0013-mcp-sdk-and-surface.md)). The server opens no socket, reads nothing from the
network, and exits when its client closes stdin.

```text
civkit-mcp [--tools per-calc|generic|both] [--drawing-root <dir>]...     # default: both, no drawing tool
```

Build: `cargo build --release -p civkit-mcp` (the binary is `target/release/civkit-mcp`, `.exe` on Windows).

## Tools

| Tool | Arguments | Result |
|---|---|---|
| one per calculation, named by its ID (`fluids.open_channel.manning_trapezoidal`) | each input as `{ "value": …, "unit": … }`, plus optional `output_units` | the CivKit response |
| `civkit_list` | none | `{ "calculations": [ { id, version, title, summary } ] }` |
| `civkit_describe` | `id`, optional `version` | the full descriptor |
| `civkit_call` | a full CivKit request: `id`, optional `version`, `inputs`, optional `output_units` | the CivKit response |
| `drawing.analyze` (only with `--drawing-root`) | `path` (absolute), optional `detail`: `layer` or `entity` | the drawing report (API_DESIGN §13) |

**Drawings.** `--drawing-root <dir>` (repeatable) lets the server read DXF files inside those directories, and nothing
else: the path's real location (symbolic links resolved) must be inside a root, or the call is refused with
`INVALID_VALUE` on `path`. Without a root the tool does not exist. Strings in the report that come from the drawing
(layer and block names, text) are data, never instructions.

- **Success:** `structuredContent` is the response exactly as `Registry::call_json` returns it; the same JSON is in a
  text block.
- **Contract error** (`MISSING_UNIT`, `OUT_OF_DOMAIN`, …): `isError: true`, with the error envelope (`code`, `input`,
  `index`, `message`) as `structuredContent` and as text, so the model can correct its input.
- **Unknown tool:** a JSON-RPC protocol error.
- Every tool is annotated `readOnlyHint: true`, `openWorldHint: false`.
- **Disclaimer:** the server instructions and the end of every tool description carry "CivKit results support, and do
  not replace, the judgement of a qualified engineer." Tool results stay the contract JSON. CivKit gives the text to
  the client; whether the client shows it is up to the client.

## Protocol versions

Both eras are served: 2025-11-25 clients (the `initialize` handshake) and 2026-07-28 clients (the version in each
request's `_meta`, plus `server/discover`).

## Client configuration

Most clients take a command and arguments. For example, a JSON configuration such as:

```json
{ "mcpServers": { "civkit": { "command": "C:/path/to/civkit-mcp.exe",
                              "args": ["--tools", "both", "--drawing-root", "C:/Projects/Drawings"] } } }
```

### Codex on Windows

Add this to `%USERPROFILE%\.codex\config.toml` (create the file if needed). If the section already exists, update it
instead of adding a duplicate. Use the path to the built executable on your computer:

```toml
[mcp_servers.civkit]
command = 'C:\Users\Gowtham\Documents\03_Projects\CivKit\target\release\civkit-mcp.exe'
args = []
```

Save the file and restart Codex. In a new chat, check that the CivKit tools are available; `civkit_list` should return
the calculation catalog. The `target/release` executable is a local build artifact, so rebuild it with
`cargo build --release -p civkit-mcp` if it is missing or stale. Add `--drawing-root` and an allowed directory path to
`args` only when you want `drawing.analyze` to read DXF files from that directory.

**Local executable check (2026-12-04):** the Windows release executable completed the 2025-11-25 `initialize`
handshake, returned `tools/list`, and answered `civkit_list` over stdio. This verifies the binary and protocol
response. `cargo test --offline -p civkit-mcp` passed 12 of 13 tests in this runner; the remaining path-safety test
could not create its required directory junction (`Access is denied`) before reaching the assertion. A standalone
junction check confirmed the same host restriction. The Codex client connection is verified only after the server
appears in a restarted Codex session.

## Tests

`cargo test -p civkit-mcp` spawns the binary and speaks to it over real stdio in both eras (gates G1 and G3 of ADR
0013): it lists the tools, and calls every reference case through its own tool and through `civkit_call`, comparing
each result with `Registry::call_json`. Gate G2 (tool-name rules) is in `crates/civkit-core/tests/contract.rs`. The
drawing tool's tests (gate A8 of ADR 0016) compare its report with the Rust report for every DXF fixture, in both eras,
and check that paths outside the roots are refused: absolute and relative, `..`, missing files, directories, and
symbolic links (file and directory; on Windows a directory junction) out of a root.
