import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, lstatSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { createHash, randomUUID } from 'node:crypto';
import { dirname, isAbsolute, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

if (process.platform !== 'win32') throw new Error('Windows identity runtime packaging only');
const [major, minor] = process.versions.node.split('.').map(Number);
if (major !== 24 || minor < 15) throw new Error('Identity runtime requires Node 24.15.x');
const repo = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const targetParent = join(repo, 'target');
const final = join(targetParent, 'identity-service-package');
const stage = join(targetParent, `identity-service-stage-${randomUUID()}`);
const marker = 'nanfeng-identity-bundle.json';
mkdirSync(targetParent, { recursive: true });

const withinTarget = path => {
  const suffix = relative(targetParent, resolve(path));
  if (!suffix || suffix.startsWith('..') || isAbsolute(suffix)) throw new Error('Identity package path escapes target');
};
withinTarget(stage);
withinTarget(final);
if (existsSync(final) && !existsSync(join(final, marker))) {
  throw new Error('Existing identity package is not a generated bundle; preserving it');
}
const result = spawnSync('pnpm', [
  '--config.inject-workspace-packages=true', '--config.node-linker=hoisted',
  '--filter', '@nanfeng/identity-service', 'deploy', '--prod', '--frozen-lockfile', stage,
], { cwd: repo, shell: true, windowsHide: true, stdio: 'inherit' });
if (result.error || result.status !== 0) throw result.error ?? new Error(`Identity deploy failed: ${result.status}`);
const betterAuth = join(stage, 'node_modules', 'better-auth');
if (!existsSync(join(stage, 'src', 'server.mjs')) || !existsSync(join(betterAuth, 'package.json'))
    || lstatSync(betterAuth).isSymbolicLink()) throw new Error('Identity deploy is incomplete or uses non-portable links');
copyFileSync(process.execPath, join(stage, 'node.exe'));
const digest = createHash('sha256').update(readFileSync(join(repo, 'pnpm-lock.yaml'))).digest('hex');
writeFileSync(join(stage, marker), JSON.stringify({ format: 1, node: process.versions.node, lockfile_sha256: digest }) + '\n', { flag: 'wx' });

let backup;
if (existsSync(final)) {
  backup = join(targetParent, `identity-service-previous-${randomUUID()}`);
  withinTarget(backup);
  renameSync(final, backup);
}
try {
  renameSync(stage, final);
} catch (error) {
  if (backup) renameSync(backup, final);
  throw error;
}
if (backup) rmSync(backup, { recursive: true });
console.log(`Windows identity runtime staged: ${final}`);
