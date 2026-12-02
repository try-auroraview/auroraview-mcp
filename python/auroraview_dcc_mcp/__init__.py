"""Compatibility re-export shim for the canonical ``auroraview_mcp`` package.

``auroraview-dcc-mcp`` has been consolidated into ``auroraview-mcp``.
Import from ``auroraview_mcp`` in new code.
"""

from auroraview_mcp import (
    BackendCleanupError,
    BackendSession,
    CleanupError,
    ClosedError,
    Connection,
    ContractError,
    ThreadError,
    Tool,
    ToolSession,
    ToolSet,
    UIBinding,
)

__all__ = [
    "BackendCleanupError",
    "BackendSession",
    "CleanupError",
    "ClosedError",
    "Connection",
    "ContractError",
    "ThreadError",
    "Tool",
    "ToolSession",
    "ToolSet",
    "UIBinding",
]
