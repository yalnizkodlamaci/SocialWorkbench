// Derleme betiklerinin ortak parçaları.
import { execFileSync } from 'node:child_process';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const KOK = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
export const DERLEME = {
  ...process.env,
  CARGO_ENCODED_RUSTFLAGS: [
    [KOK, '.'],
    [path.join(os.homedir(), '.cargo', 'registry', 'src'), 'paket'],
    [os.homedir(), '~'],
  ]
    .reverse()
    .map(([a, b]) => `--remap-path-prefix=${a}=${b}`)
    .join('\x1f'),
};
export const ciktiKlasoru = () =>
  JSON.parse(
    execFileSync('cargo', ['metadata', '--no-deps', '--format-version', '1'], {
      cwd: KOK,
      encoding: 'utf8',
      maxBuffer: 1e8,
    }),
  ).target_directory;
