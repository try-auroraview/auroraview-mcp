# AuroraView MCP

Unified MCP integration for the AuroraView ecosystem built directly on the
[`dcc-mcp-core`](https://github.com/loonghao/dcc-mcp-core) framework and SDK
(replaces the former standalone `rmcp`/OAuth/mDNS boilerplate and consolidates
`auroraview-dcc-mcp`).

## Components

1. **Rust CDP `DccAdapter` crate (`auroraview-mcp`, `src/`)**
   - Implements `dcc_mcp_protocols::adapters::{DccAdapter, DccConnection, DccSnapshot}`
     (`v0.22.2`) via `CdpAuroraViewAdapter` over Chrome DevTools Protocol WebSockets.
   - Delegates HTTP/Streamable MCP serving, OAuth, mDNS discovery, and Gateway
     registration to `dcc-mcp-core`.
2. **Python host tool & backend session contracts (`auroraview_mcp`, `python/`)**
   - `Tool`, `ToolSet`, `ToolSession`, `UIBinding`, and `BackendSession` / `Connection`
     (with a `auroraview_dcc_mcp` compatibility shim for existing callers).
   - Zero native AuroraView, Qt, Blender, or Unreal runtime dependencies.

## Quick checks

```powershell
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
```

```powershell
$env:PYTHONPATH = "python"
pytest tests/python -v
ruff check python tests/python examples tools
```

MIT; see [LICENSE](LICENSE).
