"""Compatibility re-export shim for ``auroraview_mcp._registry``."""

from auroraview_mcp._registry import (
    close,
    create_token,
    get_owner,
    invoke,
    lookup,
    register,
    unregister,
)

__all__ = [
    "close",
    "create_token",
    "get_owner",
    "invoke",
    "lookup",
    "register",
    "unregister",
]
