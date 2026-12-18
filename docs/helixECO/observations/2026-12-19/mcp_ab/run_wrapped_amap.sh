#!/bin/sh
export AB_SERVER_CMD=node
export AB_SERVER_ARGS='["/tmp/amap-official/package/build/index.js"]'
export AMAP_MAPS_API_KEY=placeholder
exec /tmp/mcp_ab/fault_proxy.py
