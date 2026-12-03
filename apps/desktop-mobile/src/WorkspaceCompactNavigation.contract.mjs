import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const entry = readFileSync(new URL('./main.tsx', import.meta.url), 'utf8');
const compact = readFileSync(new URL('./compact-navigation.css', import.meta.url), 'utf8');
const topbar = readFileSync(new URL('./WorkspaceTopbar.tsx', import.meta.url), 'utf8');
const workspace = readFileSync(new URL('./InvestmentWorkspace.tsx', import.meta.url), 'utf8');

// Current five-root entry decision: docs/UI_ENTRY_DEDUPLICATION_20261024.md.
// Behavioral navigation coverage lives in InvestmentWorkspace.interaction.mjs and BottomNavigation.browser.mjs.
test('compact workspace retains five-root navigation and the notification action', () => {
  assert.match(entry, /import "\.\/styles\.css";\s*import "\.\/compact-navigation\.css";/);
  assert.match(workspace, /<nav className="mobile-bottom-nav"[^>]*aria-label="常用功能导航"[^>]*>\{mobileNavigation\.map/);
  assert.match(topbar, /aria-label="打开提醒中心" onClick=\{onAlerts\}/);
  assert.match(workspace, /onAlerts=\{\(\)=>navigate\(['"]alerts['"]\)\}/);
  assert.match(compact, /\.investment-workspace\.workspace-product\s*\{[^}]*display:\s*grid;[^}]*grid-template-columns:\s*minmax\(0,\s*1fr\)/s);
  assert.match(compact, /\.investment-workspace\.workspace-product \.investment-sidebar\s*\{[^}]*display:\s*none/s);
  assert.match(compact, /\.investment-topbar\s+\.topbar-meta button\s*\{[^}]*display:\s*grid/s);
});
