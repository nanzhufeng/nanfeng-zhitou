import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const entry = readFileSync(new URL('./main.tsx', import.meta.url), 'utf8');
const compact = readFileSync(new URL('./compact-navigation.css', import.meta.url), 'utf8');
const workspace = readFileSync(new URL('./InvestmentWorkspace.tsx', import.meta.url), 'utf8');

test('minimum native window retains first-level navigation and notifications', () => {
  assert.match(entry, /import "\.\/styles\.css";\s*import "\.\/compact-navigation\.css";/);
  assert.match(workspace, /className="workspace-compact-nav"[^>]*>[\s\S]*?aria-label="切换功能模块"/);
  assert.match(compact, /\.investment-workspace\.workspace-product\s*\{[^}]*display:\s*grid;[^}]*grid-template-columns:\s*minmax\(0,\s*1fr\)/s);
  assert.match(compact, /\.investment-workspace\.workspace-product \.investment-sidebar\s*\{[^}]*display:\s*none/s);
  assert.match(compact, /\.investment-topbar\s+\.topbar-meta button\s*\{[^}]*display:\s*grid/s);
});
