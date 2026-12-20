# AuroraView MCP

[try-auroraview](https://github.com/try-auroraview) · [Website](https://try-auroraview.github.io/) · [Core Repo](https://github.com/try-auroraview/auroraview) · [DCC-MCP Core](https://github.com/dcc-mcp/dcc-mcp-core) · [llms.txt](https://try-auroraview.github.io/llms.txt)

Unified MCP integration for the AuroraView ecosystem built directly on the
[`dcc-mcp-core`](https://github.com/dcc-mcp/dcc-mcp-core) framework and SDK.
It replaces the former standalone `rmcp`/OAuth/mDNS boilerplate and consolidates
the archived `auroraview-dcc-mcp` package.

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

## Guides and examples

- [Native clients guide](docs/native-clients.md)
- [Native tool client example](examples/native_tool_client.py)

## Quick checks

After installing test dependencies in the selected interpreter, run offline
contracts independently of a Core service:

```powershell
vx just test-offline
vx just test-schema
```

Set `AURORAVIEW_TEST_PYTHON` to select an existing interpreter. Offline contract checks
deny Python DNS, socket connections and urllib HTTP access. The guard does not
intercept native code or child-process networking. The Core integration suite
is explicit, permits numeric loopback addresses only, and disables inherited
proxy settings. Schema clients use the local-only resolver, including on
Python 3.7.

```powershell
vx just test-integration
vx just test
vx just lint
vx cargo test --all-targets
vx cargo clippy --all-targets -- -D warnings
```

## License

MIT; see [LICENSE](LICENSE).
