// B path: official MCP SDK client, no CI-144 / MCP-Learner layer.
import { Client } from '/tmp/amap-official/package/node_modules/@modelcontextprotocol/sdk/dist/client/index.js';
import { StdioClientTransport } from '/tmp/amap-official/package/node_modules/@modelcontextprotocol/sdk/dist/client/stdio.js';
const mode = process.env.AB_MODE || 'list';
const command = process.env.AB_SERVER_CMD || 'node';
const args = JSON.parse(process.env.AB_SERVER_ARGS || '[]');
const transport = new StdioClientTransport({ command, args, env: { ...process.env }, stderr: 'pipe' });
const client = new Client({ name: 'helix-ab-b', version: '1.0.0' }, { capabilities: {} });
let out = { mode };
try {
  await client.connect(transport);
  if (mode === 'list' || mode === 'list2') {
    out.list = await client.listTools();
    if (mode === 'list2') out.list2 = await client.listTools();
  } else if (mode === 'call') {
    const tool = process.env.AB_TOOL || 'maps_geo';
    const params = JSON.parse(process.env.AB_PARAMS || '{}');
    try { out.call = await client.callTool({ name: tool, arguments: params }); }
    catch (e) { out.call_error = String(e && e.stack || e); }
  }
} catch (e) { out.error = String(e && e.stack || e); }
try { await client.close(); } catch {}
console.log(JSON.stringify(out));
