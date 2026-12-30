// Kurulu uygulamanin MCP aracini bir kez cagirir: node defter-araci.mjs <arac> [json ya da @dosya.json]
import fs from 'node:fs';
import { spawnSync } from 'node:child_process';
import path from 'node:path';
const e = path.join(process.env.LOCALAPPDATA, 'Social Workbench', 'social-workbench.exe');
const r = spawnSync(e, ['mcp'], { input: JSON.stringify({ jsonrpc: '2.0', id: 1, method: 'tools/call', params: { name: `socialworkbench_${process.argv[2]}`, arguments: JSON.parse(process.argv[3]?.startsWith('@') ? fs.readFileSync(process.argv[3].slice(1), 'utf8').replace(/^\uFEFF/, '') : process.argv[3] || '{}') } }) + '\n', encoding: 'utf8', maxBuffer: 5e7 });
console.log(JSON.parse(r.stdout.trim()).result.content[0].text);
