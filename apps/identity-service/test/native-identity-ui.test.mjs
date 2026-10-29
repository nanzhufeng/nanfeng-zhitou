import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawn as rawSpawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { basename, dirname, join, resolve } from 'node:path';
import { createHash } from 'node:crypto';
import {runReviewNotificationProbe} from './review-notification-native-probe.mjs';
import {runSellNotificationProbe} from './sell-notification-native-probe.mjs';
import {runJournalSellDraftProbe} from './journal-sell-draft-native-probe.mjs';
import {runMeetingLifecycleProbe,verifyMeetingLifecycleReopened} from './journal-meeting-lifecycle-native-probe.mjs';
import {runSellReportLifecycleProbe} from './journal-sell-report-native-probe.mjs';
import {runResearchDocxProbe,readDocxFact} from './research-docx-native-probe.mjs';
import {runResearchPdfProbe,readPdfFact,readPdfEvidenceFact} from './research-pdf-native-probe.mjs';
import {runResearchPublicationProbe,verifyResearchPublicationReopened,prepareDocxPublicationEvidence} from './research-publication-native-probe.mjs';
import {runResearchBackupProbe,verifyResearchBackupReopened} from './research-backup-native-probe.mjs';
import {runTermEarlyProbe,verifyTermEarlyReopened} from './term-early-withdrawal-native-probe.mjs';
import {runDcfFormProbe,verifyDcfFormReopened} from './valuation-dcf-native-probe.mjs';
import {runMinWindowProbe,verifyMinWindowReopened} from './min-window-native-probe.mjs';
import {prepareMixedRecovery,runMixedRecovery,verifyMixedRecoveryReopened} from './mixed-recovery-native-probe.mjs';
import {runMixedPortfolio,verifyMixedPortfolio} from './mixed-portfolio-native-probe.mjs';
import {prepareFundContributionOpening,runFundContribution,verifyFundContribution} from './fund-contribution-native-probe.mjs';

// Keep the synthetic WebView2 acceptance window off the user's active desktop.
const spawn = (exe, args, options) => rawSpawn(exe, args, { ...options, windowsHide: true });

function syntheticVaultKeyIds(root) {
  const ids = new Set();
  function walk(dir) {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const path = join(dir, entry.name);
      if (entry.isDirectory()) { walk(path); continue; }
      if (!entry.isFile() || !/^(?:\d+|initializing)\.json$/.test(entry.name)) continue;
      if (entry.name !== 'initializing.json' && dirname(path).split(/[\\/]/).at(-1) !== 'heads') continue;
      try {
        const id = JSON.parse(readFileSync(path, 'utf8')).key_id;
        if (typeof id === 'string' && /^[0-9a-f]{32}$/.test(id)) ids.add(id);
      } catch { /* An incomplete synthetic head has no credential to clean. */ }
    }
  }
  for (const name of ['identity-client-v1', 'identity-finance-v1']) {
    const vaultRoot = join(root, name);
    if (existsSync(vaultRoot)) walk(vaultRoot);
  }
  return [...ids];
}

function removeSyntheticKeys(ids) {
  for (const id of ids) {
    const target = `com.nanzhufeng.zhitou.keys.v1/${id}`;
    const result = spawnSync('cmdkey.exe', [`/delete:${target}`],
      { windowsHide: true, encoding: 'utf8', timeout: 5000 });
    if (result.status !== 0) console.warn(`Synthetic credential cleanup failed for ${id}: ${result.error?.message ?? result.stderr.trim()}`);
  }
}

test('synthetic credential cleanup only discovers this test root vault heads', () => {
  const root = mkdtempSync(join(tmpdir(), 'nanfeng-native-credential-scan-'));
  try {
    const heads = join(root, 'identity-client-v1', 'private', 'test-vault', 'heads');
    mkdirSync(heads, { recursive: true });
    writeFileSync(join(heads, '00000000000000000001.json'), JSON.stringify({ key_id: 'a'.repeat(32) }));
    writeFileSync(join(heads, '00000000000000000002.json'), JSON.stringify({ key_id: 'not-a-key' }));
    const financeHeads = join(root, 'identity-finance-v1', 'account', 'heads');
    mkdirSync(financeHeads, { recursive: true });
    writeFileSync(join(financeHeads, '00000000000000000001.json'), JSON.stringify({ key_id: 'c'.repeat(32) }));
    mkdirSync(join(root, 'unrelated', 'heads'), { recursive: true });
    writeFileSync(join(root, 'unrelated', 'heads', '00000000000000000001.json'), JSON.stringify({ key_id: 'b'.repeat(32) }));
    assert.deepEqual(syntheticVaultKeyIds(root), ['a'.repeat(32), 'c'.repeat(32)]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

async function freeLocalPort() {
  const server = createServer();
  await new Promise((resolve, reject) => server.once('error', reject).listen(0, '127.0.0.1', resolve));
  const port = server.address().port;
  await new Promise(resolve => server.close(resolve));
  return port;
}

async function waitForPage(port, child) {
  for (let attempt = 0; attempt < 70; attempt++) {
    if (child.exitCode !== null) throw new Error(`native app exited: ${child.exitCode}`);
    try {
      const response = await fetch(`http://127.0.0.1:${port}/json/list`, { signal: AbortSignal.timeout(300) });
      const pages = await response.json();
      const page = pages.find(item => item.type === 'page' && item.webSocketDebuggerUrl);
      if (page) return page;
    } catch { /* WebView2 is still starting. */ }
    await new Promise(resolve => setTimeout(resolve, 100));
  }
  throw new Error('native WebView2 page did not become inspectable');
}

async function connectPage(url) {
  const socket = new WebSocket(url);
  await new Promise((resolve, reject) => {
    socket.addEventListener('open', resolve, { once: true });
    socket.addEventListener('error', reject, { once: true });
  });
  let nextId = 0;
  return {
    async evaluate(expression) {
      const id = ++nextId;
      return new Promise((resolve, reject) => {
        const onMessage = event => {
          const message = JSON.parse(event.data);
          if (message.id !== id) return;
          clearTimeout(timeout);
          socket.removeEventListener('message', onMessage);
          if (message.error || message.result?.exceptionDetails) reject(new Error(JSON.stringify(message.error ?? message.result.exceptionDetails)));
          else resolve(message.result.result.value);
        };
        const timeout = setTimeout(() => {
          socket.removeEventListener('message', onMessage);
          reject(new Error(`native page evaluation timed out: ${expression.slice(0, 160)}`));
        }, 12000);
        socket.addEventListener('message', onMessage);
        socket.send(JSON.stringify({ id, method: 'Runtime.evaluate', params: { expression, returnByValue: true } }));
      });
    },
    async screenshot(path) {
      const id = ++nextId;
      const data = await new Promise((resolve, reject) => {
        const onMessage = event => {
          const message = JSON.parse(event.data);
          if (message.id !== id) return;
          clearTimeout(timeout);
          socket.removeEventListener('message', onMessage);
          if (message.error) reject(new Error(JSON.stringify(message.error)));
          else resolve(message.result?.data);
        };
        const timeout = setTimeout(() => {
          socket.removeEventListener('message', onMessage);
          reject(new Error('native screenshot timed out'));
        }, 12000);
        socket.addEventListener('message', onMessage);
        socket.send(JSON.stringify({ id, method: 'Page.captureScreenshot', params: { format: 'png', fromSurface: true } }));
      });
      writeFileSync(path, Buffer.from(data, 'base64'));
    },
    close() { socket.close(); },
  };
}

function resizeNativeWindow(pid, width, height) {
  const command = `Add-Type -Namespace NanfengTest -Name Window -MemberDefinition '[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool MoveWindow(System.IntPtr handle, int x, int y, int width, int height, bool repaint);'; $p=Get-Process -Id ${pid} -ErrorAction Stop; if(-not [NanfengTest.Window]::MoveWindow($p.MainWindowHandle,80,80,${width},${height},$true)){exit 2}`;
  const result = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', command],
    { windowsHide: true, encoding: 'utf8', timeout: 15000 });
  assert.equal(result.status, 0, result.error?.message ?? result.stderr);
}

test(process.env.NANFENG_NATIVE_G10_FUND_MERGED_CONTRIBUTION_PROBE === '1'
  ? 'native normal merged fund settlement component boundaries freeze and reopen exactly'
  : process.env.NANFENG_NATIVE_G10_FUND_REDEMPTION_PROBE === '1'
  ? 'native normal fund redemption settlement component boundaries freeze and reopen exactly'
  : process.env.NANFENG_NATIVE_G10_FUND_CONTRIBUTION_PROBE === '1'
  ? 'native normal fund subscription settlement component boundaries freeze and reopen exactly'
  : process.env.NANFENG_NATIVE_G10_MIXED_INCOME_PROBE === '1'
  ? 'native mixed confirmed term interest fund NAV change contribution freezes and reopens exactly'
  : process.env.NANFENG_NATIVE_G10_MIXED_PROBE === '1'
  ? 'native mixed portfolio normal scope summary sources and frozen unknown returns reopen exactly'
  : process.env.NANFENG_NATIVE_G14_MIXED_PROBE === '1'
  ? 'native mixed financial backup restores exact core objects then normally reopens and returns'
  : process.env.NANFENG_NATIVE_G07_MIN_WINDOW_PROBE === '1'
  ? 'native signed-in minimum window reaches eleven modules and preserves normal forms and sources'
  : process.env.NANFENG_NATIVE_G13_DCF_PROBE === '1'
  ? 'native normal DCF form publishes independent matrix and exact sources then normally closes and reopens'
  : process.env.NANFENG_NATIVE_TERM_EARLY_PROBE === '1'
  ? 'native early term withdrawal confirms exact cash contract allocation then normally closes and reopens'
  : process.env.NANFENG_NATIVE_G14_RESEARCH_BACKUP_PROBE === '1'
  ? 'native encrypted research backup restores exact archives evidence and frozen versions then normally reopens and returns'
  : process.env.NANFENG_NATIVE_G11_PUBLICATION_PROBE === '1'
  ? 'native derived evidence publishes exact historical sources preserves old references and normally reopens'
  : process.env.NANFENG_NATIVE_G11_PDF_DIRECT_ARCHIVE === '1'
  ? 'native PDF archived originals and derived evidence open without creating an empty study'
  : process.env.NANFENG_NATIVE_G11_PDF_PROBE === '1'
  ? 'native PDF original bytes and derived pages survive normal save close and identity reopen'
  : process.env.NANFENG_NATIVE_G11_DOCX_PROBE === '1'
  ? 'native DOCX original bytes and derived paragraphs survive normal save close and identity reopen'
  : process.env.NANFENG_NATIVE_G04_FUND_SAVE_PROBE === '1'
  ? 'native fund drafts clear only verified saves and reopen exact order confirmation and settlement sources'
  : process.env.NANFENG_NATIVE_G04_SELL_REPORT_PROBE === '1'
  ? 'native sell report lifecycle saves and revises exact original sources without overwriting history'
  : process.env.NANFENG_NATIVE_G04_MEETING_LIFECYCLE_PROBE === '1'
  ? 'native meeting lifecycle appends revision cancellation restoration and original period archive correction'
  : process.env.NANFENG_NATIVE_G04_JOURNAL_MEETING_DRAFT_PROBE === '1'
  ? 'native journal meeting drafts clear normal plan and archive and reopen the exact matching period'
  : process.env.NANFENG_NATIVE_G04_JOURNAL_SELL_DRAFT_PROBE === '1'
  ? 'native journal sell drafts clear after exact save preserve other forms and reopen original facts'
  : process.env.NANFENG_NATIVE_G17_SELL_NOTIFICATION_PROBE === '1'
  ? 'native sell due notifications without watch jobs preserve handling cycles and restart consent'
  : process.env.NANFENG_NATIVE_G17_REVIEW_NOTIFICATION_PROBE === '1'
  ? 'native review action due notifications without watch jobs preserve handling cycles and restart consent'
  : process.env.NANFENG_NATIVE_G17_DECISION_NOTIFICATION_PROBE === '1'
  ? 'native decision due notifications run without watch jobs and follow snooze close restore and restart'
  : process.env.NANFENG_NATIVE_G17_MEETING_NOTIFICATION_PROBE === '1'
  ? 'native meeting due notifications run without watch jobs and follow snooze close restore and restart'
  : process.env.NANFENG_NATIVE_G21_SCHEDULER_PROBE === '1'
  ? 'native local scheduler naturally triggers, stops, resumes and requires authorization after restart'
  : process.env.NANFENG_NATIVE_G16_DIAGNOSTIC_PROBE === '1'
  ? 'native about opens a private-data-free diagnostic preview and returns to settings'
  : process.env.NANFENG_NATIVE_G10_FX_SPLIT_PROBE === '1'
  ? 'native frozen account FX split reads exact same-currency contributions after restart'
  : process.env.NANFENG_NATIVE_UI_SHELL_PROBE === '1'
  ? 'native signed-in overview, research and holdings share the eleven-module visual shell'
  : process.env.NANFENG_NATIVE_G08_PREVIEW_PROBE === '1'
  ? 'native cash preview rejects a foreign account and allows a fresh preview'
  : process.env.NANFENG_NATIVE_G08_PREVIEW_CONTENT_PROBE === '1'
  ? 'native cash preview rejects changed amount and source on the same account'
  : process.env.NANFENG_NATIVE_G08_TRADE_MAPPING_PROBE === '1'
  ? 'native trade preview rejects another same-currency security and confirms only the selected listing'
  : process.env.NANFENG_NATIVE_G08_READ_PROBE === '1'
  ? 'native account read rejects a foreign snapshot and retries the selected account'
  : process.env.NANFENG_NATIVE_G08_CONFIRM_PROBE === '1'
  ? 'native account confirmation rejects a wrong-token receipt and retries without another write'
  : process.env.NANFENG_NATIVE_G08_RECEIPT_PROBE === '1'
  ? 'native account receipt rejects another confirmed token and accepts a matching receipt'
  : process.env.NANFENG_NATIVE_PRIVACY_RECEIPT_PROBE === '1'
  ? 'native privacy rejects mismatched save receipts and preserves a valid hide after restart'
  : process.env.NANFENG_NATIVE_AI_SETTING_PROBE === '1'
  ? 'native AI setting defaults off, saves per identity, and remains off after restart'
  : process.env.NANFENG_NATIVE_RECEIPT_SCOPE_PROBE === '1'
  ? 'native confirmed trade receipt leads through human scope review to a frozen return'
  : process.env.NANFENG_NATIVE_OPPORTUNITY_FORM_PROBE === '1'
  ? 'native human opportunity form previews and confirms unknown conditions from a frozen summary'
  : process.env.NANFENG_NATIVE_OPPORTUNITY_DECISION_PROBE === '1'
  ? 'native opportunity report becomes an exact human decision and survives restart'
  : process.env.NANFENG_NATIVE_SELL_FOLLOWUP_PROBE === '1'
  ? 'native confirmed sell links exact decision, review, four follow-ups and survives restart'
  : process.env.NANFENG_NATIVE_VALUATION_HANDOFF_PROBE === '1'
  ? 'native valuation decision execution review and meeting archive survive restart'
  : process.env.NANFENG_NATIVE_PLAN_DUE_REVIEW_PROBE === '1'
  ? 'native due unexecuted plan freezes unknown return, saves human review and reopens exact versions'
  : process.env.NANFENG_NATIVE_G17_MEETING_ALERT_PROBE === '1'
  ? 'native meeting alert lost receipt is recovered once from the same identity after restart'
  : process.env.NANFENG_NATIVE_PLAN_DUE_PROBE === '1'
  ? 'native unexecuted plan enters due inbox and opens the exact review handoff after restart'
  : process.env.NANFENG_NATIVE_RESEARCH_FILE_PROBE === '1'
  ? 'native local research file becomes an immutable publication and survives restart'
  : process.env.NANFENG_NATIVE_RESEARCH_QUESTION_PROBE === '1'
  ? 'native human research question links to an archived source and survives restart'
  : process.env.NANFENG_NATIVE_RETURN_REVIEW_PROBE === '1'
  ? 'native return sources require a second human review before another freeze'
  : process.env.NANFENG_NATIVE_TRANSFER_COST_PROBE === '1'
  ? 'native confirmed transfer fee and tax survive an exact frozen read and restart'
  : process.env.NANFENG_NATIVE_TRADE_COST_PROBE === '1'
  ? 'native confirmed trade fee and tax survive an exact frozen read and restart'
  : process.env.NANFENG_NATIVE_DIVIDEND_CASH_PROBE === '1'
  ? 'native human dividend cash declaration survives exact frozen read and restart'
  : process.env.NANFENG_NATIVE_INTEREST_CASH_PROBE === '1'
  ? 'native human interest cash declaration survives exact frozen read and restart'
  : process.env.NANFENG_NATIVE_FEE_TAX_CASH_PROBE === '1'
  ? 'native human fee and tax cash declaration survives exact frozen read and restart'
  : process.env.NANFENG_NATIVE_FUND_SETTLEMENT_ALERT_PROBE === '1'
  ? 'native revised fund settlement cash opens an exact alert and survives restart'
  : process.env.NANFENG_NATIVE_FUND_SPLIT_SETTLEMENT_PROBE === '1'
  ? 'native split fund settlement saves two cash legs and survives restart'
  : process.env.NANFENG_NATIVE_FUND_MERGED_DEBIT_PROBE === '1'
  ? 'native merged fund debit allocates two orders to one cash event and survives restart'
  : process.env.NANFENG_NATIVE_ACTIVITY_CASH_PROBE === '1'
    ? 'native IBKR activity cash and cross-format Flex account owner survive restart'
  : process.env.NANFENG_NATIVE_IMPORTED_FUNDING_PROBE === '1'
    ? 'native imported cash funding correction preserves exact source receipts after restart'
  : process.env.NANFENG_NATIVE_SETTLED_IMPORTED_PROBE === '1'
    ? 'native settled term replaces both imported cash sources and survives restart'
  : process.env.NANFENG_NATIVE_TERM_DUE_PROBE === '1'
    ? 'native matured deposit remains an exact due item and opens its original account after restart'
  : process.env.NANFENG_NATIVE_G19_MARKET_TOOL_RECEIPT_PROBE === '1'
    ? 'native market tool wrong save receipt requires reread and survives restart'
  : process.env.NANFENG_NATIVE_MARKET_TOOLS_PROBE === '1'
    ? 'native market tool notes survive restart in the same encrypted identity'
  : process.env.NANFENG_NATIVE_BACKUP_PROBE === '1'
    ? 'native settings backup and isolated readonly recovery preserve the current vault'
    : process.env.NANFENG_NATIVE_BACKUP_MATERIALS_PROBE === '1'
      ? 'native backup material is cleared on navigation and recovered by original package'
    : process.env.NANFENG_NATIVE_G15_FILE_RECEIPT_PROBE === '1'
      ? 'native settings keeps a missing source receipt field unknown, retries, and reopens the exact source'
    : process.env.NANFENG_NATIVE_SOURCE_SETTINGS_PROBE === '1'
      ? 'native settings reads and opens the confirmed local source without claiming a live connection'
    : 'native signed-in workspace navigates compactly and preserves one confirmed source after restart', async t => {
  if (process.platform !== 'win32') return t.skip('Windows native UI contract');
  if (!process.env.NANFENG_NATIVE_EXE) return t.skip('set NANFENG_NATIVE_EXE to the built application');
  if (process.env.NANFENG_NATIVE_FOUNDATION_PROBE_BUILD !== '1') return t.skip('requires an explicitly isolated foundation-probe build; ordinary release ignores the synthetic root');
  const priorIdentityPort = process.env.NANFENG_IDENTITY_PROBE_PORT;
  const priorMeetingDrop = process.env.NANFENG_NATIVE_DROP_MEETING_ARCHIVE_RECEIPT;
  const priorG17MeetingDrop = process.env.NANFENG_NATIVE_G17_MEETING_ALERT_RECEIPT_FAULT;
  const identityPort = await freeLocalPort();
  process.env.NANFENG_IDENTITY_PROBE_PORT = String(identityPort);
  const meetingLifecycleMode=process.env.NANFENG_NATIVE_G04_MEETING_LIFECYCLE_PROBE==='1';
  const journalMeetingDraftMode=meetingLifecycleMode||process.env.NANFENG_NATIVE_G04_JOURNAL_MEETING_DRAFT_PROBE==='1';
  process.env.NANFENG_NATIVE_DROP_MEETING_ARCHIVE_RECEIPT = journalMeetingDraftMode?'0':'1';
  if (process.env.NANFENG_NATIVE_G17_MEETING_ALERT_PROBE === '1') process.env.NANFENG_NATIVE_G17_MEETING_ALERT_RECEIPT_FAULT = '1';
  const sellNotificationMode = process.env.NANFENG_NATIVE_G17_SELL_NOTIFICATION_PROBE === '1';
  const sellReportMode=process.env.NANFENG_NATIVE_G04_SELL_REPORT_PROBE==='1';
  const historicalSellMode=sellReportMode||sellNotificationMode;
  const journalSellDraftMode = process.env.NANFENG_NATIVE_G04_JOURNAL_SELL_DRAFT_PROBE === '1';
  const sellMode = sellReportMode || journalSellDraftMode || sellNotificationMode || process.env.NANFENG_NATIVE_SELL_FOLLOWUP_PROBE === '1';
  const tradeCostMode = process.env.NANFENG_NATIVE_TRADE_COST_PROBE === '1';
  const fundDraftSaveMode = process.env.NANFENG_NATIVE_G04_FUND_SAVE_PROBE === '1';
  const fundRedemptionMode=process.env.NANFENG_NATIVE_G10_FUND_REDEMPTION_PROBE==='1';
  const fundMergedContributionMode=process.env.NANFENG_NATIVE_G10_FUND_MERGED_CONTRIBUTION_PROBE==='1';
  const fundContributionMode=fundMergedContributionMode||fundRedemptionMode||process.env.NANFENG_NATIVE_G10_FUND_CONTRIBUTION_PROBE==='1';
  const fundSettlementAlertMode = fundContributionMode || fundDraftSaveMode || process.env.NANFENG_NATIVE_FUND_SETTLEMENT_ALERT_PROBE === '1';
  const fundSettlementSplitMode = process.env.NANFENG_NATIVE_FUND_SPLIT_SETTLEMENT_PROBE === '1';
  const fundSettlementMergeMode = fundMergedContributionMode || process.env.NANFENG_NATIVE_FUND_MERGED_DEBIT_PROBE === '1';
  const opportunityDecisionMode = process.env.NANFENG_NATIVE_OPPORTUNITY_DECISION_PROBE === '1';
  const planDueReviewMode = process.env.NANFENG_NATIVE_PLAN_DUE_REVIEW_PROBE === '1';
  const planDueMode = planDueReviewMode || process.env.NANFENG_NATIVE_PLAN_DUE_PROBE === '1';
  const opportunityFormMode = opportunityDecisionMode || process.env.NANFENG_NATIVE_OPPORTUNITY_FORM_PROBE === '1';
  if (process.env.NANFENG_NATIVE_G21_SCHEDULER_PROBE === '1' || process.env.NANFENG_NATIVE_G17_MEETING_NOTIFICATION_PROBE === '1' || process.env.NANFENG_NATIVE_G17_DECISION_NOTIFICATION_PROBE === '1' || process.env.NANFENG_NATIVE_G17_REVIEW_NOTIFICATION_PROBE === '1') process.env.NANFENG_NATIVE_VALUATION_HANDOFF_PROBE = '1';
  const exe = resolve(process.env.NANFENG_NATIVE_EXE);
  assert.ok(existsSync(exe));
  const root = mkdtempSync(join(tmpdir(), 'nanfeng-native-compact-ui-'));
  const port = await freeLocalPort();
  let child;
  let page;
  try {
    mkdirSync(join(root, 'Roaming'));
    mkdirSync(join(root, 'Local'));
    const serviceRoot = join(root, 'identity-service-v1');
    const packageRoot = join(dirname(exe), 'identity-service');
    const invitation = spawnSync(join(packageRoot, 'node.exe'),
      [join(packageRoot, 'src', 'invite.mjs'), 'compact-e2e@example.test', 'compact_e2e'],
      { cwd: packageRoot, windowsHide: true, encoding: 'utf8', timeout: 10000,
        env: { ...process.env, NANFENG_IDENTITY_SERVICE_ROOT: serviceRoot } });
    assert.equal(invitation.status, 0, 'synthetic invitation should be created');
    const inviteFile = readdirSync(serviceRoot).find(name => /^invite-[0-9a-f]+\.txt$/.test(name));
    assert.ok(inviteFile);
    const invite = readFileSync(join(serviceRoot, inviteFile), 'utf8').trim();
    child = spawn(exe, [], { cwd: dirname(exe), stdio: 'ignore',
      env: { ...process.env, APPDATA: join(root, 'Roaming'), LOCALAPPDATA: join(root, 'Local'),
        NANFENG_FOUNDATION_PROBE_ROOT: root,
        ...(process.env.NANFENG_NATIVE_G08_PREVIEW_PROBE === '1' ? { NANFENG_NATIVE_G08_PREVIEW_ACCOUNT_FAULT: '1' } : {}),
        ...(process.env.NANFENG_NATIVE_G08_PREVIEW_CONTENT_PROBE === '1' ? { NANFENG_NATIVE_G08_PREVIEW_CONTENT_FAULT: '1' } : {}),
        ...(process.env.NANFENG_NATIVE_G08_TRADE_MAPPING_PROBE === '1' ? { NANFENG_NATIVE_G08_PREVIEW_TRADE_MAPPING_FAULT: '1' } : {}),
        ...(process.env.NANFENG_NATIVE_G08_READ_PROBE === '1' ? { NANFENG_NATIVE_G08_READ_SNAPSHOT_FAULT: '1' } : {}),
        ...(process.env.NANFENG_NATIVE_G08_CONFIRM_PROBE === '1' ? { NANFENG_NATIVE_G08_CONFIRM_RECEIPT_FAULT: '1' } : {}),
        ...(process.env.NANFENG_NATIVE_PRIVACY_RECEIPT_PROBE === '1' ? { NANFENG_NATIVE_PRIVACY_RECEIPT_FAULT: '1' } : {}),
        ...(process.env.NANFENG_NATIVE_G19_MARKET_TOOL_RECEIPT_PROBE === '1' ? { NANFENG_NATIVE_G19_MARKET_TOOL_RECEIPT_FAULT: '1' } : {}),
        ...(process.env.NANFENG_NATIVE_G15_FILE_RECEIPT_PROBE === '1' ? { NANFENG_NATIVE_G15_FILE_RECEIPT_FAULT: '1' } : {}),
        WEBVIEW2_USER_DATA_FOLDER: join(root, 'WebView2'),
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` } });
    page = await connectPage((await waitForPage(port, child)).webSocketDebuggerUrl);
    const waitFor = async expression => {
      for (let attempt = 0; attempt < 100; attempt++) {
        if (await page.evaluate(expression)) return;
        await new Promise(resolve => setTimeout(resolve, 100));
      }
      const state = await page.evaluate(`({url:location.href,ledger:document.querySelector('.ledger-shell')?.innerText?.slice(0,1200),returns:document.querySelector('[aria-label="范围收益分析"]')?.innerText?.slice(0,1800),scope:document.querySelector('select[aria-label="已确认组合范围"]')?.value,cash:document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText?.slice(-1500),alert:document.querySelector('[role="alert"]')?.innerText,meeting:document.querySelector('details[aria-label="月季投资会议"]')?.innerText?.slice(-1200),nav:[...document.querySelectorAll('.investment-sidebar button[aria-label]')].filter(x=>x.getAttribute('aria-current')==='page').map(x=>x.getAttribute('aria-label')),settings:document.querySelector('[aria-label="设置"]')?.innerText?.slice(0,700),auth:{count:document.querySelectorAll('.identity-auth-main').length,email:!!document.querySelector('input[placeholder="name@example.com"]'),fieldsetDisabled:document.querySelector('.identity-auth-main fieldset')?.disabled},body:document.body?.innerText?.slice(0,300)})`);
      for (const name of ['identity-host-status.txt', 'identity-host-stderr.txt']) {
        const log = join(root, name);
        if (existsSync(log)) state[name] = readFileSync(log, 'utf8').slice(-1200);
      }
      state.scheduler = await page.evaluate(`(() => { const control=document.querySelector('[aria-label="本次会话本地调度"]'); return {jobId:document.querySelector('select[aria-label="观察任务选择"]')?.value, text:control?.innerText, status:control?.querySelector('[role="status"]')?.textContent, alerts:[...document.querySelectorAll('[role="alert"]')].map(x=>x.textContent), buttons:[...control?.querySelectorAll('button')??[]].map(x=>({text:x.textContent,disabled:x.disabled})), authorization:control?.querySelector('input[type="checkbox"]')?.checked}; })()`);
      state.notifications=await page.evaluate(`(()=>{const panel=document.querySelector('[aria-label="本次会话Windows通知"]');return {status:panel?.querySelector('[role="status"]')?.textContent,alerts:[...panel?.querySelectorAll('[role="alert"]')??[]].map(x=>x.textContent),deliveries:panel?.querySelectorAll('article').length,buttons:[...panel?.querySelectorAll('button')??[]].map(x=>({text:x.textContent,disabled:x.disabled}))}})()`);
      throw new Error(`native compact UI did not reach: ${expression}; state: ${JSON.stringify(state)}`);
    };
    const openSettingsAfterMount = async () => {
      for(let attempt=0;attempt<3;attempt++){
        await waitFor(`!!document.querySelector('.investment-workspace.is-guest button[aria-label="设置"]')`);
        assert.equal(await page.evaluate(`(() => { const button = document.querySelector('.investment-workspace.is-guest button[aria-label="设置"]'); button?.click(); return !!button; })()`), true);
        for(let settle=0;settle<20;settle++){
          if(await page.evaluate(`document.querySelector('.investment-workspace.is-guest button[aria-label="设置"]')?.getAttribute('aria-current')==='page' && !!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`))return;
          await new Promise(resolve=>setTimeout(resolve,100));
        }
      }
      throw new Error('guest settings navigation did not reach a ready identity form after three acknowledged attempts');
    };
    const openJournalAfterLogin = async () => {
      await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="投资日志与会议"]')`);
      await page.evaluate(`document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="投资日志与会议"]')?.click()`);
      await waitFor(`document.querySelector('button[aria-label="投资日志与会议"]')?.getAttribute('aria-current') === 'page'`);
    };
    await waitFor(`document.querySelector('.investment-workspace.is-guest') && document.querySelectorAll('.investment-nav button').length === 10 && !document.querySelector('.workspace-ledger')`);
    await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
    await waitFor(`document.body?.innerText.includes('本机身份服务已就绪') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
    if (process.env.NANFENG_NATIVE_G16_DIAGNOSTIC_PROBE === '1') {
      await page.evaluate(`[...document.querySelectorAll('button')].find(x => x.textContent.trim() === '关于')?.click()`);
      await waitFor(`!!document.querySelector('[aria-label="关于南枫智投"]')`);
      await page.evaluate(`document.querySelector('[aria-label="本地诊断预览"] summary')?.click()`);
      await waitFor(`document.querySelector('[aria-label="本地诊断预览"]')?.open`);
      const diagnostic = await page.evaluate(`document.querySelector('textarea[aria-label="可复制的诊断文本"]')?.value`);
      assert.match(diagnostic, /应用版本：0\.1\.0/);
      assert.match(diagnostic, /Git Commit：未嵌入|Git Commit：[0-9a-f]{40}/i);
      assert.match(diagnostic, /构建日期（UTC）：\d{4}-\d{2}-\d{2}/);
      assert.match(diagnostic, /未执行账户或服务健康检查/);
      assert.doesNotMatch(diagnostic, /compact-e2e|example\.test|identity-workspace|[A-Z]:\\\\|SyntheticCompactPass/);
      assert.equal(await page.evaluate(`(() => { const text = document.querySelector('textarea[aria-label="可复制的诊断文本"]'); text.select(); return text.readOnly && text.selectionEnd === text.value.length; })()`), true);
      await page.evaluate(`[...document.querySelectorAll('button')].find(x => x.textContent.trim() === '返回设置')?.click()`);
      await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]')`);
      assert.equal(await page.evaluate(`!!document.querySelector('.investment-workspace.is-guest')`), true);
      return;
    }
    assert.equal(await page.evaluate(`(() => { const button = [...document.querySelectorAll('button')].find(x => x.textContent.includes('我有邀请')); button?.click(); return !!button; })()`), true);
    const fill = async (selector, value) => page.evaluate(`(() => {
      const input = document.querySelector(${JSON.stringify(selector)});
      if (!input) return false;
      const prototype = input instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
      Object.getOwnPropertyDescriptor(prototype, 'value').set.call(input, ${JSON.stringify(value)});
      input.dispatchEvent(new Event('input', { bubbles: true })); return true;
    })()`);
    await waitFor(`!!document.querySelector('input[placeholder="输入一次性邀请码"]')`);
    assert.equal(await fill('input[placeholder="输入一次性邀请码"]', invite), true);
    assert.equal(await fill('input[placeholder="12–128 位密码"]', 'SyntheticCompactPass-2026!'), true);
    await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
    await waitFor(`document.body?.innerText.includes('邀请已激活，请用邮箱或用户名登录。')`);
    await page.evaluate(`[...document.querySelectorAll('button')].find(x => x.textContent.includes('返回登录'))?.click()`);
    await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
    await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]')`);
    assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
    assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
    await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
    await waitFor(`!!document.querySelector('.investment-workspace')`);
    await waitFor(`!![...document.querySelectorAll('.ledger-shell button')].find(x => x.textContent.includes('首次使用：明确创建身份账本'))`);
    assert.doesNotMatch(await page.evaluate(`document.querySelector('[aria-label="首页真实组合汇总"]')?.innerText ?? ''`), /账本范围估算总值：\s*\d/,
      'an empty identity must not show a fabricated asset total');
    if (process.env.NANFENG_NATIVE_G17_MEETING_ALERT_PROBE === '1') {
      await page.evaluate(`document.querySelector('button[aria-label="投资日志与会议"]')?.click()`);
      await waitFor(`document.querySelector('.ledger-shell h1')?.textContent.includes('投资日志与会议')`);
    } else if (process.env.NANFENG_NATIVE_G15_FILE_RECEIPT_PROBE === '1') {
      await waitFor(`!!document.querySelector('button[aria-label="投资终端"]')`);
    } else {
    resizeNativeWindow(child.pid, 600, 500);
    await waitFor(`innerWidth <= 620`);
    const compact = await page.evaluate(`(() => {
      const nav = document.querySelector('select[aria-label="切换功能模块"]');
      const alert = document.querySelector('button[aria-label="打开提醒中心"]');
      const visible = element => { const r = element.getBoundingClientRect(); return getComputedStyle(element).display !== 'none' && r.width >= 30 && r.left >= 0 && r.right <= innerWidth + 1; };
      return { width: innerWidth, bodyWidth: document.body.scrollWidth, options: nav?.options.length,
        navVisible: nav && visible(nav), sidebarHidden: getComputedStyle(document.querySelector('.investment-sidebar')).display === 'none',
        alertVisible: alert && visible(alert) };
    })()`);
    assert.ok(compact.width <= 620 && compact.options === 11 && compact.navVisible && compact.sidebarHidden && compact.alertVisible,
      `compact native navigation is not reachable: ${JSON.stringify(compact)}`);
    assert.ok(compact.bodyWidth <= compact.width + 1, `compact native window overflows horizontally: ${JSON.stringify(compact)}`);
    await page.evaluate(`(() => { const nav = document.querySelector('select[aria-label="切换功能模块"]');
      Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set.call(nav, 'journal');
      nav.dispatchEvent(new Event('change', { bubbles: true })); })()`);
    await waitFor(`document.querySelector('.ledger-shell h1')?.textContent.includes('投资日志与会议')`);
    resizeNativeWindow(child.pid, 960, 760);
    await waitFor(`innerWidth > 620`);
    const expanded = await page.evaluate(`(() => ({ width: innerWidth,
      sidebarVisible: getComputedStyle(document.querySelector('.investment-sidebar')).display !== 'none',
      compactHidden: getComputedStyle(document.querySelector('.workspace-compact-nav')).display === 'none',
      routeKept: document.querySelector('button[aria-label="投资日志与会议"]')?.getAttribute('aria-current') === 'page' }))()`);
    assert.ok(expanded.sidebarVisible && expanded.compactHidden && expanded.routeKept,
      `default native window lost navigation state: ${JSON.stringify(expanded)}`);
    }
    const click = async label => page.evaluate(`(() => { const button = [...document.querySelectorAll('.ledger-shell button')].find(x => x.textContent.trim() === ${JSON.stringify(label)} && !x.disabled); button?.click(); return !!button; })()`);
    const fillLedger = async (label, value) => page.evaluate(`(() => { const row = [...document.querySelectorAll('.ledger-form label')].find(x => x.textContent.trim().startsWith(${JSON.stringify(label)})); const input = row?.querySelector('input'); if (!input) return false; Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(input, ${JSON.stringify(value)}); input.dispatchEvent(new Event('input', { bubbles: true })); return true; })()`);
    const choose = async (selector, value) => page.evaluate(`(() => { const input = document.querySelector(${JSON.stringify(selector)}); if (!input) return false; Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set.call(input, ${JSON.stringify(value)}); input.dispatchEvent(new Event('change', { bubbles: true })); return true; })()`);
    await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
    await waitFor(`!![...document.querySelectorAll('.ledger-shell button')].find(x => x.textContent.includes('首次使用：明确创建身份账本') && !x.disabled)`);
    assert.equal(await click('首次使用：明确创建身份账本'), true);
    await waitFor(`!!document.querySelector('.ledger-form')`);
    assert.equal(await fillLedger('账户名称', 'Synthetic source account'), true);
    if (process.env.NANFENG_NATIVE_TRANSFER_COST_PROBE === '1' || tradeCostMode || fundSettlementAlertMode || fundSettlementSplitMode || fundSettlementMergeMode) assert.equal(await choose('select[aria-label="账户原币"]', 'CNY'), true);
    assert.equal(await fillLedger('明确期初现金', '1000'), true);
    assert.equal(await fillLedger('期初时点', historicalSellMode ? '2026-08-01T00:00' : '2026-09-01T00:00'), true);
    assert.equal(await fillLedger('来源依据', 'Isolated native acceptance fixture'), true);
    await page.evaluate(`document.querySelector('.ledger-form')?.closest('form')?.requestSubmit()`);
    await waitFor(`!!document.querySelector('.ledger-preview')`);
    await page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]')?.click()`);
    await waitFor(`!![...document.querySelectorAll('.ledger-preview button')].find(x => x.textContent.includes('确认写入') && !x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('.ledger-preview button')].find(x => x.textContent.includes('确认写入'))?.click()`);
    await waitFor(`document.querySelector('.ledger-shell')?.innerText.includes('Synthetic source account · 当前账本')`);
    if(process.env.NANFENG_NATIVE_G07_MIN_WINDOW_PROBE==='1'){
      const saved=await runMinWindowProbe({page,waitFor,click,fill,choose,fillLedger,resize:()=>resizeNativeWindow(child.pid,600,500),pid:child.pid});
      const close=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});
      assert.equal(close.status,0,close.stderr);
      await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(new Error('minimum window did not normally close')),15000))]);
      page.close();page=undefined;
      const reopenPort=await freeLocalPort();
      child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
      await openSettingsAfterMount();
      assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
      assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
      await page.evaluate(`document.querySelector('.identity-auth-main form').requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest)')`);
      resizeNativeWindow(child.pid,600,500);
      await verifyMinWindowReopened({page,waitFor,click,fill,choose},saved);
      return;
    }
    if(process.env.NANFENG_NATIVE_TERM_EARLY_PROBE==='1'){
      const saved=await runTermEarlyProbe({page,waitFor,click,fill,choose,fillLedger});
      const close=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});
      assert.equal(close.status,0,close.stderr);
      await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(new Error('early withdrawal window did not close')),15000))]);
      page.close();page=undefined;
      const reopenPort=await freeLocalPort();
      child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
      await openSettingsAfterMount();
      assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
      assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
      await page.evaluate(`document.querySelector('.identity-auth-main form').requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest)')`);
      await verifyTermEarlyReopened({page,waitFor,click,fill,choose,fillLedger},saved);
      return;
    }
    if (process.env.NANFENG_NATIVE_G08_TRADE_MAPPING_PROBE === '1') {
      const account = await page.evaluate(`document.querySelector('select[aria-label="当前账户"]')?.value`);
      assert.match(account, /^[0-9a-f]{32}$/);
      await page.evaluate(`(() => {
        window.__g08TradeSetup = {status:'pending'};
        (async () => {
          const invoke = window.__TAURI_INTERNALS__.invoke;
          const session = await invoke('identity_action', {request:{action:'boot'}});
          if (!session.profile || !session.access_id || session.error) throw Error('synthetic identity session unavailable');
          const finance = async operation => {
            const result = await invoke('identity_action', {request:{action:'finance',key:session.profile.authority+'-'+session.profile.user_id,access_id:session.access_id,operation}});
            if (result.error || !result.finance) throw Error(result.error || 'synthetic finance response missing');
            return result.finance;
          };
          for (const [symbol,name] of [['G08A','Synthetic security A'],['G08B','Synthetic security B']]) {
            await finance({action:'define_security',symbol,venue:'XNAS',currency:'USD',name,evidence:'Isolated G08 mapping fixture',kind:'stock',timezone:'America/New_York',from_ms:1788220800000});
          }
          const catalog = await finance({action:'read',account:${JSON.stringify(account)}});
          const securities = catalog.securities.filter(item => item.symbol === 'G08A' || item.symbol === 'G08B');
          if (securities.length !== 2 || securities.some(item => item.currency !== 'USD')) throw Error('two same-currency securities missing');
          window.__g08TradeSetup = {status:'ready',securities};
        })().catch(error => {window.__g08TradeSetup={status:'error',message:String(error)};});
      })()`);
      await waitFor(`window.__g08TradeSetup?.status !== 'pending'`);
      const setup = await page.evaluate(`window.__g08TradeSetup`);
      assert.equal(setup.status, 'ready', setup.message);
      const [securityA,securityB] = ['G08A','G08B'].map(symbol => setup.securities.find(item => item.symbol === symbol));
      assert.ok(securityA?.listing && securityB?.listing && securityA.listing !== securityB.listing);
      assert.equal(await click('刷新账本'), true);
      assert.equal(await choose('select[aria-label="事件类型"]', 'buy'), true);
      await waitFor(`!!document.querySelector('select[aria-label="证券映射"] option[value=${JSON.stringify(securityA.listing)}]')`);
      assert.equal(await choose('select[aria-label="证券映射"]', securityA.listing), true);
      for (const [label,value] of [['数量','2'],['成交单价','10'],['费用','1'],['税金','0'],['事件时点','2026-09-15T10:00'],['交收时点','2026-09-16T10:00'],['来源依据','Synthetic trade for mapping A']]) {
        assert.equal(await fillLedger(label,value), true, label);
      }
      assert.equal(await click('生成预览'), true);
      await waitFor(`document.querySelector('.ledger-shell')?.textContent.includes('账务预览回包与本次账户、原币或事件类型不一致')`);
      const rejected = await page.evaluate(`({preview:!!document.querySelector('[aria-label="确认预览"]'),listing:document.querySelector('select[aria-label="证券映射"]')?.value,quantity:[...document.querySelectorAll('.ledger-form label')].find(x=>x.textContent.startsWith('数量'))?.querySelector('input')?.value,price:[...document.querySelectorAll('.ledger-form label')].find(x=>x.textContent.startsWith('成交单价'))?.querySelector('input')?.value,evidence:[...document.querySelectorAll('.ledger-form label')].find(x=>x.textContent.startsWith('来源依据'))?.querySelector('input')?.value})`);
      assert.deepEqual(rejected,{preview:false,listing:securityA.listing,quantity:'2',price:'10',evidence:'Synthetic trade for mapping A'});
      await page.evaluate(`(() => {
        window.__g08NativePreview={status:'pending'};
        (async () => {
        const invoke=window.__TAURI_INTERNALS__.invoke;
        const session=await invoke('identity_action',{request:{action:'boot'}});
        const result=await invoke('identity_action',{request:{action:'finance',key:session.profile.authority+'-'+session.profile.user_id,access_id:session.access_id,
          operation:{action:'preview',currency:'USD',listing:${JSON.stringify(securityA.listing)},input:{kind:'trade',account:${JSON.stringify(account)},side:'buy',quantity:'2',price:'10',fee:'1',tax:'0',trade_ms:new Date('2026-09-15T10:00').getTime(),settlement_ms:new Date('2026-09-16T10:00').getTime(),evidence:'Synthetic trade for mapping A'}}}});
        if(result.error||!result.finance?.preview)throw Error(result.error||'native trade preview missing');
        window.__g08NativePreview={status:'ready',preview:result.finance.preview};
        })().catch(error=>{window.__g08NativePreview={status:'error',message:String(error)};});
      })()`);
      await waitFor(`window.__g08NativePreview?.status !== 'pending'`);
      const nativeResult = await page.evaluate(`window.__g08NativePreview`);
      assert.equal(nativeResult.status,'ready',nativeResult.message);
      const nativePreview = nativeResult.preview;
      const projected = nativePreview.result.trades.filter(trade => trade.id === nativePreview.token);
      assert.equal(projected.length,1);
      assert.equal(projected[0].listing,securityA.listing);
      assert.equal(projected[0].instrument,securityA.instrument);
      assert.equal(projected[0].catalog,securityA.catalog);
      assert.equal(projected[0].currency,'USD');
      assert.equal(projected[0].side,'buy');
      assert.equal(projected[0].quantity,'2');
      assert.equal(projected[0].execution_price,'10');
      assert.equal(projected[0].fee,'1');
      assert.equal(projected[0].tax,'0');
      assert.equal(projected[0].trade_ms,new Date('2026-09-15T10:00').getTime());
      assert.equal(projected[0].settlement_ms,new Date('2026-09-16T10:00').getTime());
      assert.equal(await click('生成预览'), true);
      await waitFor(`!!document.querySelector('[aria-label="确认预览"]')`);
      const accepted = await page.evaluate(`document.querySelector('[aria-label="确认预览"]')?.textContent ?? ''`);
      assert.match(accepted,/本次证券映射：G08A/);
      assert.doesNotMatch(accepted,/本次证券映射：G08B/);
      await page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]')?.click()`);
      assert.equal(await click('确认写入'), true);
      await waitFor(`!document.querySelector('.ledger-preview') && document.querySelector('[aria-label="当前账本"]')?.textContent.includes('979')`);
      await page.evaluate(`(() => {
        window.__g08TradeResult={status:'pending'};
        (async()=>{
          const invoke=window.__TAURI_INTERNALS__.invoke;
          const session=await invoke('identity_action',{request:{action:'boot'}});
          const finance=async operation=>{
            const result=await invoke('identity_action',{request:{action:'finance',key:session.profile.authority+'-'+session.profile.user_id,access_id:session.access_id,operation}});
            if(result.error||!result.finance)throw Error(result.error||'finance response missing');return result.finance;
          };
          const receipt=await finance({action:'receipt'});
          if(!receipt.receipt?.committed)throw Error('confirmed trade receipt missing');
          const repeated=await finance({action:'confirm',token:receipt.receipt.token});
          const reread=await finance({action:'read',account:${JSON.stringify(account)}});
          window.__g08TradeResult={status:'ready',receipt,repeated,reread};
        })().catch(error=>{window.__g08TradeResult={status:'error',message:String(error)};});
      })()`);
      await waitFor(`window.__g08TradeResult?.status !== 'pending'`);
      const outcome = await page.evaluate(`window.__g08TradeResult`);
      assert.equal(outcome.status,'ready',outcome.message);
      assert.equal(outcome.repeated.already_confirmed,true);
      assert.equal(outcome.repeated.receipt?.token,outcome.receipt.receipt.token);
      assert.equal(outcome.reread.snapshot?.view?.cash,'979');
      const trades = outcome.reread.snapshot?.trades ?? [];
      assert.equal(trades.length,1);
      assert.equal(trades[0].id,outcome.receipt.receipt.token);
      assert.equal(trades[0].listing,securityA.listing);
      assert.equal(trades[0].instrument,securityA.instrument);
      assert.equal(trades[0].catalog,securityA.catalog);
      assert.equal(trades[0].currency,'USD');
      assert.notEqual(trades[0].listing,securityB.listing);
      return;
    }
    if (process.env.NANFENG_NATIVE_G08_PREVIEW_PROBE === '1' || process.env.NANFENG_NATIVE_G08_PREVIEW_CONTENT_PROBE === '1') {
      const selected = await page.evaluate(`document.querySelector('select[aria-label="当前账户"]')?.value`);
      assert.match(selected, /^[0-9a-f]{32}$/);
      assert.equal(await fillLedger('现金变化', '10'), true);
      assert.equal(await fillLedger('来源依据', 'Synthetic preview account source'), true);
      assert.equal(await click('生成预览'), true);
      await waitFor(`document.querySelector('.ledger-shell')?.textContent.includes('账务预览回包与本次账户、原币或事件类型不一致')`);
      const rejected = await page.evaluate(`({selected:document.querySelector('select[aria-label="当前账户"]')?.value,preview:!!document.querySelector('[aria-label="确认预览"]'),amount:[...document.querySelectorAll('.ledger-form label')].find(x=>x.textContent.startsWith('现金变化'))?.querySelector('input')?.value,evidence:[...document.querySelectorAll('.ledger-form label')].find(x=>x.textContent.startsWith('来源依据'))?.querySelector('input')?.value,text:document.querySelector('.ledger-shell')?.textContent ?? ''})`);
      assert.equal(rejected.selected, selected);
      assert.equal(rejected.preview, false);
      assert.equal(rejected.amount, '10');
      assert.equal(rejected.evidence, 'Synthetic preview account source');
      assert.doesNotMatch(rejected.text, /预览已生成，尚未写入/);
      if (process.env.NANFENG_NATIVE_G08_PREVIEW_CONTENT_PROBE === '1') {
        assert.doesNotMatch(rejected.text, /Synthetic unrelated cash source/);
        assert.doesNotMatch(rejected.text, /900 USD/);
      }
      assert.equal(await click('生成预览'), true);
      await waitFor(`!!document.querySelector('[aria-label="确认预览"]')`);
      const accepted = await page.evaluate(`document.querySelector('[aria-label="确认预览"]')?.textContent ?? ''`);
      assert.match(accepted, /Synthetic source account/);
      assert.doesNotMatch(accepted, /Synthetic unrelated account/);
      await page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]')?.click()`);
      assert.equal(await click('确认写入'), true);
      await waitFor(`!document.querySelector('.ledger-preview') && document.querySelector('[aria-label="当前账本"]')?.textContent.includes('1010')`);
      const ledger = await page.evaluate(`document.querySelector('[aria-label="当前账本"]')?.textContent ?? ''`);
      assert.match(ledger, /已确认现金记录1 条/);
      if (process.env.NANFENG_NATIVE_G08_PREVIEW_CONTENT_PROBE === '1') {
        await page.evaluate(`(() => {
          window.__g08PreviewRetry = {status:'pending'};
          (async () => {
            const invoke = window.__TAURI_INTERNALS__.invoke;
            const session = await invoke('identity_action', {request:{action:'boot'}});
            if (!session.profile || !session.access_id || session.error) throw new Error('synthetic identity session unavailable');
            const finance = async operation => {
              const result = await invoke('identity_action', {request:{action:'finance',key:session.profile.authority+'-'+session.profile.user_id,access_id:session.access_id,operation}});
              if (result.error || !result.finance) throw new Error(result.error || 'synthetic finance response missing');
              return result.finance;
            };
            const original = await finance({action:'receipt'});
            if (!original.receipt?.committed) throw new Error('cash receipt missing');
            const retried = await finance({action:'confirm',token:original.receipt.token});
            if (!retried.already_confirmed || retried.receipt?.token !== original.receipt.token || retried.snapshot?.view?.cash !== '1010') {
              throw new Error('cash confirmation retry did not return the original unchanged result');
            }
            window.__g08PreviewRetry = {status:'ready'};
          })().catch(error => { window.__g08PreviewRetry = {status:'error',message:String(error)}; });
        })()`);
        await waitFor(`window.__g08PreviewRetry?.status !== 'pending'`);
        const retried = await page.evaluate(`window.__g08PreviewRetry`);
        assert.equal(retried.status, 'ready', retried.message);
        assert.equal(await click('读取上次确认回执'), true);
        await waitFor(`document.querySelector('.ledger-shell')?.textContent.includes('没有重复记账')`);
        assert.match(await page.evaluate(`document.querySelector('[aria-label="当前账本"]')?.textContent ?? ''`), /已确认现金记录1 条/);
      }
      return;
    }
    if (process.env.NANFENG_NATIVE_G08_READ_PROBE === '1') {
      const selected = await page.evaluate(`document.querySelector('select[aria-label="当前账户"]')?.value`);
      assert.match(selected, /^[0-9a-f]{32}$/);
      const original = await page.evaluate(`document.querySelector('[aria-label="当前账本"]')?.textContent ?? ''`);
      assert.match(original, /Synthetic source account/);
      assert.match(original, /1000/);
      assert.equal(await click('刷新账本'), true);
      await waitFor(`document.querySelector('.ledger-shell')?.textContent.includes('账户账本回包与本次所选账户或原币不一致')`);
      const rejected = await page.evaluate(`({selected:document.querySelector('select[aria-label="当前账户"]')?.value,ledger:document.querySelector('[aria-label="当前账本"]')?.textContent ?? '',text:document.querySelector('.ledger-shell')?.textContent ?? ''})`);
      assert.equal(rejected.selected, selected);
      assert.match(rejected.ledger, /Synthetic source account/);
      assert.doesNotMatch(rejected.ledger, /Synthetic unrelated account/);
      assert.doesNotMatch(rejected.text, /已重新计算/);
      assert.equal(await click('刷新账本'), true);
      await waitFor(`document.querySelector('.ledger-shell')?.textContent.includes('已重新计算')`);
      const accepted = await page.evaluate(`({selected:document.querySelector('select[aria-label="当前账户"]')?.value,ledger:document.querySelector('[aria-label="当前账本"]')?.textContent ?? ''})`);
      assert.equal(accepted.selected, selected);
      assert.match(accepted.ledger, /Synthetic source account/);
      assert.match(accepted.ledger, /1000/);
      assert.doesNotMatch(accepted.ledger, /Synthetic unrelated account/);
      return;
    }
    if (process.env.NANFENG_NATIVE_G08_CONFIRM_PROBE === '1') {
      const originalAccount = await page.evaluate(`document.querySelector('select[aria-label="当前账户"]')?.value`);
      assert.match(originalAccount, /^[0-9a-f]{32}$/);
      assert.equal(await fillLedger('现金变化', '10'), true);
      assert.equal(await fillLedger('来源依据', 'Synthetic uncertain cash confirmation'), true);
      await page.evaluate(`document.querySelector('.ledger-form')?.closest('form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.ledger-preview')`);
      await page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]')?.click()`);
      assert.equal(await click('确认写入'), true);
      await waitFor(`document.querySelector('.ledger-shell')?.textContent.includes('确认回执缺失、令牌或账户与本次预览不一致')`);
      const uncertain = await page.evaluate(`({selected:document.querySelector('select[aria-label="当前账户"]')?.value,ledger:document.querySelector('[aria-label="当前账本"]')?.textContent ?? '',preview:document.querySelector('[aria-label="确认预览"]')?.textContent ?? '',text:document.querySelector('.ledger-shell')?.textContent ?? ''})`);
      assert.equal(uncertain.selected, originalAccount);
      assert.doesNotMatch(uncertain.ledger, /1010/);
      assert.match(uncertain.preview, /确认结果待核对/);
      assert.doesNotMatch(uncertain.text, /已确认并持久化/);
      await page.evaluate(`(() => {
        window.__g08Committed = {status:'pending'};
        (async () => {
          const invoke = window.__TAURI_INTERNALS__.invoke;
          const session = await invoke('identity_action', {request:{action:'boot'}});
          const result = await invoke('identity_action', {request:{action:'finance',key:session.profile.authority+'-'+session.profile.user_id,access_id:session.access_id,operation:{action:'read',account:${JSON.stringify(originalAccount)}}}});
          if (result.error || !result.finance?.snapshot) throw new Error(result.error || 'confirmed cash snapshot missing');
          window.__g08Committed = {status:'ready',cash:result.finance.snapshot.view.cash};
        })().catch(error => { window.__g08Committed = {status:'error',message:String(error)}; });
      })()`);
      await waitFor(`window.__g08Committed?.status !== 'pending'`);
      const persisted = await page.evaluate(`window.__g08Committed`);
      assert.equal(persisted.status, 'ready', persisted.message);
      assert.equal(persisted.cash, '1010');
      assert.equal(await click('确认写入'), true);
      await waitFor(`!document.querySelector('.ledger-preview') && document.querySelector('[aria-label="当前账本"]')?.textContent.includes('1010')`);
      const retried = await page.evaluate(`({ledger:document.querySelector('[aria-label="当前账本"]')?.textContent ?? '',text:document.querySelector('.ledger-shell')?.textContent ?? ''})`);
      assert.match(retried.ledger, /已确认现金记录1 条/);
      assert.match(retried.text, /此确认已完成，已读取原记录；没有重复记账/);
      return;
    }
    if (process.env.NANFENG_NATIVE_G08_RECEIPT_PROBE === '1') {
      await page.evaluate(`(() => {
        window.__g08Receipt = {status:'pending'};
        (async () => {
          const invoke = window.__TAURI_INTERNALS__.invoke;
          const session = await invoke('identity_action', {request:{action:'boot'}});
          if (!session.profile || !session.access_id || session.error) throw new Error('synthetic identity session unavailable');
          const finance = async operation => {
            const result = await invoke('identity_action', {request:{action:'finance',key:session.profile.authority+'-'+session.profile.user_id,access_id:session.access_id,operation}});
            if (result.error || !result.finance) throw new Error(result.error || 'synthetic finance response missing');
            return result.finance;
          };
          const first = await finance({action:'receipt'});
          if (!first.receipt?.committed) throw new Error('first account receipt missing');
          const second = await finance({action:'preview',input:{kind:'account',label:'Other isolated account',opening:'999',opening_ms:Date.UTC(2026,8,2),evidence:'Synthetic competing receipt'},currency:'USD',listing:null});
          if (!second.preview?.token || second.preview.token === first.receipt.token) throw new Error('second account preview token missing');
          const confirmed = await finance({action:'confirm',token:second.preview.token});
          if (confirmed.receipt?.token !== second.preview.token || !confirmed.receipt.committed) throw new Error('second account not confirmed');
          const retried = await finance({action:'confirm',token:first.receipt.token});
          if (!retried.already_confirmed || retried.receipt?.token !== first.receipt.token || retried.snapshot?.account?.label !== 'Synthetic source account') {
            throw new Error('idempotent first confirmation did not return its own receipt');
          }
          window.__g08Receipt = {status:'ready',firstToken:first.receipt.token,secondToken:second.preview.token};
        })().catch(error => { window.__g08Receipt = {status:'error',message:String(error)}; });
      })()`);
      await waitFor(`window.__g08Receipt?.status !== 'pending'`);
      const competing = await page.evaluate(`window.__g08Receipt`);
      assert.equal(competing.status, 'ready', competing.message);
      assert.notEqual(competing.firstToken, competing.secondToken);
      assert.equal(await click('读取上次确认回执'), true);
      await waitFor(`document.querySelector('.ledger-shell')?.textContent.includes('令牌与本次确认不一致')`);
      const rejected = await page.evaluate(`({ledger:document.querySelector('[aria-label="当前账本"]')?.textContent ?? '',text:document.querySelector('.ledger-shell')?.textContent ?? ''})`);
      assert.match(rejected.ledger, /Synthetic source account/);
      assert.doesNotMatch(rejected.ledger, /Other isolated account|999/);
      assert.doesNotMatch(rejected.text, /已读取原回执与账本/);
      assert.equal(await fillLedger('现金变化', '10'), true);
      assert.equal(await fillLedger('来源依据', 'Synthetic matching receipt'), true);
      await page.evaluate(`document.querySelector('.ledger-form')?.closest('form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.ledger-preview')`);
      await page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]')?.click()`);
      assert.equal(await click('确认写入'), true);
      await waitFor(`!document.querySelector('.ledger-preview') && document.querySelector('[aria-label="当前账本"]')?.textContent.includes('1010')`);
      assert.equal(await click('读取上次确认回执'), true);
      await waitFor(`document.querySelector('.ledger-shell')?.textContent.includes('已读取原回执与账本')`);
      const accepted = await page.evaluate(`document.querySelector('[aria-label="当前账本"]')?.textContent ?? ''`);
      assert.match(accepted, /Synthetic source account/);
      assert.match(accepted, /1010/);
      assert.doesNotMatch(accepted, /Other isolated account|999/);
      return;
    }
    if (process.env.NANFENG_NATIVE_PRIVACY_RECEIPT_PROBE === '1') {
      assert.equal(await fillLedger('现金变化', '13'), true);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      await waitFor(`document.querySelector('button[aria-label="设置"]')?.getAttribute('aria-current') === 'page' && !document.querySelector('input[aria-label="确认隐藏会丢弃未保存草稿"]')?.disabled`);
      for (let index = 0; index < 2; index++) {
        await page.evaluate(`document.querySelector('input[aria-label="确认隐藏会丢弃未保存草稿"]')?.click()`);
        await waitFor(`[...document.querySelectorAll('[aria-label="隐私与显示"] button')].some(x => x.textContent.includes('隐藏财务内容') && !x.disabled)`);
        assert.equal(await page.evaluate(`(() => { const button = [...document.querySelectorAll('[aria-label="隐私与显示"] button')].find(x => x.textContent.includes('隐藏财务内容')); if (!button || button.disabled) return false; button.click(); return true; })()`), true);
        await waitFor(`document.querySelector('.workspace-feedback [role="alert"]')?.textContent.includes('隐私设置回执与本次选择不一致')`);
        await page.evaluate(`window.__privacyBoot = null; window.__TAURI_INTERNALS__.invoke('identity_action', {request:{action:'boot'}}).then(x => window.__privacyBoot=x.preferences)`);
        await waitFor(`!!window.__privacyBoot`);
        assert.deepEqual(await page.evaluate(`({revision:window.__privacyBoot.revision,hidden:window.__privacyBoot.hide_financial_data})`), {revision:0,hidden:false}, `fault ${index + 1} must not write encrypted preferences`);
        assert.equal(await page.evaluate(`document.querySelector('.ledger-form label input[inputmode="decimal"]')?.value`), '13');
        assert.equal(await page.evaluate(`!!document.querySelector('.ledger-shell')`), true);
        assert.equal(await page.evaluate(`!!document.querySelector('.workspace-privacy-curtain')`), false);
        assert.equal(await page.evaluate(`document.querySelector('[aria-label="隐私与显示"]')?.textContent.includes('已保存：财务视图')`), false);
      }
      await page.evaluate(`document.querySelector('input[aria-label="确认隐藏会丢弃未保存草稿"]')?.click()`);
      await waitFor(`[...document.querySelectorAll('[aria-label="隐私与显示"] button')].some(x => x.textContent.includes('隐藏财务内容') && !x.disabled)`);
      assert.equal(await page.evaluate(`(() => { const button = [...document.querySelectorAll('[aria-label="隐私与显示"] button')].find(x => x.textContent.includes('隐藏财务内容')); if (!button || button.disabled) return false; button.click(); return true; })()`), true);
      await waitFor(`document.querySelector('[aria-label="隐私与显示"]')?.textContent.includes('已保存：财务视图')`);
      await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
      await waitFor(`!!document.querySelector('.workspace-privacy-curtain') && !document.querySelector('.ledger-shell')`);
      const closePrivacy = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`], { windowsHide:true, encoding:'utf8', timeout:15000 });
      assert.equal(closePrivacy.status, 0, closePrivacy.stderr);
      await Promise.race([new Promise(resolve => child.once('exit', resolve)), new Promise((_, reject) => setTimeout(() => reject(new Error('native privacy window did not close')), 7000))]);
      page.close(); page = undefined;
      const reopenPort = await freeLocalPort();
      child = spawn(exe, [], {cwd:dirname(exe), stdio:'ignore', env:{...process.env, APPDATA:join(root,'Roaming'), LOCALAPPDATA:join(root,'Local'), NANFENG_FOUNDATION_PROBE_ROOT:root, WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page = await connectPage((await waitForPage(reopenPort, child)).webSocketDebuggerUrl);
      await waitFor(`!!document.querySelector('.investment-workspace.is-guest button[aria-label="设置"]')`);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
      assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
      assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
      await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.workspace-privacy-curtain') && !document.querySelector('.ledger-shell')`);
      return;
    }
    if (fundSettlementAlertMode || fundSettlementSplitMode || fundSettlementMergeMode) {
      // This journey waits for acknowledged normal UI readiness, including
      // disabled parent fieldsets; it never retries writes or widens timeout.
      const click=async label=>{
        await waitFor(`!![...document.querySelectorAll('.ledger-shell button')].find(x=>x.textContent.trim()===${JSON.stringify(label)}&&!x.matches(':disabled'))`);
        return page.evaluate(`(()=>{const b=[...document.querySelectorAll('.ledger-shell button')].find(x=>x.textContent.trim()===${JSON.stringify(label)}&&!x.matches(':disabled'));b?.click();return !!b})()`);
      };
      const account = await page.evaluate(`document.querySelector('select[aria-label="当前账户"]')?.value`);
      assert.match(account, /^[0-9a-f]{32}$/);
      const settlementAt = Math.floor((Date.now() - 22 * 3_600_000) / 60_000) * 60_000;
      const localSettlement = new Date(settlementAt - new Date().getTimezoneOffset() * 60_000).toISOString().slice(0, 16);
      assert.equal(await fillLedger('现金变化', fundRedemptionMode ? '7' : fundSettlementSplitMode ? '-11' : '-22'), true);
      assert.equal(await fillLedger('事件时点', localSettlement), true);
      assert.equal(await fillLedger('同一时点的明确顺序', '1'), true);
      assert.equal(await fillLedger('来源依据', 'Isolated synthetic bank debit for fund settlement'), true);
      await page.evaluate(`document.querySelector('.ledger-form')?.closest('form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.ledger-preview')`);
      await page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]')?.click()`);
      assert.equal(await click('确认写入'), true);
      await waitFor(`!document.querySelector('.ledger-preview') && document.querySelector('[aria-label="当前账本"]')?.textContent.includes(${JSON.stringify(fundRedemptionMode ? '现金 7 CNY' : fundSettlementSplitMode ? '现金 -11 CNY' : '现金 -22 CNY')})`);
      const cashId = await page.evaluate(`(() => { const p=[...document.querySelectorAll('[aria-label="当前账本"] p')].find(x=>x.textContent.includes('Isolated synthetic bank debit for fund settlement')); return p?.querySelector('small.ledger-id')?.textContent.replace('事件 ','') })()`);
      assert.match(cashId, /^[0-9a-f]{32}$/);
      await page.evaluate(`document.querySelector('button[aria-label="基金中心"]')?.click()`);
      await waitFor(`!!document.querySelector('select[aria-label="本地基金账户"]')`);
      assert.equal(await fill('input[aria-label="基金账户本地别名"]', 'Synthetic settlement fund account'), true);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="基金平台资料与只读对账"] label')].find(x => x.textContent.includes('启用本地文件导入及本人手工抄录权限'))?.querySelector('input')?.click()`);
      assert.equal(await fill('input[aria-label="基金配置理由"]', 'Isolated settlement source'), true);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="基金平台资料与只读对账"] label')].find(x => x.textContent.includes('明确追加本地配置版本'))?.querySelector('input')?.click()`);
      assert.equal(await click('确认保存基金平台配置'), true);
      await waitFor(`document.querySelector('select[aria-label="本地基金账户"]')?.value !== 'new'`);
      if(fundDraftSaveMode) {
        await waitFor(`document.querySelector('input[aria-label="基金配置理由"]')?.value === ''`);
        assert.equal(await page.evaluate(`document.querySelector('input[aria-label="基金账户本地别名"]')?.value`),'Synthetic settlement fund account','the saved account selection retains its persisted label');
      }
      await page.evaluate(`document.querySelector('[aria-label="手工抄录基金对账单"] summary')?.click()`);
      const fundDay = new Date(Date.now() - 86_400_000).toISOString().slice(0, 10);
      for (const [label, value] of [['抄录基金标识', 'SYNSETTLE'], ['抄录基金份额', '10'], ['抄录基金净值', '2'],
        ['抄录份额截止', fundDay], ['抄录净值日期', fundDay], ['抄录披露日期', fundDay],
        ['抄录原件来源', 'Isolated fund statement']]) {
        assert.equal(await fill(`input[aria-label="${label}"]`, value), true);
      }
      assert.equal(await choose('select[aria-label="抄录净值状态"]', 'confirmed'), true);
      await page.evaluate(`document.querySelectorAll('[aria-label="手工抄录基金对账单"] input[type="checkbox"]').forEach(x=>x.click())`);
      assert.equal(await click('归档并预览手工抄录'), true);
      await waitFor(`!!document.querySelector('[aria-label="基金声明确认预览"]')`);
      await page.evaluate(`document.querySelector('[aria-label="基金声明确认预览"] input[type="checkbox"]')?.click()`);
      assert.equal(await click('明确确认基金声明'), true);
      await waitFor(`!document.querySelector('[aria-label="基金声明确认预览"]') && [...document.querySelectorAll('[aria-label="基金平台资料与只读对账"] summary')].some(s=>s.textContent.includes('manual-SYNSETTLE-') && s.textContent.includes('已确认'))`);
      if(fundDraftSaveMode) assert.equal(await page.evaluate(`document.querySelector('input[aria-label="抄录原件来源"]')?.value`),'');
      if(fundContributionMode)await prepareFundContributionOpening({page,waitFor,click,fill,choose});
      await page.evaluate(`document.querySelector('[aria-label="本地基金候选与独立确认"]')?.setAttribute('open', '')`);
      assert.equal(await click('读取基金候选与投影'), true);
      await waitFor(`!!document.querySelector('select[aria-label="基金订单身份来源"] option:not([value=""])')`);
      const source = await page.evaluate(`document.querySelector('select[aria-label="基金订单身份来源"] option:not([value=""])')?.value`);
      assert.equal(await choose('select[aria-label="基金订单身份来源"]', source), true);
      assert.equal(await fill('input[aria-label="基金申请币种"]', 'CNY'), true);
      if(fundRedemptionMode)assert.equal(await choose('select[aria-label="基金申请种类"]','redeem'),true);
      assert.equal(await fill('input[aria-label="基金申请数值"]',fundRedemptionMode?'4':fundMergedContributionMode?'10':'20'),true);
      assert.equal(await fill('input[aria-label="基金申请时间"]', String(fundContributionMode?Date.parse(fundDay+'T00:00Z')+1:Date.now() - 48 * 3_600_000)), true);
      assert.equal(await fill('input[aria-label="基金申请理由"]', fundRedemptionMode?'Synthetic independent redemption4 shares NAV2 gross8 net7 fee1':'Synthetic independent subscription'), true);
      assert.equal(await click('预览本地基金候选'), true);
      await waitFor(`document.querySelector('[aria-label="基金订单发布预览"]')?.textContent.includes('本地候选确认')`);
      await page.evaluate(`document.querySelector('[aria-label="基金订单发布预览"] input[type="checkbox"]')?.click()`);
      assert.equal(await click('明确保存基金本地记录'), true);
      const subscriptionSelector=fundContributionMode?`[...document.querySelectorAll('[aria-label^="本地候选 "]')].find(x=>x.querySelector('summary')?.textContent.includes('${fundRedemptionMode?'赎回':'申购'}')&&!x.querySelector('summary')?.textContent.includes('期初'))`:`document.querySelector('[aria-label^="本地候选 "]')`;
      await waitFor(`!!${subscriptionSelector}${fundContributionMode?`&&!document.querySelector('[aria-label="基金订单发布预览"]')&&!document.querySelector('select[aria-label="确认资料候选ID"]').disabled`:''}`);
      const orderId = await page.evaluate(`${subscriptionSelector}?.getAttribute('aria-label')?.slice('本地候选 '.length)`);
      assert.match(orderId, /^[0-9a-f]{32}$/);
      if(fundDraftSaveMode) {
        await waitFor(`document.querySelector('input[aria-label="基金申请理由"]')?.value === ''`);
        assert.equal(await page.evaluate(`document.querySelector('input[aria-label="基金申请数值"]')?.value`),'');
        assert.equal(await page.evaluate(`document.querySelector('select[aria-label="基金订单身份来源"]')?.value`),'');
      }
      await page.evaluate(`document.querySelector(${JSON.stringify(`[aria-label="本地候选 ${orderId}"]`)})?.setAttribute('open', '')`);
      const orderFingerprint = await page.evaluate(`document.querySelector(${JSON.stringify(`[aria-label="本地候选 ${orderId}"]`)})?.textContent.match(/订单来源指纹 ([0-9a-f]{64})/)?.[1]`);
      assert.match(orderFingerprint, /^[0-9a-f]{64}$/);
      const confirmationAt = fundRedemptionMode||fundMergedContributionMode?Date.parse(fundDay+'T00:00Z')+60000:Date.now() - 24 * 3_600_000;
      const confirmationRaw = JSON.stringify({ order_id: orderId, shares: fundRedemptionMode?'4':fundMergedContributionMode?'5':'10', value: fundRedemptionMode?'8':fundMergedContributionMode?'10':'20', nav: '2',
        confirmation_ms: confirmationAt, nav_ms: confirmationAt, disclosure_ms: confirmationAt + 60_000, status: 'confirmed' });
      await page.evaluate(`[...document.querySelectorAll('[aria-label="本地基金候选与独立确认"] details')].find(x=>x.querySelector('summary')?.textContent.includes('归档独立确认JSON'))?.setAttribute('open','')`);
      assert.equal(await choose('select[aria-label="确认资料候选ID"]', orderId), true);
      assert.equal(await page.evaluate(`(() => { const input=document.querySelector('input[aria-label="基金独立确认文件"]');const transfer=new DataTransfer();transfer.items.add(new File([${JSON.stringify(confirmationRaw)}],'confirm.json',{type:'application/json'}));input.files=transfer.files;input.dispatchEvent(new Event('change',{bubbles:true}));return input.files.length===1 })()`), true);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="本地基金候选与独立确认"] label')].find(x=>x.textContent.includes('确认具有该文件的本地存储和展示权限'))?.querySelector('input')?.click()`);
      if(fundContributionMode)console.log('G10 independent confirmation normal archive state:',JSON.stringify(await page.evaluate(`({order:${JSON.stringify(orderId)},selected:document.querySelector('select[aria-label="确认资料候选ID"]')?.value,files:document.querySelector('input[aria-label="基金独立确认文件"]')?.files.length,labels:[...document.querySelectorAll('[aria-label="本地基金候选与独立确认"] label')].filter(x=>x.querySelector('input[type=checkbox]')).map(x=>({text:x.textContent,checked:x.querySelector('input').checked})),buttons:[...document.querySelectorAll('[aria-label="本地基金候选与独立确认"] button')].map(x=>({text:x.textContent,disabled:x.disabled})),status:[...document.querySelectorAll('[aria-label="本地基金候选与独立确认"] [role=status]')].map(x=>x.textContent)})`)));
      assert.equal(await click('归档独立基金确认文件'), true);
      const confirmationSelector=fundContributionMode?`[...document.querySelectorAll('[aria-label^="基金确认资料 "]')].find(x=>x.textContent.includes(${JSON.stringify(createHash('sha256').update(confirmationRaw).digest('hex'))}))`:`document.querySelector('[aria-label^="基金确认资料 "]')`;
      await waitFor(`!!${confirmationSelector}`);
      await page.evaluate(`${confirmationSelector}?.setAttribute('open','')`);
      await waitFor(`!![...${confirmationSelector}.querySelectorAll('button')].find(x=>x.textContent==='预览独立基金确认'&&!x.matches(':disabled'))`);
      assert.equal(await page.evaluate(`(()=>{const b=[...${confirmationSelector}.querySelectorAll('button')].find(x=>x.textContent==='预览独立基金确认'&&!x.matches(':disabled'));b?.click();return !!b})()`),true);
      await waitFor(`document.querySelector('[aria-label="基金订单发布预览"]')?.textContent.includes('独立确认资料审阅')`);
      await page.evaluate(`document.querySelector('[aria-label="基金订单发布预览"] input[type="checkbox"]')?.click()`);
      assert.equal(await click('明确保存基金本地记录'), true);
      await waitFor(`document.querySelector(${JSON.stringify(`[aria-label="本地候选 ${orderId}"]`)})?.textContent.includes('有独立确认')&&!document.querySelector('[aria-label="基金订单发布预览"]')`);
      const confirmationId = await page.evaluate(`${confirmationSelector}?.getAttribute('aria-label')?.slice('基金确认资料 '.length)`);
      const confirmationHash = await page.evaluate(`document.querySelector(${JSON.stringify(`[aria-label="本地候选 ${orderId}"]`)})?.textContent.match(/原始SHA-256：([0-9a-f]{64})/)?.[1]`);
      assert.match(confirmationId, /^[0-9a-f]{32}$/);
      assert.match(confirmationHash, /^[0-9a-f]{64}$/);
      await page.evaluate(`document.querySelector('[aria-label="基金结算与现金衔接"]')?.setAttribute('open','')`);
      assert.equal(await click('读取基金结算与现金'), true);
      await waitFor(`!!document.querySelector('select[aria-label="结算订单"] option[value=${JSON.stringify(orderId)}]')`);
      assert.equal(await choose('select[aria-label="结算订单"]', orderId), true);
      const settlementRaw = JSON.stringify({ order_id: orderId, confirmation_id: confirmationId,
        order_source_fingerprint: orderFingerprint, confirmation_evidence_fingerprint: confirmationHash,
        currency: 'CNY', source: fundSettlementMergeMode ? 'synthetic-allocation' : 'synthetic-bank', source_ref: fundSettlementMergeMode ? 'fund-order-1' : 'fund-debit-1', status: 'settled',
        settlement_ms: settlementAt, actual_amount: fundRedemptionMode?'7':fundSettlementSplitMode || fundSettlementMergeMode ? '11' : '22', fee_amount: fundRedemptionMode?'1':fundSettlementSplitMode || fundSettlementMergeMode ? '1' : '2',
        ...(fundSettlementSplitMode ? { split: { part_index: 1, part_count: 2, total_actual_amount: '22', total_fee_amount: '2' } } : {}),
        ...(fundSettlementMergeMode ? { merge: { allocation_index: 1, allocation_count: 2, cash_source: 'synthetic-bank', cash_source_ref: 'one-debit', total_actual_amount: '22', total_fee_amount: '2' } } : {}) });
      assert.equal(await page.evaluate(`(() => { const input=document.querySelector('input[aria-label="独立结算文件"]');const transfer=new DataTransfer();transfer.items.add(new File([${JSON.stringify(settlementRaw)}],'settlement.json',{type:'application/json'}));input.files=transfer.files;input.dispatchEvent(new Event('change',{bubbles:true}));return input.files.length===1 })()`), true);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="基金结算与现金衔接"] label')].find(x=>x.textContent.includes('确认具有结算原文的本地存储和展示权限'))?.querySelector('input')?.click()`);
      assert.equal(await click('归档基金结算文件'), true);
      const settlementSelector=`[...document.querySelectorAll('[aria-label^="结算来源 "]')].find(x=>x.textContent.includes(${JSON.stringify(createHash('sha256').update(settlementRaw).digest('hex'))}))`;
      await waitFor(`!!${settlementSelector}&&!!${settlementSelector}.querySelector('button:not(:disabled)')`);
      await page.evaluate(`${settlementSelector}.open=true`);
      assert.equal(await page.evaluate(`(()=>{const b=${settlementSelector}.querySelector('button:not(:disabled)');b?.click();return !!b})()`),true);
      assert.equal(await choose('select[aria-label="结算现金账户"]', account), true);
      assert.equal(await choose('select[aria-label="现金衔接方式"]', 'link'), true);
      await waitFor(`!!document.querySelector('select[aria-label="已有现金事件"] option[value=${JSON.stringify(cashId)}]')`);
      assert.equal(await choose('select[aria-label="已有现金事件"]', cashId), true);
      assert.equal(await fill('input[aria-label="结算核对理由"]', 'Exact synthetic bank debit'), true);
      assert.equal(await click('预览基金现金衔接'), true);
      await waitFor(`!!document.querySelector('[aria-label="基金现金衔接预览"]')`);
      await page.evaluate(`document.querySelector('[aria-label="基金现金衔接预览"] input[type="checkbox"]')?.click()`);
      assert.equal(await click('明确保存基金现金衔接'), true);
      await waitFor(`!!document.querySelector('[aria-label^="结算回执 "]')&&!document.querySelector('[aria-label="基金现金衔接预览"]')`);
      const receiptId = await page.evaluate(`document.querySelector('[aria-label^="结算回执 "]')?.getAttribute('aria-label')?.slice('结算回执 '.length)`);
      assert.match(receiptId, /^[0-9a-f]{32}$/);
      if(fundContributionMode&&!fundMergedContributionMode){
        const saved=await runFundContribution({page,waitFor,click,fill,choose},{account,cashId,receiptId,settlementAt,fundDay,redemption:fundRedemptionMode,orderId,confirmationId,confirmationRaw,settlementRaw});
        console.log('G10 fund boundary: 45000ms idle before normal close/reopen; production rate limit unchanged');await new Promise(r=>setTimeout(r,45000));
        const close=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop;if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});assert.equal(close.status,0,close.stderr);
        await Promise.race([new Promise(r=>child.once('exit',r)),new Promise((_,reject)=>setTimeout(()=>reject(Error('fund contribution did not close normally')),15000))]);page.close();page=undefined;
        const reopenPort=await freeLocalPort();child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
        page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);await openSettingsAfterMount();assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);await page.evaluate(`document.querySelector('.identity-auth-main form').requestSubmit()`);await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest)')`);await verifyFundContribution({page,waitFor,click,fill,choose},saved);return;
      }
      if(fundDraftSaveMode) {
        await waitFor(`document.querySelector('input[aria-label="结算核对理由"]')?.value === ''`);
        assert.equal(await page.evaluate(`document.querySelector('select[aria-label="结算现金账户"]')?.value`),'');
        assert.equal(await page.evaluate(`document.querySelector('input[aria-label="基金独立确认文件"]')?.files.length`),0);
        assert.equal(await page.evaluate(`document.querySelector('input[aria-label="独立结算文件"]')?.files.length`),0);
        const snapshot=()=>page.evaluate(`({order:document.querySelector(${JSON.stringify(`[aria-label="本地候选 ${orderId}"]`)})?.textContent,confirmation:document.querySelector(${JSON.stringify(`[aria-label="基金确认资料 ${confirmationId}"]`)})?.textContent,settlement:document.querySelector(${JSON.stringify(`[aria-label="结算回执 ${receiptId}"]`)})?.textContent})`);
        const before=await snapshot();
        for(const body of Object.values(before))assert.equal(typeof body,'string');
        assert.match(before.order,new RegExp(orderFingerprint));
        assert.match(before.order,new RegExp(confirmationHash));
        assert.match(before.settlement,new RegExp(cashId));
        const closed=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:5000});
        assert.equal(closed.status,0,closed.stderr);
        await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(new Error('clean fund drafts must allow normal close without discarding')),7000))]);
        page.close();page=undefined;
        const reopenPort=await freeLocalPort();
        child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
        page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
        await openSettingsAfterMount();
        await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
        assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
        assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
        await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
        await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="基金中心"]')`);
        await page.evaluate(`document.querySelector('button[aria-label="基金中心"]')?.click()`);
        await waitFor(`!!document.querySelector('[aria-label="本地基金候选与独立确认"]')`);
        await page.evaluate(`document.querySelector('[aria-label="本地基金候选与独立确认"]').open=true;document.querySelector('[aria-label="基金结算与现金衔接"]').open=true`);
        assert.equal(await click('读取基金候选与投影'),true);
        await waitFor(`!!document.querySelector(${JSON.stringify(`[aria-label="本地候选 ${orderId}"]`)})`);
        assert.equal(await click('读取基金结算与现金'),true);
        await waitFor(`!!document.querySelector(${JSON.stringify(`[aria-label="本地候选 ${orderId}"]`)}) && !!document.querySelector(${JSON.stringify(`[aria-label="结算回执 ${receiptId}"]`)})`);
        assert.deepEqual(await snapshot(),before,'visible original order, independent confirmation and exact cash linkage survive normal close and login');
        console.log('G04 fund verified saves:',JSON.stringify({source,orderId,confirmationId,receiptId,cashId,orderFingerprint,confirmationHash,visible_chars:Object.fromEntries(Object.entries(before).map(([k,v])=>[k,v.length])),exact_reopened:true,source_quality:'isolated synthetic normal forms; not a securities trade or live platform'}));
        return;
      }
      if (fundSettlementMergeMode) {
        await waitFor(`document.querySelector('[aria-label="基金结算与现金衔接"]')?.textContent.includes('已分配 1/2 个订单')`);
        await page.evaluate(`document.querySelector('[aria-label="本地基金候选与独立确认"]')?.setAttribute('open','')`);
        assert.equal(await click('读取基金候选与投影'), true);
        await waitFor(`!!document.querySelector('select[aria-label="基金订单身份来源"] option:not([value=""])')`);
        assert.equal(await choose('select[aria-label="基金订单身份来源"]', source), true);
        assert.equal(await fill('input[aria-label="基金申请币种"]', 'CNY'), true);
        assert.equal(await fill('input[aria-label="基金申请数值"]',fundMergedContributionMode?'10':'20'),true);
        assert.equal(await fill('input[aria-label="基金申请时间"]', String(fundMergedContributionMode?Date.parse(fundDay+'T00:00Z')+2:Date.now() - 47 * 3_600_000)), true);
        assert.equal(await fill('input[aria-label="基金申请理由"]', 'Second independent subscription in one bank debit'), true);
        await waitFor(`[...document.querySelectorAll('[aria-label="本地基金候选与独立确认"] button')].some(x=>x.textContent.includes('预览本地基金候选') && !x.disabled)`);
        assert.equal(await click('预览本地基金候选'), true);
        await waitFor(`document.querySelector('[aria-label="基金订单发布预览"]')?.textContent.includes('本地候选确认')`);
        await page.evaluate(`document.querySelector('[aria-label="基金订单发布预览"] input[type="checkbox"]')?.click()`);
        assert.equal(await click('明确保存基金本地记录'), true);
        const secondOrderSelector=`[...document.querySelectorAll('[aria-label^="本地候选 "]')].find(x=>!x.getAttribute('aria-label').endsWith(${JSON.stringify(orderId)})&&x.querySelector('summary')?.textContent.includes('申购')&&!x.querySelector('summary')?.textContent.includes('期初'))`;
        await waitFor(`!!${secondOrderSelector}&&!document.querySelector('[aria-label="基金订单发布预览"]')&&!document.querySelector('select[aria-label="确认资料候选ID"]').disabled`);
        const secondOrderId = await page.evaluate(`${secondOrderSelector}?.getAttribute('aria-label')?.slice('本地候选 '.length)`);
        assert.match(secondOrderId, /^[0-9a-f]{32}$/);
        await page.evaluate(`document.querySelector(${JSON.stringify(`[aria-label="本地候选 ${secondOrderId}"]`)})?.setAttribute('open','')`);
        const secondOrderFingerprint = await page.evaluate(`document.querySelector(${JSON.stringify(`[aria-label="本地候选 ${secondOrderId}"]`)})?.textContent.match(/订单来源指纹 ([0-9a-f]{64})/)?.[1]`);
        assert.match(secondOrderFingerprint, /^[0-9a-f]{64}$/);
        const secondConfirmationRaw = JSON.stringify({ order_id: secondOrderId, shares: fundMergedContributionMode?'5':'10', value: fundMergedContributionMode?'10':'20', nav: '2',
          confirmation_ms: confirmationAt, nav_ms: confirmationAt, disclosure_ms: confirmationAt + 60_000, status: 'confirmed' });
        await page.evaluate(`[...document.querySelectorAll('[aria-label="本地基金候选与独立确认"] details')].find(x=>x.querySelector('summary')?.textContent.includes('归档独立确认JSON'))?.setAttribute('open','')`);
        assert.equal(await choose('select[aria-label="确认资料候选ID"]', secondOrderId), true);
        assert.equal(await page.evaluate(`(() => {const input=document.querySelector('input[aria-label="基金独立确认文件"]');const transfer=new DataTransfer();transfer.items.add(new File([${JSON.stringify(secondConfirmationRaw)}],'confirm-2.json',{type:'application/json'}));input.files=transfer.files;input.dispatchEvent(new Event('change',{bubbles:true}));return input.files.length===1})()`), true);
        await page.evaluate(`[...document.querySelectorAll('[aria-label="本地基金候选与独立确认"] label')].find(x=>x.textContent.includes('确认具有该文件的本地存储和展示权限'))?.querySelector('input:not(:checked)')?.click()`);
        assert.equal(await click('归档独立基金确认文件'), true);
        const secondConfirmationSelector=`[...document.querySelectorAll('[aria-label^="基金确认资料 "]')].find(x=>x.textContent.includes(${JSON.stringify(createHash('sha256').update(secondConfirmationRaw).digest('hex'))}))`;
        await waitFor(`!!${secondConfirmationSelector}&&!![...${secondConfirmationSelector}.querySelectorAll('button')].find(x=>x.textContent==='预览独立基金确认'&&!x.matches(':disabled'))`);
        await page.evaluate(`${secondConfirmationSelector}.open=true`);
        assert.equal(await page.evaluate(`(()=>{const b=[...${secondConfirmationSelector}.querySelectorAll('button')].find(x=>x.textContent==='预览独立基金确认'&&!x.matches(':disabled'));b?.click();return !!b})()`),true);
        await waitFor(`document.querySelector('[aria-label="基金订单发布预览"]')?.textContent.includes('独立确认资料审阅')`);
        await page.evaluate(`document.querySelector('[aria-label="基金订单发布预览"] input[type="checkbox"]')?.click()`);
        assert.equal(await click('明确保存基金本地记录'), true);
        await waitFor(`document.querySelector(${JSON.stringify(`[aria-label="本地候选 ${secondOrderId}"]`)})?.textContent.includes('有独立确认')&&!document.querySelector('[aria-label="基金订单发布预览"]')&&!document.querySelector('select[aria-label="确认资料候选ID"]').disabled`);
        const secondConfirmationId = await page.evaluate(`([...document.querySelectorAll('[aria-label^="基金确认资料 "]')].find(x=>x.textContent.includes('confirm-2.json')))?.getAttribute('aria-label')?.slice('基金确认资料 '.length)`);
        const secondConfirmationHash = await page.evaluate(`document.querySelector(${JSON.stringify(`[aria-label="本地候选 ${secondOrderId}"]`)})?.textContent.match(/原始SHA-256：([0-9a-f]{64})/)?.[1]`);
        assert.match(secondConfirmationId, /^[0-9a-f]{32}$/);
        assert.match(secondConfirmationHash, /^[0-9a-f]{64}$/);
        await page.evaluate(`document.querySelector('[aria-label="基金结算与现金衔接"]')?.setAttribute('open','')`);
        assert.equal(await click('读取基金结算与现金'), true);
        await waitFor(`!!document.querySelector('select[aria-label="结算订单"] option[value=${JSON.stringify(secondOrderId)}]')`);
        await page.evaluate(`[...document.querySelectorAll('[aria-label="基金结算与现金衔接"] details')].find(x=>x.querySelector('summary')?.textContent.includes('归档独立结算 JSON'))?.setAttribute('open','')`);
        assert.equal(await choose('select[aria-label="结算订单"]', secondOrderId), true);
        const secondRaw = JSON.stringify({order_id:secondOrderId,confirmation_id:secondConfirmationId,order_source_fingerprint:secondOrderFingerprint,confirmation_evidence_fingerprint:secondConfirmationHash,currency:'CNY',source:'synthetic-allocation',source_ref:'fund-order-2',status:'settled',settlement_ms:settlementAt,actual_amount:'11',fee_amount:'1',merge:{allocation_index:2,allocation_count:2,cash_source:'synthetic-bank',cash_source_ref:'one-debit',total_actual_amount:'22',total_fee_amount:'2'}});
        assert.equal(await page.evaluate(`(() => {const input=document.querySelector('input[aria-label="独立结算文件"]');const transfer=new DataTransfer();transfer.items.add(new File([${JSON.stringify(secondRaw)}],'allocation-2.json',{type:'application/json'}));input.files=transfer.files;input.dispatchEvent(new Event('change',{bubbles:true}));return input.files.length===1})()`), true);
        await page.evaluate(`[...document.querySelectorAll('[aria-label="基金结算与现金衔接"] label')].find(x=>x.textContent.includes('确认具有结算原文的本地存储和展示权限'))?.querySelector('input:not(:checked)')?.click()`);
        await waitFor(`[...document.querySelectorAll('button')].some(x=>x.textContent.includes('归档基金结算文件') && !x.disabled)`);
        assert.equal(await click('归档基金结算文件'), true);
        const secondSettlementSelector=`[...document.querySelectorAll('[aria-label^="结算来源 "]')].find(x=>x.textContent.includes(${JSON.stringify(createHash('sha256').update(secondRaw).digest('hex'))}))`;
        await waitFor(`!!${secondSettlementSelector}&&!!${secondSettlementSelector}.querySelector('button:not(:disabled)')`);
        await page.evaluate(`${secondSettlementSelector}.open=true`);
        assert.equal(await page.evaluate(`(()=>{const b=${secondSettlementSelector}.querySelector('button:not(:disabled)');b?.click();return !!b})()`),true);
        assert.equal(await choose('select[aria-label="结算现金账户"]', account), true);
        assert.equal(await choose('select[aria-label="现金衔接方式"]', 'link'), true);
        await waitFor(`!!document.querySelector('select[aria-label="已有现金事件"] option[value=${JSON.stringify(cashId)}]')`);
        assert.equal(await choose('select[aria-label="已有现金事件"]', cashId), true);
        assert.equal(await fill('input[aria-label="结算核对理由"]', 'Exact second order allocation to one debit'), true);
        assert.equal(await click('预览基金现金衔接'), true);
        await waitFor(`!!document.querySelector('[aria-label="基金现金衔接预览"]')`);
        await page.evaluate(`document.querySelector('[aria-label="基金现金衔接预览"] input[type="checkbox"]')?.click()`);
        assert.equal(await click('明确保存基金现金衔接'), true);
        await waitFor(`document.querySelector('[aria-label="基金结算与现金衔接"]')?.textContent.includes('已分配 2/2 个订单')&&!document.querySelector('[aria-label="基金现金衔接预览"]')`);
        const linked = await page.evaluate(`([...document.querySelectorAll('[aria-label^="结算回执 "]')].map(x=>x.textContent.match(/冻结现金事件 ([0-9a-f]{32})/)?.[1]))`);
        assert.deepEqual(linked,[cashId,cashId]);
        let mergedSaved;
        if(fundMergedContributionMode){
          const secondReceiptId=await page.evaluate(`[...document.querySelectorAll('[aria-label^="结算回执 "]')].find(x=>!x.getAttribute('aria-label').endsWith(${JSON.stringify(receiptId)}))?.getAttribute('aria-label').slice('结算回执 '.length)`);
          assert.match(secondReceiptId,/^[0-9a-f]{32}$/);
          mergedSaved=await runFundContribution({page,waitFor,click,fill,choose},{account,cashId,receiptId,settlementAt,fundDay,merged:true,orders:[{orderId,confirmationId,confirmationRaw,settlementRaw,receiptId},{orderId:secondOrderId,confirmationId:secondConfirmationId,confirmationRaw:secondConfirmationRaw,settlementRaw:secondRaw,receiptId:secondReceiptId}]});
          console.log('G10 merged boundary: 45000ms idle before normal close/reopen; production rate limit unchanged');await new Promise(r=>setTimeout(r,45000));
        }
        const closed = spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:5000});
        assert.equal(closed.status,0,closed.stderr);
        await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(new Error('merged native window did not close')),7000))]);
        page.close();page=undefined;
        const reopenPort=await freeLocalPort();
        child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
        page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
        await openSettingsAfterMount();
        await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
        assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
        assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
        await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
        await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="基金中心"]')`);
        if(fundMergedContributionMode){await verifyFundContribution({page,waitFor,click,fill,choose},mergedSaved);return;}
        await page.evaluate(`document.querySelector('button[aria-label="基金中心"]')?.click()`);
        await waitFor(`!!document.querySelector('[aria-label="基金结算与现金衔接"]')`);
        await page.evaluate(`document.querySelector('[aria-label="基金结算与现金衔接"]')?.setAttribute('open','')`);
        assert.equal(await click('读取基金结算与现金'),true);
        await waitFor(`document.querySelector('[aria-label="基金结算与现金衔接"]')?.textContent.includes('已分配 2/2 个订单')`);
        return;
      }
      if (fundSettlementSplitMode) {
        await waitFor(`document.querySelector('[aria-label="基金结算与现金衔接"]')?.textContent.includes('已保存 1/2 笔独立结算')`);
        await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
        await waitFor(`!!document.querySelector('select[aria-label="事件类型"]')`);
        assert.equal(await choose('select[aria-label="事件类型"]', 'cash'), true);
        assert.equal(await fillLedger('现金变化', '-11'), true);
        const secondAt = settlementAt + 60_000;
        const secondLocal = new Date(secondAt - new Date().getTimezoneOffset() * 60_000).toISOString().slice(0, 16);
        assert.equal(await fillLedger('事件时点', secondLocal), true);
        assert.equal(await fillLedger('同一时点的明确顺序', '1'), true);
        assert.equal(await fillLedger('来源依据', 'Isolated second split bank debit'), true);
        await page.evaluate(`document.querySelector('.ledger-form')?.closest('form')?.requestSubmit()`);
        await waitFor(`!!document.querySelector('.ledger-preview')`);
        await page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]')?.click()`);
        assert.equal(await click('确认写入'), true);
        await waitFor(`!document.querySelector('.ledger-preview') && document.querySelector('[aria-label="当前账本"]')?.textContent.includes('Isolated second split bank debit')`);
        const secondCashId = await page.evaluate(`(() => { const p=[...document.querySelectorAll('[aria-label="当前账本"] p')].find(x=>x.textContent.includes('Isolated second split bank debit')); return p?.querySelector('small.ledger-id')?.textContent.replace('事件 ','') })()`);
        assert.match(secondCashId, /^[0-9a-f]{32}$/);
        await page.evaluate(`document.querySelector('button[aria-label="基金中心"]')?.click()`);
        await waitFor(`!!document.querySelector('[aria-label="基金结算与现金衔接"]')`);
        await page.evaluate(`document.querySelector('[aria-label="基金结算与现金衔接"]')?.setAttribute('open','')`);
        assert.equal(await click('读取基金结算与现金'), true);
        await page.evaluate(`[...document.querySelectorAll('[aria-label="基金结算与现金衔接"] details')].find(x=>x.querySelector('summary')?.textContent.includes('归档独立结算 JSON'))?.setAttribute('open','')`);
        assert.equal(await choose('select[aria-label="结算订单"]', orderId), true);
        const secondRaw = JSON.stringify({ order_id: orderId, confirmation_id: confirmationId,
          order_source_fingerprint: orderFingerprint, confirmation_evidence_fingerprint: confirmationHash,
          currency: 'CNY', source: 'synthetic-bank', source_ref: 'fund-debit-2', status: 'settled',
          settlement_ms: secondAt, actual_amount: '11', fee_amount: '1',
          split: { part_index: 2, part_count: 2, total_actual_amount: '22', total_fee_amount: '2' } });
        assert.equal(await page.evaluate(`(() => { const input=document.querySelector('input[aria-label="独立结算文件"]');const transfer=new DataTransfer();transfer.items.add(new File([${JSON.stringify(secondRaw)}],'part-2.json',{type:'application/json'}));input.files=transfer.files;input.dispatchEvent(new Event('change',{bubbles:true}));return input.files.length===1 })()`), true);
        await page.evaluate(`[...document.querySelectorAll('[aria-label="基金结算与现金衔接"] label')].find(x=>x.textContent.includes('确认具有结算原文的本地存储和展示权限'))?.querySelector('input:not(:checked)')?.click()`);
        await waitFor(`[...document.querySelectorAll('button')].some(x=>x.textContent.includes('归档基金结算文件') && !x.disabled)`);
        assert.equal(await click('归档基金结算文件'), true);
        await waitFor(`!![...document.querySelectorAll('[aria-label^="结算来源 "]')].find(x=>x.textContent.includes('part-2.json'))`);
        await page.evaluate(`[...document.querySelectorAll('[aria-label^="结算来源 "]')].find(x=>x.textContent.includes('part-2.json'))?.setAttribute('open','')`);
        assert.equal(await page.evaluate(`(() => {const button=[...document.querySelectorAll('[aria-label^="结算来源 "]')].find(x=>x.textContent.includes('part-2.json'))?.querySelector('button');button?.click();return !!button})()`), true);
        assert.equal(await choose('select[aria-label="结算现金账户"]', account), true);
        assert.equal(await choose('select[aria-label="现金衔接方式"]', 'link'), true);
        await waitFor(`!!document.querySelector('select[aria-label="已有现金事件"] option[value=${JSON.stringify(secondCashId)}]')`);
        assert.equal(await choose('select[aria-label="已有现金事件"]', secondCashId), true);
        assert.equal(await fill('input[aria-label="结算核对理由"]', 'Exact second split bank debit'), true);
        assert.equal(await click('预览基金现金衔接'), true);
        await waitFor(`!!document.querySelector('[aria-label="基金现金衔接预览"]')`);
        await page.evaluate(`document.querySelector('[aria-label="基金现金衔接预览"] input[type="checkbox"]')?.click()`);
        assert.equal(await click('明确保存基金现金衔接'), true);
        await waitFor(`document.querySelector('[aria-label="基金结算与现金衔接"]')?.textContent.includes('已保存 2/2 笔独立结算')`);
        const closed = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
          `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],
          { windowsHide: true, encoding: 'utf8', timeout: 5000 });
        assert.equal(closed.status, 0, closed.stderr);
        await Promise.race([new Promise(resolve => child.once('exit', resolve)),new Promise((_,reject)=>setTimeout(()=>reject(new Error('split native window did not close')),7000))]);
        page.close(); page=undefined;
        const reopenPort=await freeLocalPort();
        child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
        page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
        await openSettingsAfterMount();
        await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
        assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
        assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
        await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
        await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="基金中心"]')`);
        await page.evaluate(`document.querySelector('button[aria-label="基金中心"]')?.click()`);
        await waitFor(`!!document.querySelector('[aria-label="基金结算与现金衔接"]')`);
        await page.evaluate(`document.querySelector('[aria-label="基金结算与现金衔接"]')?.setAttribute('open','')`);
        assert.equal(await click('读取基金结算与现金'),true);
        await waitFor(`document.querySelector('[aria-label="基金结算与现金衔接"]')?.textContent.includes('已保存 2/2 笔独立结算')`);
        return;
      }
      await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
      await waitFor(`!!document.querySelector('select[aria-label="事件类型"]')`);
      assert.equal(await choose('select[aria-label="事件类型"]', 'reverse_cash'), true);
      await waitFor(`!!document.querySelector('select[aria-label="原现金记录"] option[value=${JSON.stringify(cashId)}]')`);
      assert.equal(await choose('select[aria-label="原现金记录"]', cashId), true);
      assert.equal(await fillLedger('来源依据', 'Isolated correction of linked bank debit'), true);
      await page.evaluate(`document.querySelector('.ledger-form')?.closest('form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.ledger-preview')`);
      await page.evaluate(`document.querySelector('.ledger-preview input[type="checkbox"]')?.click()`);
      assert.equal(await click('确认写入'), true);
      await waitFor(`!document.querySelector('.ledger-preview') && document.querySelector('[aria-label="当前账本"]')?.textContent.includes(${JSON.stringify(`现金冲正 · 原事件 ${cashId}`)})`);
      await waitFor(`document.querySelector('[aria-label="当前账本"] .ledger-metrics div:first-child strong')?.textContent === '1000'`);
      await page.evaluate(`document.querySelector('button[aria-label="基金中心"]')?.click()`);
      await waitFor(`!!document.querySelector('[aria-label="基金结算与现金衔接"]')`);
      await page.evaluate(`document.querySelector('[aria-label="基金结算与现金衔接"]')?.setAttribute('open','')`);
      assert.equal(await click('读取基金结算与现金'), true);
      await waitFor(`document.querySelector(${JSON.stringify(`[aria-label="结算回执 ${receiptId}"]`)})?.textContent.includes('现金已修订或冲正，须复核')`);
      await page.evaluate(`document.querySelector('button[aria-label="提醒中心"]')?.click()`);
      await waitFor(`document.querySelector('[aria-label="基金结算现金关联待复核"]')?.textContent.includes(${JSON.stringify(receiptId)})`);
      assert.equal(await page.evaluate(`(() => {const button=document.querySelector(${JSON.stringify(`button[aria-label="打开基金结算回执 ${receiptId}"]`)});button?.click();return !!button})()`), true);
      await waitFor(`document.querySelector(${JSON.stringify(`[aria-label="结算回执 ${receiptId}"]`)})?.open === true`);
      await waitFor(`document.querySelector(${JSON.stringify(`[aria-label="结算回执 ${receiptId}"]`)})?.textContent.includes('现金已修订或冲正，须复核')`);
      assert.match(await page.evaluate(`document.querySelector(${JSON.stringify(`[aria-label="结算回执 ${receiptId}"]`)})?.textContent ?? ''`), /现金已修订或冲正，须复核/);
      await page.evaluate(`document.querySelector('button[aria-label="提醒中心"]')?.click()`);
      await waitFor(`!!document.querySelector(${JSON.stringify(`button[aria-label="确认基金结算提醒 ${receiptId}"]`)})`);
      await page.evaluate(`document.querySelector(${JSON.stringify(`button[aria-label="确认基金结算提醒 ${receiptId}"]`)})?.click()`);
      await waitFor(`document.querySelector('[aria-label="基金结算现金关联待复核"]')?.textContent.includes('已确认')`);
      const closed = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
        `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],
        { windowsHide: true, encoding: 'utf8', timeout: 5000 });
      assert.equal(closed.status, 0, closed.stderr);
      await Promise.race([new Promise(resolve => child.once('exit', resolve)),
        new Promise((_, reject) => setTimeout(() => reject(new Error('fund alert native window did not close')), 7000))]);
      page.close(); page = undefined;
      const reopenPort = await freeLocalPort();
      child = spawn(exe, [], { cwd: dirname(exe), stdio: 'ignore',
        env: { ...process.env, APPDATA: join(root, 'Roaming'), LOCALAPPDATA: join(root, 'Local'),
          NANFENG_FOUNDATION_PROBE_ROOT: root, WEBVIEW2_USER_DATA_FOLDER: join(root, 'WebView2'),
          WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${reopenPort}` } });
      page = await connectPage((await waitForPage(reopenPort, child)).webSocketDebuggerUrl);
      await waitFor(`!!document.querySelector('.investment-workspace.is-guest button[aria-label="设置"]')`);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
      assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
      assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
      await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="提醒中心"]')`);
      await page.evaluate(`document.querySelector('button[aria-label="提醒中心"]')?.click()`);
      await waitFor(`document.querySelector('button[aria-label="提醒中心"]')?.getAttribute('aria-current') === 'page'`);
      await waitFor(`document.querySelector('[aria-label="基金结算现金关联待复核"]')?.textContent.includes(${JSON.stringify(receiptId)})`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="基金结算现金关联待复核"]')?.textContent ?? ''`), /已确认/);
      return;
    }
    if (process.env.NANFENG_NATIVE_UI_SHELL_PROBE === '1') {
      const screenshotDir = process.env.NANFENG_NATIVE_UI_SCREENSHOT_DIR;
      assert.ok(screenshotDir && existsSync(screenshotDir), 'screenshot directory must exist');
      assert.equal(await page.evaluate(`document.querySelectorAll('.investment-nav button').length`), 10);
      await waitFor(`!!document.querySelector('.ledger-holdings-card .ledger-holdings-inspector')`);
      await page.screenshot(join(screenshotDir, 'signed-in-holdings.png'));
      await page.evaluate(`document.querySelector('button[aria-label="公司研究"]')?.click()`);
      await waitFor(`!!document.querySelector('.research-workbench-grid') && getComputedStyle(document.querySelector('.research-workbench-grid')).gridTemplateColumns.includes('px')`);
      await page.screenshot(join(screenshotDir, 'signed-in-research.png'));
      await page.evaluate(`document.querySelector('button[aria-label="首页"]')?.click()`);
      await waitFor(`!!document.querySelector('[aria-label="首页真实组合汇总"]')`);
      await page.screenshot(join(screenshotDir, 'signed-in-overview.png'));
      return;
    }
    if (process.env.NANFENG_NATIVE_DIVIDEND_CASH_PROBE === '1' || process.env.NANFENG_NATIVE_INTEREST_CASH_PROBE === '1' || process.env.NANFENG_NATIVE_FEE_TAX_CASH_PROBE === '1') {
      const interestCash = process.env.NANFENG_NATIVE_INTEREST_CASH_PROBE === '1';
      const expenseCash = process.env.NANFENG_NATIVE_FEE_TAX_CASH_PROBE === '1';
      const cashLabel = expenseCash ? '费用税款' : interestCash ? '利息' : '分红';
      const expectedTotal = expenseCash ? '已证明声明支出小计：-3 USD' : `已证明声明${interestCash ? '利息现金' : '现金'}小计：3 USD`;
      const checkFxSplit = async () => {
        if (process.env.NANFENG_NATIVE_G10_FX_SPLIT_PROBE !== '1') return;
        assert.equal(await click('读取账户金额贡献'), true);
        await waitFor(`document.querySelector('[aria-label="冻结账户原币与汇率拆分"]')?.textContent.includes('原币变化（按期末汇率）：-3 USD；汇率变化：0 USD')`);
        const text=await page.evaluate(`document.querySelector('[aria-label="冻结账户原币与汇率拆分"]')?.textContent`);
        assert.match(text,/不是证券价格或因果归因/);
        assert.match(text,/FX 观察 同币/);
      };
      const account = await page.evaluate(`document.querySelector('select[aria-label="当前账户"]')?.value`);
      assert.match(account, /^[0-9a-f]{32}$/);
      assert.equal(await fillLedger('现金变化', expenseCash ? '-3' : '3'), true);
      assert.equal(await fillLedger('事件时点', '2026-09-10T12:00'), true);
      assert.equal(await fillLedger('同一时点的明确顺序', '1'), true);
      assert.equal(await fillLedger('来源依据', `Synthetic owner-reviewed ${expenseCash ? 'fee' : interestCash ? 'interest' : 'dividend'} cash row`), true);
      await page.evaluate(`document.querySelector('.ledger-form')?.closest('form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.ledger-preview')`);
      await page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]')?.click()`);
      assert.equal(await click('确认写入'), true);
      await waitFor(`!document.querySelector('.ledger-preview')`);
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitFor(`document.querySelector('[aria-label="组合范围映射"]')?.open && !!document.querySelector('[aria-label="范围现金 ${account}"]')`);
      assert.equal(await fill('input[aria-label="组合范围名称"]', 'Synthetic dividend cash scope'), true);
      await page.evaluate(`document.querySelector('[aria-label="范围现金 ${account}"]')?.click()`);
      assert.equal(await fill('input[aria-label="组合范围核对理由"]', 'One original cash account'), true);
      assert.equal(await click('预览所选组合范围'), true);
      await waitFor(`!!document.querySelector('[aria-label="组合范围确认预览"]')`);
      await page.evaluate(`document.querySelector('[aria-label="组合范围确认预览"] input[type=checkbox]')?.click()`);
      assert.equal(await click('确认保存组合范围'), true);
      await waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"]')?.value`);
      const scopeId = await page.evaluate(`document.querySelector('select[aria-label="已确认组合范围"]')?.value`);
      assert.equal(await fill('input[aria-label="收益期初 UTC 日期时间"]', '2026-09-02T00:00'), true);
      assert.equal(await click('读取范围收益来源'), true);
      await waitFor(`document.querySelectorAll('[aria-label="范围收益分析"] fieldset').length === 1`);
      assert.equal(await choose('select[aria-label="现金流类别 1"]', expenseCash ? 'fee' : interestCash ? 'interest' : 'dividend'), true);
      assert.equal(await fill('input[aria-label="现金流依据 1"]', 'Owner checked synthetic cash row'), true);
      await page.evaluate(`(() => { const input=[...document.querySelectorAll('[aria-label="范围收益分析"] fieldset input')].find(x=>x.type==='text' && !x.hasAttribute('aria-label')); if(input){Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(input,'synthetic dividend row 1');input.dispatchEvent(new Event('input',{bubbles:true}));} })()`);
      await page.evaluate(`document.querySelector('[aria-label="范围收益分析"] fieldset input[type="checkbox"]')?.click()`);
      assert.equal(await fill('input[aria-label="收益审阅说明"]', 'Owner reviewed original cash and category'), true);
      await page.evaluate(`document.querySelector('input[aria-label="确认收益口径"]')?.click()`);
      assert.equal(await click('预览范围收益'), true);
      await waitFor(`!!document.querySelector('[aria-label="预览范围收益"]')`);
      await page.evaluate(`document.querySelector('input[aria-label="确认冻结收益"]')?.click()`);
      assert.equal(await click('冻结范围收益'), true);
      await waitFor(`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].some(x=>x.textContent.startsWith('收益冻结 '))`);
      const frozenId = await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].find(x=>x.textContent.startsWith('收益冻结 '))?.textContent.trim().split(' ')[1]`);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] details')].find(x=>x.querySelector('summary')?.textContent.trim()==='收益冻结 ${frozenId}')?.setAttribute('open','')`);
      assert.equal(await click(`读取本人${cashLabel}现金声明`), true);
      await waitFor(`document.querySelector('[aria-label="冻结的本人${cashLabel}现金声明"]')?.textContent.includes(${JSON.stringify(expectedTotal)})`);
      await checkFxSplit();
      const close = spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});
      assert.equal(close.status,0,close.stderr);
      await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(new Error('dividend window did not close')),7000))]);
      page.close();page=undefined;
      const reopenPort=await freeLocalPort();
      child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
      await waitFor(`!!document.querySelector('.investment-workspace.is-guest') && !!document.querySelector('button[aria-label="设置"]')`);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
      assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
      assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
      await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace')`);
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"] option[value="${scopeId}"]')`);
      assert.equal(await choose('select[aria-label="已确认组合范围"]',scopeId),true);
      for(let attempt=0;attempt<3;attempt++){
        if(await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].some(x=>x.textContent.trim()==='收益冻结 ${frozenId}')`))break;
        await waitFor(`!![...document.querySelectorAll('[aria-label="范围收益分析"] button')].find(x=>x.textContent.trim()==='读取收益冻结历史'&&!x.disabled)`);
        assert.equal(await click('读取收益冻结历史'),true);
        await new Promise(resolve=>setTimeout(resolve,1000));
      }
      await waitFor(`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].some(x=>x.textContent.trim()==='收益冻结 ${frozenId}')`);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] details')].find(x=>x.querySelector('summary')?.textContent.trim()==='收益冻结 ${frozenId}')?.setAttribute('open','')`);
      assert.equal(await click(`读取本人${cashLabel}现金声明`),true);
      await waitFor(`document.querySelector('[aria-label="冻结的本人${cashLabel}现金声明"]')?.textContent.includes(${JSON.stringify(expectedTotal)})`);
      await checkFxSplit();
      return;
    }
    if (process.env.NANFENG_NATIVE_TRANSFER_COST_PROBE === '1') {
      const debitAccount = await page.evaluate(`document.querySelector('select[aria-label="当前账户"]')?.value`);
      assert.match(debitAccount, /^[0-9a-f]{32}$/);
      assert.equal(await click('新建账户'), true);
      await waitFor(`document.querySelector('.ledger-form label')?.textContent.includes('账户名称')`);
      assert.equal(await fillLedger('账户名称', 'Synthetic credit account'), true);
      assert.equal(await choose('select[aria-label="账户原币"]', 'CNY'), true);
      assert.equal(await fillLedger('明确期初现金', '1000'), true);
      assert.equal(await fillLedger('期初时点', '2026-09-01T00:00'), true);
      assert.equal(await fillLedger('来源依据', 'Isolated transfer credit opening'), true);
      await page.evaluate(`document.querySelector('.ledger-form')?.closest('form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.ledger-preview')`);
      await page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]')?.click()`);
      assert.equal(await click('确认写入'), true);
      await waitFor(`document.querySelector('.ledger-shell')?.innerText.includes('Synthetic credit account · 当前账本')`);
      const creditAccount = await page.evaluate(`document.querySelector('select[aria-label="当前账户"]')?.value`);
      assert.notEqual(creditAccount, debitAccount);
      const recordCash = async (account, amount, evidence) => {
        assert.equal(await choose('select[aria-label="当前账户"]', account), true);
        await waitFor(`document.querySelector('select[aria-label="当前账户"]')?.value === ${JSON.stringify(account)} && !!document.querySelector('.ledger-form input') && !document.querySelector('.ledger-form fieldset')?.disabled && document.querySelector('.ledger-shell')?.innerText.includes('当前账本')`);
        assert.equal(await fillLedger('现金变化', amount), true);
        assert.equal(await fillLedger('事件时点', '2026-09-10T12:00'), true);
        assert.equal(await fillLedger('同一时点的明确顺序', '1'), true);
        assert.equal(await fillLedger('来源依据', evidence), true);
        await page.evaluate(`document.querySelector('.ledger-form')?.closest('form')?.requestSubmit()`);
        try { await waitFor(`!!document.querySelector('.ledger-preview')`); }
        catch (error) { throw new Error(`${error}; cash form: ${JSON.stringify(await page.evaluate(`({values:[...document.querySelectorAll('.ledger-form input')].map(x=>[x.value,x.validationMessage]),status:[...document.querySelectorAll('.ledger-shell [role="status"]')].map(x=>x.textContent)})`))}`); }
        await page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]')?.click()`);
        assert.equal(await click('确认写入'), true);
        await waitFor(`!document.querySelector('.ledger-preview')`);
      };
      await recordCash(debitAccount, '-105', 'Synthetic transfer debit with 2 fee and 3 tax');
      await recordCash(creditAccount, '100', 'Synthetic transfer credit');
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitFor(`document.querySelector('[aria-label="组合范围映射"]')?.open && !!document.querySelector('[aria-label="范围现金 ${debitAccount}"]') && !!document.querySelector('[aria-label="范围现金 ${creditAccount}"]')`);
      assert.equal(await fill('input[aria-label="组合范围名称"]', 'Synthetic transfer cost scope'), true);
      await page.evaluate(`for(const id of [${JSON.stringify(debitAccount)},${JSON.stringify(creditAccount)}]){const input=document.querySelector('[aria-label="范围现金 '+id+'"]');if(input&&!input.checked)input.click()}`);
      assert.equal(await fill('input[aria-label="组合范围核对理由"]', 'Both original cash accounts'), true);
      assert.equal(await click('预览所选组合范围'), true);
      try { await waitFor(`!!document.querySelector('[aria-label="组合范围确认预览"]')`); }
      catch(error){throw new Error(`${error}; scope: ${JSON.stringify(await page.evaluate(`({text:document.querySelector('[aria-label="组合范围映射"]')?.innerText?.slice(-1600),checked:[...document.querySelectorAll('[aria-label^="范围现金 "]')].map(x=>[x.getAttribute('aria-label'),x.checked]),status:[...document.querySelectorAll('.ledger-shell [role="status"],.ledger-shell [role="alert"]')].map(x=>x.textContent)})`))}`);}
      await page.evaluate(`document.querySelector('[aria-label="组合范围确认预览"] input[type=checkbox]')?.click()`);
      assert.equal(await click('确认保存组合范围'), true);
      await waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"]')?.value`);
      const scopeId = await page.evaluate(`document.querySelector('select[aria-label="已确认组合范围"]')?.value`);
      assert.match(scopeId,/^[0-9a-f]{32}$/);
      assert.equal(await fill('input[aria-label="收益期初 UTC 日期时间"]', '2026-09-02T00:00'), true);
      assert.equal(await click('读取范围收益来源'), true);
      await waitFor(`document.querySelectorAll('[aria-label="范围收益分析"] fieldset').length === 2`);
      const flows = await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] fieldset')].map(x=>({text:x.querySelector('legend')?.textContent,id:x.querySelector('p')?.textContent}))`);
      assert.match(flows.map(x=>x.text).join(' '), /-105 CNY/);
      assert.match(flows.map(x=>x.text).join(' '), /100 CNY/);
      for (let index = 1; index <= 2; index++) {
        assert.equal(await choose(`select[aria-label="现金流类别 ${index}"]`, 'pair'), true);
        assert.equal(await fill(`input[aria-label="现金流依据 ${index}"]`, 'Human reviewed exact synthetic transfer pair'), true);
      }
      const pairIds = await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] fieldset')].map(x=>({id:x.querySelector('p')?.textContent?.match(/事件 ([0-9a-f]{32})/)?.[1],amount:x.querySelector('legend')?.textContent}))`);
      assert.equal(pairIds.length, 2);
      assert.ok(pairIds.every(x=>x.id));
      for (let index = 1; index <= 2; index++) {
        const other = pairIds[2-index].id;
        assert.equal(await choose(`[aria-label="范围收益分析"] fieldset:nth-of-type(${index}) select:not([aria-label])`, other), true);
        await page.evaluate(`document.querySelector('input[aria-label="填写非零转账费税 ${index}"]')?.click()`);
        for (const [label,value] of [['借方原币种（当前 CNY）','CNY'],['借方原币本金','100'],['借方费用','2'],['借方税费','3'],['原币分解与直接 FX 来源','Synthetic bank statement pair']]) {
          assert.equal(await fill(`input[aria-label="${label} ${index}"]`, value), true);
        }
      }
      assert.equal(await fill('input[aria-label="收益审阅说明"]', 'Both cash legs and original fees checked'), true);
      await page.evaluate(`document.querySelector('input[aria-label="确认收益口径"]')?.click()`);
      assert.equal(await click('预览范围收益'), true);
      await waitFor(`!!document.querySelector('[aria-label="预览范围收益"]')`);
      await page.evaluate(`document.querySelector('input[aria-label="确认冻结收益"]')?.click()`);
      assert.equal(await click('冻结范围收益'), true);
      await waitFor(`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].some(x=>x.textContent.startsWith('收益冻结 '))`);
      const frozenId = await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].find(x=>x.textContent.startsWith('收益冻结 '))?.textContent.trim().split(' ')[1]`);
      assert.match(frozenId, /^[0-9a-f]{32}$/);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] details')].find(x=>x.querySelector('summary')?.textContent.includes(${JSON.stringify('收益冻结')}) )?.setAttribute('open','')`);
      assert.equal(await click('读取已确认转账费税成本'), true);
      await waitFor(`document.querySelector('[aria-label="冻结的已确认转账费税成本"]')?.textContent.includes('已证明转账费税小计：-5 CNY')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="冻结的已确认转账费税成本"]')?.textContent ?? ''`), new RegExp(frozenId));
      const closeTransferApp = spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});
      assert.equal(closeTransferApp.status,0,closeTransferApp.stderr);
      await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(new Error('transfer cost window did not close')),7000))]);
      page.close();page=undefined;
      const reopenPort=await freeLocalPort();
      child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
      await openSettingsAfterMount();
      await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
      assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
      assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
      await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace')`);
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"] option[value="${scopeId}"]')`);
      assert.equal(await choose('select[aria-label="已确认组合范围"]',scopeId),true);
      await waitFor(`document.querySelector('select[aria-label="已确认组合范围"]')?.value==='${scopeId}' && document.querySelector('[aria-label="范围收益分析"]')?.textContent.includes('收益期初')`);
      await waitFor(`!![...document.querySelectorAll('[aria-label="范围收益分析"] button')].find(x=>x.textContent.trim()==='读取收益冻结历史'&&!x.disabled)`);
      let restored=false;
      for(let attempt=0;attempt<4&&!restored;attempt++){
        await waitFor(`!![...document.querySelectorAll('[aria-label="范围收益分析"] button')].find(x=>x.textContent.trim()==='读取收益冻结历史'&&!x.disabled)`);
        assert.equal(await click('读取收益冻结历史'),true);
        for(let tick=0;tick<20;tick++){
          restored=await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].some(x=>x.textContent.trim()==='收益冻结 ${frozenId}')`);
          if(restored)break;
          await new Promise(resolve=>setTimeout(resolve,100));
        }
      }
      assert.equal(restored,true,`frozen return missing after reread: ${JSON.stringify(await page.evaluate(`({text:document.querySelector('[aria-label="范围收益分析"]')?.innerText?.slice(-2200),summaries:[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].map(x=>x.textContent.trim())})`))}`);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] details')].find(x=>x.querySelector('summary')?.textContent.trim()==='收益冻结 ${frozenId}')?.setAttribute('open','')`);
      assert.equal(await click('读取已确认转账费税成本'),true);
      await waitFor(`document.querySelector('[aria-label="冻结的已确认转账费税成本"]')?.textContent.includes('已证明转账费税小计：-5 CNY')`);
      return;
    }
    if (process.env.NANFENG_NATIVE_RETURN_REVIEW_PROBE === '1') {
      const account = await page.evaluate(`document.querySelector('select[aria-label="当前账户"]')?.value`);
      assert.match(account, /^[0-9a-f]{32}$/);
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitFor(`document.querySelector('[aria-label="组合范围映射"]')?.open && !!document.querySelector('[aria-label="范围现金 ${account}"]')`);
      assert.equal(await fill('input[aria-label="组合范围名称"]', 'Synthetic return review scope'), true);
      await page.evaluate(`document.querySelector('[aria-label="范围现金 ${account}"]')?.click()`);
      assert.equal(await fill('input[aria-label="组合范围核对理由"]', 'Exact cash-only synthetic scope'), true);
      assert.equal(await click('预览所选组合范围'), true);
      await waitFor(`!!document.querySelector('[aria-label="组合范围确认预览"]')`);
      await page.evaluate(`document.querySelector('[aria-label="组合范围确认预览"] input[type=checkbox]')?.click()`);
      assert.equal(await click('确认保存组合范围'), true);
      await waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"]')?.value`);
      assert.equal(await fill('input[aria-label="收益期初 UTC 日期时间"]', '2026-09-02T00:00'), true);
      assert.equal(await click('读取范围收益来源'), true);
      await waitFor(`!!document.querySelector('input[aria-label="收益审阅说明"]')`);
      assert.equal(await fill('input[aria-label="收益审阅说明"]', 'First human review of synthetic cash scope'), true);
      await page.evaluate(`document.querySelector('input[aria-label="确认收益口径"]')?.click()`);
      assert.equal(await click('预览范围收益'), true);
      await waitFor(`!!document.querySelector('[aria-label="预览范围收益"]')`);
      await page.evaluate(`document.querySelector('input[aria-label="确认冻结收益"]')?.click()`);
      assert.equal(await click('冻结范围收益'), true);
      await waitFor(`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].filter(x => x.textContent.startsWith('收益冻结 ')).length === 1`);
      const firstId = await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].find(x => x.textContent.startsWith('收益冻结 '))?.textContent.trim()`);
      assert.equal(await click('读取范围收益来源'), true);
      await waitFor(`document.querySelector('input[aria-label="确认收益口径"]')?.checked === false && document.querySelector('input[aria-label="收益审阅说明"]')?.value === ''`);
      assert.equal(await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] button')].find(x => x.textContent.trim() === '预览范围收益')?.disabled`), true);
      assert.equal(await fill('input[aria-label="收益审阅说明"]', 'Second human review after source reread'), true);
      await page.evaluate(`document.querySelector('input[aria-label="确认收益口径"]')?.click()`);
      assert.equal(await click('预览范围收益'), true);
      await waitFor(`!!document.querySelector('[aria-label="预览范围收益"]')`);
      await page.evaluate(`document.querySelector('input[aria-label="确认冻结收益"]')?.click()`);
      assert.equal(await click('冻结范围收益'), true);
      await waitFor(`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].filter(x => x.textContent.startsWith('收益冻结 ')).length === 2`);
      const ids = await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].filter(x => x.textContent.startsWith('收益冻结 ')).map(x => x.textContent.trim())`);
      assert.equal(ids.length, 2);
      assert.ok(ids.includes(firstId));
      assert.notEqual(ids[0], ids[1]);
      return;
    }
    if (process.env.NANFENG_NATIVE_AI_SETTING_PROBE === '1') {
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      await waitFor(`document.querySelector('[aria-label="AI 服务与模型"]')?.innerText.includes('AI 已关闭')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="AI 服务与模型"]')?.innerText ?? ''`), /真实模型服务未接通/);
      await page.evaluate(`document.querySelector('[aria-label="AI 服务与模型"] button')?.click()`);
      await waitFor(`document.querySelector('[aria-label="AI 服务与模型"]')?.innerText.includes('当前身份允许本地合成 AI 候选动作')`);
      await page.evaluate(`document.querySelector('[aria-label="AI 服务与模型"] button')?.click()`);
      await waitFor(`document.querySelector('[aria-label="AI 服务与模型"]')?.innerText.includes('AI 已关闭')`);
      const closeAiApp = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`], {windowsHide:true, encoding:'utf8', timeout:15000});
      assert.equal(closeAiApp.status, 0, closeAiApp.stderr);
      await Promise.race([new Promise(resolve => child.once('exit', resolve)), new Promise((_, reject) => setTimeout(() => reject(new Error('native AI setting window did not close')), 7000))]);
      page.close(); page = undefined;
      const reopenPort = await freeLocalPort();
      child = spawn(exe, [], {cwd:dirname(exe), stdio:'ignore', env:{...process.env, APPDATA:join(root,'Roaming'), LOCALAPPDATA:join(root,'Local'), NANFENG_FOUNDATION_PROBE_ROOT:root, WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page = await connectPage((await waitForPage(reopenPort, child)).webSocketDebuggerUrl);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
    await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
      assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
      assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
      await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace')`);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      await waitFor(`document.querySelector('[aria-label="AI 服务与模型"]')?.innerText.includes('AI 已关闭')`);
      return;
    }
    if (process.env.NANFENG_NATIVE_IMPORTED_FUNDING_PROBE === '1' || process.env.NANFENG_NATIVE_SETTLED_IMPORTED_PROBE === '1' || process.env.NANFENG_NATIVE_TERM_DUE_PROBE === '1') {
      const activityCsv = 'Statement,Header,Field,Value\nStatement,Data,Period,"九月 1, 2026 - 九月 12, 2026"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n存款和取款,Header,货币,结算日期,描述,金额\n存款和取款,Data,USD,2026-09-02,Wrong synthetic term funding,-100\n存款和取款,Data,USD,2026-09-03,Correct synthetic term funding,-120\n存款和取款,Data,USD,2026-09-10,Old synthetic term receipt,122\n存款和取款,Data,USD,2026-09-04,Replacement synthetic funding,-140\n存款和取款,Data,USD,2026-09-11,Replacement synthetic receipt,142\n存款和取款,Data,总计,,,-96\n';
      assert.equal(await page.evaluate(`(() => { const input=document.querySelector('input[aria-label="选择 IBKR 中文活动报表只读归档"]'); if(!input||input.disabled)return false; const files=new DataTransfer(); files.items.add(new File([${JSON.stringify(activityCsv)}],'synthetic-term-correction.csv',{type:'text/csv'})); input.files=files.files; input.dispatchEvent(new Event('change',{bubbles:true})); return true; })()`),true);
      await waitFor(`!!document.querySelector('select[aria-label="存取款来源行"] option[value="8"]')`);
      assert.equal(await choose('select[aria-label="存取款来源行"]','8'),true);
      await waitFor(`!!document.querySelector('select[aria-label="存取款本地账户"] option:not([value=""])')`);
      const accountId=await page.evaluate(`document.querySelector('select[aria-label="存取款本地账户"] option:not([value=""])')?.value`);
      assert.match(accountId??'',/^[0-9a-f]{32}$/);
      assert.equal(await choose('select[aria-label="存取款本地账户"]',accountId),true);
      assert.equal(await fill('input[aria-label="存取款来源当地时点"]','2026-09-02T12:00:00'),true);
      assert.equal(await fill('input[aria-label="存取款 UTC 偏移"]','0'),true);
      assert.equal(await fill('input[aria-label="存取款映射依据"]','Synthetic U_SYN to isolated USD account'),true);
      assert.equal(await click('生成存取款预览'),true);
      await waitFor(`!!document.querySelector('[aria-label="存取款确认预览"]')`);
      await page.evaluate(`document.querySelector('input[aria-label="确认存取款来源与现金变化"]')?.click()`);
      assert.equal(await click('确认单笔现金入账'),true);
      await waitFor(`document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText.includes('已追加 -100 USD')`);
      await waitFor(`!![...document.querySelectorAll('select[aria-label="已保存来源"] option')].find(x=>x.textContent.includes('synthetic-term-correction.csv'))`);
      const fileId=await page.evaluate(`[...document.querySelectorAll('select[aria-label="已保存来源"] option')].find(x=>x.textContent.includes('synthetic-term-correction.csv'))?.value`);
      assert.match(fileId??'',/^[0-9a-f]{32}$/);
      assert.equal(await click('读取原文行入账回执'),true);
      await waitFor(`document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText.includes('原文行 8 已追加 -100 USD')`);
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitFor(`!!document.querySelector('[aria-label="定期存款"] select option:not([value=""])')`);
      await page.evaluate(`document.querySelector('[aria-label="定期存款"] details')?.setAttribute('open','')`);
      const fundingRoot=await page.evaluate(`document.querySelector('[aria-label="定期存款"] select option:not([value=""])')?.value`);
      assert.match(fundingRoot??'',/^[0-9a-f]{32}$/);
      assert.equal(await choose('[aria-label="定期存款"] select',fundingRoot),true);
      assert.equal(await fill('[aria-label="定期存款"] input[type=datetime-local]','2026-09-10T10:00'),true);
      assert.equal(await fill('[aria-label="定期存款"] input:not([type])','Synthetic imported term contract'),true);
      await page.evaluate(`document.querySelector('[aria-label="定期存款"] input[type=checkbox]')?.click()`);
      await waitFor(`!![...document.querySelectorAll('[aria-label="定期存款"] button')].find(x=>x.textContent.includes('确认登记')&&!x.disabled)`);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="定期存款"] button')].find(x=>x.textContent.includes('确认登记'))?.click()`);
      await waitFor(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('开户本金 100 USD')`);
      if (process.env.NANFENG_NATIVE_TERM_DUE_PROBE === '1') {
        const dueId = await page.evaluate(`document.querySelector('[aria-label="定期存款"] article[aria-label^="定存 "]')?.getAttribute('aria-label')?.slice(3) ?? ''`);
        assert.match(dueId, /^[0-9a-f]{32}$/);
        await page.evaluate(`document.querySelector('button[aria-label="首页"]')?.click()`);
        await waitFor(`document.querySelector('[aria-label="首页真实待办"]')?.innerText.includes(${JSON.stringify(dueId)})`);
        assert.match(await page.evaluate(`document.querySelector('[aria-label="首页真实待办"]')?.innerText ?? ''`), /定期存款[\s\S]*到期未到账/);
        await page.evaluate(`document.querySelector('button[aria-label="提醒中心"]')?.click()`);
        await waitFor(`document.querySelector('[aria-label="定存到期待核对"]')?.innerText.includes(${JSON.stringify(dueId)})`);
        assert.equal(await page.evaluate(`(() => {const button=document.querySelector(${JSON.stringify(`button[aria-label="核对定存 ${dueId}"]`)});button?.click();return !!button})()`), true);
        await waitFor(`document.querySelector(${JSON.stringify(`[aria-label="定存 ${dueId}"]`)})?.getAttribute('aria-current') === 'true'`);
        assert.match(await page.evaluate(`document.querySelector(${JSON.stringify(`[aria-label="定存 ${dueId}"]`)})?.innerText ?? ''`), /未收回本金 100/);
        await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
        await waitFor(`!!document.querySelector('[aria-label="统一账户与市场视图"] select[aria-label="终端账户"]')`);
        assert.equal(await choose('select[aria-label="终端账户"]', accountId), true);
        await waitFor(`!![...document.querySelectorAll('[aria-label="统一账户与市场视图"] button')].find(x => x.textContent.includes('读取账户持仓与行情状态') && !x.disabled)`);
        assert.equal(await click('读取账户持仓与行情状态'), true);
        await waitFor(`document.querySelector('[aria-label="终端只读结果"]')?.innerText.includes('现金')`);
        assert.equal(await page.evaluate(`!!document.querySelector('[aria-label="统一账户与市场视图"] [role="alert"]')`), false);
        const closeDue = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`], {windowsHide:true, encoding:'utf8', timeout:15000});
        assert.equal(closeDue.status, 0, closeDue.stderr);
        await Promise.race([new Promise(resolve => child.once('exit', resolve)), new Promise((_, reject) => setTimeout(() => reject(new Error('native term due window did not close')), 15000))]);
        page.close(); page = undefined;
        const reopenDuePort = await freeLocalPort();
        child = spawn(exe, [], {cwd:dirname(exe), stdio:'ignore', env:{...process.env, APPDATA:join(root,'Roaming'), LOCALAPPDATA:join(root,'Local'), NANFENG_FOUNDATION_PROBE_ROOT:root, WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenDuePort}`}});
        page = await connectPage((await waitForPage(reopenDuePort, child)).webSocketDebuggerUrl);
        await waitFor(`!!document.querySelector('button[aria-label="设置"]')`);
        await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
        await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
        assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
        assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
        await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
        await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="提醒中心"]')`);
        await page.evaluate(`document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="提醒中心"]')?.click()`);
        await waitFor(`document.querySelector('button[aria-label="提醒中心"]')?.getAttribute('aria-current') === 'page'`);
        await waitFor(`document.querySelector('[aria-label="定存到期待核对"]')?.innerText.includes(${JSON.stringify(dueId)})`);
        return;
      }
      await page.evaluate(`document.querySelector('[aria-label="更正定存导入现金开户来源"]')?.setAttribute('open','')`);
      const depositId=await page.evaluate(`document.querySelector('[aria-label="待更正导入定存"] option:not([value=""])')?.value`);
      assert.match(depositId??'',/^[0-9a-f]{32}$/);
      assert.equal(await choose('[aria-label="待更正导入定存"]',depositId),true);
      for(const [selector,value] of [
        ['替代活动报表文件 ID',fileId],['替代活动报表原文行号','9'],['替代导入现金 UTC 时点','2026-09-03T12:00'],
        ['替代来源 UTC 偏移','0'],['替代来源账户映射依据','Same verified U_SYN account'],['导入开户纠错依据','Synthetic corrected source line 9'],
      ])assert.equal(await fill(`input[aria-label="${selector}"]`,value),true);
      await waitFor(`!![...document.querySelectorAll('[aria-label="更正定存导入现金开户来源"] button')].find(x=>x.textContent.includes('预览导入来源与定存更正')&&!x.disabled)`);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="更正定存导入现金开户来源"] button')].find(x=>x.textContent.includes('预览导入来源与定存更正'))?.click()`);
      await waitFor(`!!document.querySelector('[aria-label="导入现金开户来源纠错预览"]')`);
      const preview=await page.evaluate(`document.querySelector('[aria-label="导入现金开户来源纠错预览"]')?.innerText??''`);
      assert.match(preview,/原本金 100 → 替代原文行本金 120 USD/);
      assert.match(preview,/原文行 8[\s\S]*金额 -100 USD/);
      assert.match(preview,/原文行 9[\s\S]*金额 -120 USD/);
      assert.match(preview,/账户现金 900 → 880 USD/);
      await page.evaluate(`document.querySelector('input[aria-label="本人确认导入来源更正"]')?.click()`);
      await waitFor(`!![...document.querySelectorAll('[aria-label="导入现金开户来源纠错预览"] button')].find(x=>x.textContent.includes('确认导入来源与定存更正')&&!x.disabled)`);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="导入现金开户来源纠错预览"] button')].find(x=>x.textContent.includes('确认导入来源与定存更正'))?.click()`);
      await waitFor(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('开户本金与现金更正历史 · 1 次')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="定期存款"]')?.innerText??''`),/开户本金 120 USD/);
      if (process.env.NANFENG_NATIVE_SETTLED_IMPORTED_PROBE === '1') {
        await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
        await waitFor(`!!document.querySelector('select[aria-label="存取款来源行"] option[value="10"]')`);
        assert.equal(await choose('select[aria-label="存取款来源行"]','10'),true);
        assert.equal(await fill('input[aria-label="存取款来源当地时点"]','2026-09-10T12:00:00'),true);
        assert.equal(await click('生成存取款预览'),true);
        await waitFor(`!!document.querySelector('[aria-label="存取款确认预览"]')`);
        await page.evaluate(`document.querySelector('input[aria-label="确认存取款来源与现金变化"]')?.click()`);
        assert.equal(await click('确认单笔现金入账'),true);
        await waitFor(`document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText.includes('已追加 122 USD')`);
        await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
        await waitFor(`!!document.querySelector('[aria-label="核对到期或提前支取"]')`);
        await page.evaluate(`document.querySelector('[aria-label="核对到期或提前支取"]')?.setAttribute('open','')`);
        assert.equal(await choose('[aria-label="核对到期或提前支取"] fieldset > label:nth-of-type(1) select',depositId),true);
        await waitFor(`!!document.querySelector('[aria-label="核对到期或提前支取"] fieldset > label:nth-of-type(3) select option:not([value=""])')`);
        const importedReceipt=await page.evaluate(`document.querySelector('[aria-label="核对到期或提前支取"] fieldset > label:nth-of-type(3) select option:not([value=""])')?.value`);
        assert.match(importedReceipt??'',/^[0-9a-f]{32}$/);
        assert.equal(await choose('[aria-label="核对到期或提前支取"] fieldset > label:nth-of-type(3) select',importedReceipt),true);
        assert.equal(await fill('[aria-label="核对到期或提前支取"] .comparison-grid label:nth-child(1) input','3'),true);
        assert.equal(await fill('[aria-label="核对到期或提前支取"] .comparison-grid label:nth-child(2) input','1'),true);
        assert.equal(await fill('[aria-label="核对到期或提前支取"] label:nth-of-type(4) input','Synthetic imported maturity receipt'),true);
        await page.evaluate(`document.querySelector('[aria-label="核对到期或提前支取"] input[type=checkbox]')?.click()`);
        assert.equal(await click('确认结清'),true);
        await waitFor(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('到期结清')`);
        await page.evaluate(`document.querySelector('[aria-label="更正已结清定存导入现金来源"]')?.setAttribute('open','')`);
        assert.equal(await choose('[aria-label="待更正含导入根定存"]',depositId),true);
        for(const [label,value] of [
          ['含导入根更正本金','140'],['含导入根更正开户时间','2026-09-04T12:00:00'],['含导入根更正结清时间','2026-09-11T12:00:00'],
          ['已结清替代开户文件 ID',fileId],['已结清替代开户原文行','11'],['已结清替代开户偏移','0'],['已结清替代开户映射依据','Same synthetic U_SYN account'],
          ['已结清替代到账文件 ID',fileId],['已结清替代到账原文行','12'],['已结清替代到账偏移','0'],['已结清替代到账映射依据','Same synthetic U_SYN account'],
          ['已结清导入纠错依据','Synthetic replacement statement rows 11 and 12'],
        ])assert.equal(await fill(`input[aria-label="${label}"]`,value),true);
        assert.equal(await click('预览已结清导入来源两端更正'),true);
        await waitFor(`!!document.querySelector('[aria-label="已结清导入来源两端纠错预览"]')`);
        const settlementPreview=await page.evaluate(`document.querySelector('[aria-label="已结清导入来源两端纠错预览"]')?.innerText??''`);
        assert.match(settlementPreview,/开户替代.*原文行 11.*-140 USD/s);
        assert.match(settlementPreview,/到账替代.*原文行 12.*142 USD/s);
        await page.evaluate(`document.querySelector('input[aria-label="本人确认已结清导入来源两端更正"]')?.click()`);
        assert.equal(await click('确认已结清导入来源更正'),true);
        await waitFor(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('已结清两端现金纠错历史 · 1 次')`);
      }
      const close=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});
      assert.equal(close.status,0,close.stderr);
      await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(new Error('native imported funding window did not close')),15000))]);
      page.close();page=undefined;
      const reopenPort=await freeLocalPort();
      child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
    await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]')&&!document.querySelector('.identity-auth-main fieldset')?.disabled`);
      assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
      assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
      await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace')`);
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitFor(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('开户本金与现金更正历史 · 1 次')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="定期存款"]')?.innerText??''`),process.env.NANFENG_NATIVE_SETTLED_IMPORTED_PROBE==='1'?/开户本金 140 USD/:/开户本金 120 USD/);
      if(process.env.NANFENG_NATIVE_SETTLED_IMPORTED_PROBE==='1'){
        await waitFor(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('已结清两端现金纠错历史 · 1 次')`);
        await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
        await waitFor(`!!document.querySelector('select[aria-label="已保存来源"] option:not([value=""])')`);
        assert.equal(await choose('select[aria-label="已保存来源"]',fileId),true);
        for(const [line,phrase] of [['10','已冲销，原记录保留'],['11','原文行 11 已追加 -140 USD'],['12','原文行 12 已追加 142 USD']]){
          assert.equal(await choose('select[aria-label="存取款来源行"]',line),true);
          assert.equal(await click('读取原文行入账回执'),true);
          await waitFor(`document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText.includes(${JSON.stringify(phrase)})`);
        }
        return;
      }
      await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
      await waitFor(`!!document.querySelector('select[aria-label="已保存来源"] option:not([value=""])')`);
      assert.equal(await choose('select[aria-label="已保存来源"]',fileId),true);
      await waitFor(`!!document.querySelector('select[aria-label="存取款来源行"] option[value="8"]')`);
      assert.equal(await choose('select[aria-label="存取款来源行"]','8'),true);
      assert.equal(await click('读取原文行入账回执'),true);
      await waitFor(`document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText.includes('已冲销，原记录保留')`);
      assert.equal(await choose('select[aria-label="存取款来源行"]','9'),true);
      assert.equal(await click('读取原文行入账回执'),true);
      await waitFor(`document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText.includes('原文行 9 已追加 -120 USD')`);
      return;
    }
    if (process.env.NANFENG_NATIVE_ACTIVITY_CASH_PROBE === '1') {
      const activityCsv = 'Statement,Header,Field,Value\nStatement,Data,Period,"九月 1, 2026 - 九月 2, 2026"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n存款和取款,Header,货币,结算日期,描述,金额\n存款和取款,Data,USD,2026-09-02,Synthetic deposit,10\n存款和取款,Data,总计,,,10\n现金报告,Header,货币总结,货币,总数,证券,期货,\n现金报告,Data,期末已结算现金,USD,1010,1010,0,\n现金报告,Data,期末已结算现金,基础货币总结,1010,1010,0,\n';
      assert.equal(await page.evaluate(`(() => { const input = document.querySelector('input[aria-label="选择 IBKR 中文活动报表只读归档"]'); if (!input || input.disabled) return false; const transfer = new DataTransfer(); transfer.items.add(new File([${JSON.stringify(activityCsv)}], 'synthetic-activity.csv', {type:'text/csv'})); input.files = transfer.files; input.dispatchEvent(new Event('change', {bubbles:true})); return true; })()`), true);
      await waitFor(`document.querySelector('[aria-label="文件导入与对账"]')?.innerText.includes('synthetic-activity.csv')`);
      const activityExplanation = await page.evaluate(`document.querySelector('[aria-label="文件导入与对账"]')?.textContent ?? ''`);
      assert.match(activityExplanation, /聚合交易不能作为逐笔成交确认/);
      assert.match(activityExplanation, /存取款明细须独立预览确认/);
      assert.doesNotMatch(activityExplanation, /尚不能确认入账/);
      await waitFor(`!!document.querySelector('[aria-label="存取款来源行"] option[value="8"]')`);
      assert.equal(await choose('select[aria-label="存取款来源行"]', '8'), true);
      const accountId = await page.evaluate(`document.querySelector('select[aria-label="存取款本地账户"] option:not([value=""])')?.value ?? ''`);
      assert.match(accountId, /^[0-9a-f]{32}$/);
      assert.equal(await choose('select[aria-label="存取款本地账户"]', accountId), true);
      assert.equal(await fill('input[aria-label="存取款来源当地时点"]', '2026-09-02T12:00:00'), true);
      assert.equal(await fill('input[aria-label="存取款 UTC 偏移"]', '0'), true);
      assert.equal(await fill('input[aria-label="存取款映射依据"]', 'Synthetic source U_SYN belongs to this isolated USD account'), true);
      assert.equal(await click('生成存取款预览'), true);
      await waitFor(`document.querySelector('[aria-label="存取款确认预览"]')?.innerText.includes('1010 USD')`);
      await page.evaluate(`document.querySelector('input[aria-label="确认存取款来源与现金变化"]')?.click()`);
      assert.equal(await click('确认单笔现金入账'), true);
      await waitFor(`document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText.includes('已追加 10 USD')`);
      const receiptText = await page.evaluate(`document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText ?? ''`);
      assert.match(receiptText, /原文行 8 已追加 10 USD/);
      assert.equal(await click('读取原文行入账回执'), true);
      await waitFor(`document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText.includes('原文行 8 已追加 10 USD')`);
      await waitFor(`document.querySelector('.ledger-shell')?.innerText.includes('现金事实余额 · USD') && document.querySelector('.ledger-shell')?.innerText.includes('1010')`);
      await waitFor(`!!document.querySelector('select[aria-label="报表现金来源行"] option[value="11"]')`);
      assert.equal(await choose('select[aria-label="报表现金来源行"]', '11'), true);
      await waitFor(`document.querySelector('select[aria-label="活动报表现金对账账户"]')?.value === ${JSON.stringify(accountId)}`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="活动报表现金只读比较"]')?.innerText ?? ''`), /已由成交或现金确认归属本地账户/);
      assert.equal(await choose('select[aria-label="活动报表现金对账账户"]', accountId), true);
      assert.equal(await fill('input[aria-label="活动报表现金当地截止时点"]', '2026-09-02T18:00:00'), true);
      assert.equal(await fill('input[aria-label="活动报表现金 UTC 偏移"]', '0'), true);
      assert.equal(await fill('input[aria-label="活动报表现金核对依据"]', 'Synthetic statement U_SYN closing cash at 18:00 UTC'), true);
      await page.evaluate(`document.querySelector('[aria-label="活动报表现金只读比较"] input[type="checkbox"]')?.click()`);
      assert.equal(await click('只读比较原币现金'), true);
      await waitFor(`document.querySelector('[aria-label="活动报表现金只读比较"]')?.innerText.includes('所选条件下数值一致')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="活动报表现金只读比较"]')?.innerText ?? ''`), /本地 1010 \/ 来源 1010 USD/);
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitFor(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText.includes('现金（按交收时点推算） 1010')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText ?? ''`), /Synthetic source account · USD[\s\S]*现金（按交收时点推算） 1010/);
      const closeActivityApp = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`], {windowsHide:true, encoding:'utf8', timeout:15000});
      assert.equal(closeActivityApp.status, 0, closeActivityApp.error?.message ?? closeActivityApp.stderr);
      await Promise.race([new Promise(resolve => child.once('exit', resolve)), new Promise((_, reject) => setTimeout(() => reject(new Error('native activity window did not close')), 20000))]);
      page.close(); page = undefined;
      const reopenPort = await freeLocalPort();
      child = spawn(exe, [], {cwd:dirname(exe), stdio:'ignore', env:{...process.env, APPDATA:join(root,'Roaming'), LOCALAPPDATA:join(root,'Local'), NANFENG_FOUNDATION_PROBE_ROOT:root, WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page = await connectPage((await waitForPage(reopenPort, child)).webSocketDebuggerUrl);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
    await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
      assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
      assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
      await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace')`);
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitFor(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText.includes('现金（按交收时点推算） 1010')`);
      await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
      await waitFor(`!!document.querySelector('select[aria-label="已保存来源"] option:not([value=""])')`);
      const archivedId = await page.evaluate(`[...document.querySelectorAll('select[aria-label="已保存来源"] option')].find(x => x.textContent.includes('synthetic-activity.csv'))?.value ?? ''`);
      assert.match(archivedId, /^[0-9a-f]{32}$/);
      assert.equal(await choose('select[aria-label="已保存来源"]', archivedId), true);
      await waitFor(`!!document.querySelector('select[aria-label="存取款来源行"] option[value="8"]')`);
      assert.equal(await choose('select[aria-label="存取款来源行"]', '8'), true);
      await waitFor(`document.querySelector('select[aria-label="存取款本地账户"]')?.value === ${JSON.stringify(accountId)}`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText ?? ''`), /已由同源成交或现金确认归属本地账户 Synthetic source account/);
      assert.equal(await click('读取原文行入账回执'), true);
      await waitFor(`document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText.includes('原文行 8 已追加 10 USD')`);
      assert.equal(await fill('input[aria-label="活动现金冲销理由"]', 'Synthetic correction of wrong source mapping'), true);
      assert.equal(await click('预览导入现金冲销'), true);
      await waitFor(`document.querySelector('[aria-label="活动现金冲销预览"]')?.innerText.includes('冲销后的现金 1000 USD')`);
      await page.evaluate(`document.querySelector('input[aria-label="确认活动现金冲销"]')?.click()`);
      assert.equal(await click('确认冲销导入现金'), true);
      await waitFor(`document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText.includes('已冲销，原记录保留')`);
      const correctionText = await page.evaluate(`document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText ?? ''`);
      const correctionId = correctionText.match(/冲销事件 ([0-9a-f]{32})/)?.[1];
      assert.match(correctionId ?? '', /^[0-9a-f]{32}$/);
      assert.match(correctionText, /理由 Synthetic correction of wrong source mapping/);
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitFor(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText.includes('现金（按交收时点推算） 1000')`);
      await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
      await waitFor(`!!document.querySelector('select[aria-label="已保存来源"] option:not([value=""])')`);
      assert.equal(await choose('select[aria-label="已保存来源"]', archivedId), true);
      await waitFor(`!!document.querySelector('select[aria-label="报表现金来源行"] option[value="11"]')`);
      assert.equal(await choose('select[aria-label="报表现金来源行"]', '11'), true);
      assert.equal(await choose('select[aria-label="活动报表现金对账账户"]', accountId), true);
      assert.equal(await fill('input[aria-label="活动报表现金当地截止时点"]', '2026-09-02T18:00:00'), true);
      assert.equal(await fill('input[aria-label="活动报表现金 UTC 偏移"]', '0'), true);
      assert.equal(await fill('input[aria-label="活动报表现金核对依据"]', 'Synthetic statement recheck after source-owned reversal'), true);
      await page.evaluate(`document.querySelector('[aria-label="活动报表现金只读比较"] input[type="checkbox"]')?.click()`);
      assert.equal(await click('只读比较原币现金'), true);
      await waitFor(`document.querySelector('[aria-label="活动报表现金只读比较"]')?.innerText.includes('所选条件下存在数值差异')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="活动报表现金只读比较"]')?.innerText ?? ''`), /本地 1000 \/ 来源 1010 USD/);
      const closeCorrectedApp = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`], {windowsHide:true, encoding:'utf8', timeout:15000});
      assert.equal(closeCorrectedApp.status, 0, closeCorrectedApp.error?.message ?? closeCorrectedApp.stderr);
      await Promise.race([new Promise(resolve => child.once('exit', resolve)), new Promise((_, reject) => setTimeout(() => reject(new Error('native corrected window did not close')), 20000))]);
      page.close(); page = undefined;
      const correctedReopenPort = await freeLocalPort();
      child = spawn(exe, [], {cwd:dirname(exe), stdio:'ignore', env:{...process.env, APPDATA:join(root,'Roaming'), LOCALAPPDATA:join(root,'Local'), NANFENG_FOUNDATION_PROBE_ROOT:root, WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${correctedReopenPort}`}});
      page = await connectPage((await waitForPage(correctedReopenPort, child)).webSocketDebuggerUrl);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
    await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
      assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
      assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
      await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace')`);
      await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
      await waitFor(`!!document.querySelector('select[aria-label="已保存来源"] option:not([value=""])')`);
      assert.equal(await choose('select[aria-label="已保存来源"]', archivedId), true);
      await waitFor(`!!document.querySelector('select[aria-label="存取款来源行"] option[value="8"]')`);
      assert.equal(await choose('select[aria-label="存取款来源行"]', '8'), true);
      assert.equal(await click('读取原文行入账回执'), true);
      await waitFor(`document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText.includes('冲销事件 ${correctionId}')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="活动报表存取款确认"]')?.innerText ?? ''`), /理由 Synthetic correction of wrong source mapping/);
      assert.equal(await choose('select[aria-label="报表成交日期格式"]', '%Y%m%d;%H%M%S'), true);
      assert.equal(await fill('input[type="number"][min="-840"][max="840"]', '0'), true);
      assert.equal(await choose('select[aria-label="Flex 佣金符号"]', 'negative'), true);
      assert.equal(await fill('input[type="time"][step="1"]', '12:00:00'), true);
      const flexCsv = 'Description,TradeID,ClientAccountID,CurrencyPrimary,AssetClass,Symbol,ListingExchange,Buy/Sell,Quantity,Price,Commission,CommissionCurrency,Tax,Date/Time,SettleDate,LevelofDetail\nSynthetic,T-FLEX-CROSS,U_SYN,USD,STK,ABC,NASDAQ,BUY,1,10,-1,USD,0,20260901;120000,20260902,Executions\n';
      assert.equal(await page.evaluate(`(() => { const input = document.querySelector('input[aria-label="选择 CSV 文件"]'); if (!input || input.disabled) return false; const transfer = new DataTransfer(); transfer.items.add(new File([${JSON.stringify(flexCsv)}], 'synthetic-flex-cross.csv', {type:'text/csv'})); input.files = transfer.files; input.dispatchEvent(new Event('change', {bubbles:true})); return true; })()`), true);
      await waitFor(`document.querySelector('[aria-label="文件导入与对账"]')?.innerText.includes('synthetic-flex-cross.csv')`);
      await waitFor(`document.querySelector('select[aria-label="账户映射 ABC"]')?.value === ${JSON.stringify(accountId)}`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="文件导入与对账"]')?.innerText ?? ''`), /已确认的同源成交或现金归属：Synthetic source account/);
      return;
    }
    if (process.env.NANFENG_NATIVE_MARKET_TOOLS_PROBE === '1' || process.env.NANFENG_NATIVE_G19_MARKET_TOOL_RECEIPT_PROBE === '1') {
      await page.evaluate(`document.querySelector('button[aria-label="市场观察台"]')?.click()`);
      await waitFor(`!!document.querySelector('[aria-label="市场工具登记"] .market-tool-card button:not(:disabled)')`);
      await page.evaluate(`document.querySelector('[aria-label="市场工具登记"] .market-tool-card button')?.click()`);
      await waitFor(`!!document.querySelector('.market-tool-editor')`);
      assert.equal(await fill('.market-tool-editor input[maxlength="60"]', 'synthetic-v1'), true);
      assert.equal(await choose('.market-tool-editor select', 'user_reported_available'), true);
      assert.equal(await fill('.market-tool-editor input[maxlength="120"]', '组合'), true);
      await page.evaluate(`document.querySelector('.market-tool-editor')?.requestSubmit()`);
      if (process.env.NANFENG_NATIVE_G19_MARKET_TOOL_RECEIPT_PROBE === '1') {
        await waitFor(`document.querySelector('[aria-label="市场工具登记"]')?.innerText.includes('保存结果待核对')`);
        assert.equal(await page.evaluate(`document.querySelector('.market-tool-editor button[type="submit"]')?.disabled`), true,
          'a wrong receipt must lock blind resubmission');
        assert.doesNotMatch(await page.evaluate(`document.querySelector('[aria-label="市场工具登记"]')?.innerText ?? ''`), /工具说明已保存到当前身份/);
        await page.evaluate(`document.querySelector('.market-tool-feedback button')?.click()`);
      }
      await waitFor(`document.querySelector('[aria-label="市场工具登记"]')?.innerText.includes(${JSON.stringify(process.env.NANFENG_NATIVE_G19_MARKET_TOOL_RECEIPT_PROBE === '1' ? '已从当前身份资料库重新读取' : '工具说明已保存到当前身份')})`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="市场工具登记"] .market-tool-card')?.innerText ?? ''`), /synthetic-v1.*本人标记可打开/s);
      const closeMarketApp = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`], {windowsHide:true, encoding:'utf8', timeout:15000});
      assert.equal(closeMarketApp.status, 0, closeMarketApp.stderr);
      await Promise.race([new Promise(resolve => child.once('exit', resolve)), new Promise((_, reject) => setTimeout(() => reject(new Error('native market tool window did not close')), 7000))]);
      page.close(); page = undefined;
      const reopenPort = await freeLocalPort();
      child = spawn(exe, [], {cwd:dirname(exe), stdio:'ignore', env:{...process.env, APPDATA:join(root,'Roaming'), LOCALAPPDATA:join(root,'Local'), NANFENG_FOUNDATION_PROBE_ROOT:root, WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page = await connectPage((await waitForPage(reopenPort, child)).webSocketDebuggerUrl);
      await openSettingsAfterMount();
      assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
      assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
      await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="市场观察台"]')`);
      await page.evaluate(`document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="市场观察台"]')?.click()`);
      await waitFor(`document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="市场观察台"]')?.getAttribute('aria-current') === 'page'`);
      await waitFor(`document.querySelector('[aria-label="市场工具登记"] .market-tool-card')?.innerText.includes('synthetic-v1')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="市场工具登记"] .market-tool-card')?.innerText ?? ''`), /本人标记可打开.*组合/s);
      return;
    }
    assert.equal(await choose('select[aria-label="报表成交日期格式"]', 'rfc3339'), true);
    const saleCsv = 'Trades,Header,Reference,Symbol,Exchange,Currency,Side,Quantity,Price,Fee,Tax,TradeUTC,SettlementUTC,Description\n' + (tradeCostMode ? 'Trades,Data,T1,AAPL,XNAS,CNY,buy,2,100,2,3,2026-09-01T16:00:00Z,2026-09-02T20:00:00Z,synthetic fee tax\n' : 'Trades,Data,T1,AAPL,XNAS,USD,buy,2,100,1,0,2026-09-01T16:00:00Z,2026-09-02T20:00:00Z,synthetic\n') + (sellMode ? 'Trades,Data,T2,AAPL,XNAS,USD,sell,1,100,0,0,2026-09-02T16:00:00Z,2026-09-03T20:00:00Z,synthetic sale\n' : '') + 'CashReport,Header,Currency,AsOfUTC,ClosingCash\nCashReport,Data,' + (tradeCostMode ? 'CNY' : 'USD') + ',2026-09-04T00:00:00Z,' + (tradeCostMode ? '795' : sellMode ? '899' : '799') + '\n';
    const csv = historicalSellMode ? saleCsv.replaceAll('2026-09-','2026-08-') : saleCsv;
    assert.equal(await page.evaluate(`(() => { const input = document.querySelector('input[aria-label="选择 CSV 文件"]'); if (!input || input.disabled) return false; const transfer = new DataTransfer(); transfer.items.add(new File([${JSON.stringify(csv)}], 'synthetic-source.csv', {type:'text/csv'})); input.files = transfer.files; input.dispatchEvent(new Event('change', {bubbles:true})); return true; })()`), true);
    await waitFor(`document.querySelector('[aria-label="文件导入与对账"]')?.innerText.includes('synthetic-source.csv')`);
    assert.equal(await click('建立该证券映射'), true);
    await waitFor(`!!document.querySelector('[aria-label="文件导入与对账"] fieldset')`);
    assert.equal(await fill('input[aria-label="市场代码 MIC"]', 'XNAS'), true);
    assert.equal(await choose('select[aria-label="资产类型"]', 'stock'), true);
    assert.equal(await choose('select[aria-label="交易时区"]', 'America/New_York'), true);
    assert.equal(await fill('[aria-label="文件导入与对账"] fieldset input[type=datetime-local]', '2026-01-01T00:00'), true);
    await waitFor(`!![...document.querySelectorAll('[aria-label="文件导入与对账"] button')].find(x => x.textContent.includes('确认建立证券映射') && !x.disabled)`);
    assert.equal(await click('确认建立证券映射'), true);
    await waitFor(`!!document.querySelector('select[aria-label="证券映射 AAPL"] option:not([value=""])')`);
    const account = await page.evaluate(`document.querySelector('select[aria-label="账户映射 AAPL"] option:not([value=""])')?.value`);
    const listing = await page.evaluate(`document.querySelector('select[aria-label="证券映射 AAPL"] option:not([value=""])')?.value`);
    assert.ok(account && listing);
    assert.equal(await choose('select[aria-label="账户映射 AAPL"]', account), true);
    assert.equal(await choose('select[aria-label="证券映射 AAPL"]', listing), true);
    await waitFor(`!![...document.querySelectorAll('[aria-label="文件导入与对账"] button')].find(x => x.textContent.includes('生成整文件预览') && !x.disabled)`);
    assert.equal(await click('生成整文件预览'), true);
    await waitFor(`!!document.querySelector('[aria-label="文件确认预览"]')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="文件确认预览"]')?.innerText ?? ''`), /AAPL.*新记录.*buy 2/s);
    assert.equal(await fill('input[aria-label="文件审阅理由"]', 'Synthetic source reviewed'), true);
    await page.evaluate(`document.querySelector('[aria-label="文件确认预览"] input[type=checkbox]')?.click()`);
    await waitFor(`!![...document.querySelectorAll('[aria-label="文件确认预览"] button')].find(x => x.textContent.includes('确认整文件写入') && !x.disabled)`);
    assert.equal(await click('确认整文件写入'), true);
    await waitFor(`document.querySelector('[aria-label="文件导入与对账"]')?.innerText.includes(${sellMode ? "'文件已确认：导入 2 条'" : "'文件已确认：导入 1 条'"})`);
    await waitFor(`document.querySelector('[aria-label="当前账本"]')?.innerText.includes('AAPL')`);
    const before = await page.evaluate(`document.querySelector('[aria-label="当前账本"]')?.innerText ?? ''`);
    assert.match(before, sellMode ? /AAPL\s+1\s+0/ : /AAPL\s+2\s+0/);
    if (process.env.NANFENG_NATIVE_RECEIPT_SCOPE_PROBE === '1' || tradeCostMode) {
      assert.equal(await page.evaluate(`(() => { const button = document.querySelector('button[aria-label="读取组合估算"]'); if (!button || button.disabled) return false; button.click(); return true; })()`), true);
      await waitFor(`document.querySelector('[aria-label="组合范围映射"]')?.open && !!document.querySelector('[aria-label="范围现金 ${account}"]')`);
      assert.equal(await page.evaluate(`document.querySelector('[aria-label="范围现金 ${account}"]')?.checked`), true);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="组合范围映射"]')?.innerText ?? ''`), /仅预选账户草稿/);
      assert.equal(await page.evaluate(`document.querySelector('select[aria-label="已确认组合范围"]')?.value`), '');
      assert.equal(await fill('input[aria-label="组合范围名称"]', 'Imported trade account scope'), true);
      assert.equal(await fill('input[aria-label="组合范围核对理由"]', 'Reviewed exact imported trade account'), true);
      assert.equal(await click('预览所选组合范围'), true);
      await waitFor(`!!document.querySelector('[aria-label="组合范围确认预览"]')`);
      await page.evaluate(`document.querySelector('[aria-label="组合范围确认预览"] input[type=checkbox]')?.click()`);
      assert.equal(await click('确认保存组合范围'), true);
      await waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"]')?.value`);
      assert.equal(await fill('input[aria-label="收益期初 UTC 日期时间"]', '2026-09-01T00:00'), true);
      assert.equal(await click('读取范围收益来源'), true);
      await waitFor(`!!document.querySelector('input[aria-label="收益审阅说明"]')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="范围收益分析"]')?.innerText ?? ''`), /期初.*期末/);
      assert.equal(await fill('input[aria-label="收益审阅说明"]', 'Reviewed imported account and incomplete quote evidence'), true);
      await page.evaluate(`document.querySelector('input[aria-label="确认收益口径"]')?.click()`);
      assert.equal(await click('预览范围收益'), true);
      await waitFor(`!!document.querySelector('[aria-label="预览范围收益"]')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="预览范围收益"]')?.innerText ?? ''`), /未知|Unknown|未完整/);
      await page.evaluate(`document.querySelector('input[aria-label="确认冻结收益"]')?.click()`);
      assert.equal(await click('冻结范围收益'), true);
      await waitFor(`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].some(x => x.textContent.startsWith('收益冻结 '))`);
      if (tradeCostMode) {
        const frozenId = await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].find(x => x.textContent.startsWith('收益冻结 '))?.textContent.trim().replace('收益冻结 ','')`);
        assert.match(frozenId,/^[0-9a-f]{32}$/);
        await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] details')].find(x=>x.querySelector('summary')?.textContent.trim()==='收益冻结 ${frozenId}')?.setAttribute('open','')`);
        assert.equal(await click('读取已确认成交费税成本'),true);
        await waitFor(`document.querySelector('[aria-label="冻结的已确认成交费税成本"]')?.textContent.includes('已证明成交费税小计：-5 CNY')`);
        const closeApp = spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});
        assert.equal(closeApp.status,0,closeApp.stderr);
        await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(new Error('trade cost window did not close')),7000))]);
        page.close();page=undefined;
        const reopenPort=await freeLocalPort();
        child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
        page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
        await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
    await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
        assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
        assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
        await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
        await waitFor(`!!document.querySelector('.investment-workspace')`);
        await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
        await waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"] option:not([value=""])')`);
        const exactHistory = `[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].some(x=>x.textContent.trim()==='收益冻结 ${frozenId}')`;
        // Login restores the scope and summary asynchronously. A history read issued while
        // that query changes is intentionally discarded, so retry only after it settles.
        for (let attempt = 0; attempt < 3 && !await page.evaluate(exactHistory); attempt++) {
          await waitFor(`!![...document.querySelectorAll('[aria-label="范围收益分析"] button')].find(x=>x.textContent.trim()==='读取收益冻结历史'&&!x.disabled)`);
          assert.equal(await click('读取收益冻结历史'),true);
          await new Promise(resolve=>setTimeout(resolve,1000));
        }
        await waitFor(exactHistory);
        await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] details')].find(x=>x.querySelector('summary')?.textContent.trim()==='收益冻结 ${frozenId}')?.setAttribute('open','')`);
        assert.equal(await click('读取已确认成交费税成本'),true);
        await waitFor(`document.querySelector('[aria-label="冻结的已确认成交费税成本"]')?.textContent.includes('已证明成交费税小计：-5 CNY')`);
      }
      return;
    }
    assert.equal(await page.evaluate(`(() => { const button = document.querySelector('button[aria-label="研究 AAPL"]'); button?.click(); return !!button; })()`), true);
    await waitFor(`!!document.querySelector('[aria-label="持仓研究交接"]')`);
    assert.equal(await click('读取此证券研究'), true);
    await waitFor(`document.querySelector('select[aria-label="研究证券"]')?.value && document.querySelector('select[aria-label="研究证券"]')?.selectedOptions[0]?.textContent.includes('AAPL')`);
    if(process.env.NANFENG_NATIVE_G11_DOCX_PROBE==='1'||process.env.NANFENG_NATIVE_G11_PDF_PROBE==='1'){
      const pdf=process.env.NANFENG_NATIVE_G11_PDF_PROBE==='1';
      let saved=await (pdf?runResearchPdfProbe:runResearchDocxProbe)({page,waitFor,click,fill,choose});
      if(!pdf&&process.env.NANFENG_NATIVE_G11_PUBLICATION_PROBE==='1')saved=await prepareDocxPublicationEvidence({page,waitFor,click,fill,choose},saved);
      const journey=process.env.NANFENG_NATIVE_G11_PUBLICATION_PROBE==='1'?await runResearchPublicationProbe({page,waitFor,click,fill,choose},saved):null;
      const recovery=process.env.NANFENG_NATIVE_G14_RESEARCH_BACKUP_PROBE==='1'?await runResearchBackupProbe({page,waitFor,click,fill,choose},saved,journey,root):null;
      const closeApp=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});
      assert.equal(closeApp.status,0,closeApp.stderr);
      await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(new Error('Saved archive window did not close normally')),7000))]);
      page.close();page=undefined;
      const reopenPort=await freeLocalPort();
      child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
      await openSettingsAfterMount();
      assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
      assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
      await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="公司研究"]')`);
      if(recovery){await verifyResearchBackupReopened({page,waitFor,click,fill,choose},saved,journey,recovery);return;}
      await page.evaluate(`document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="公司研究"]')?.click()`);
      await waitFor(`!!document.querySelector('[aria-label="研究证券"] option[value="${saved.instrument}"]')`);
      assert.equal(await choose('[aria-label="研究证券"]',saved.instrument),true);
      await waitFor(`document.querySelector('[aria-label="研究证券"]')?.value===${JSON.stringify(saved.instrument)}&&!document.querySelector('[aria-label="研究证券"]')?.disabled`);
      if(journey){
        await verifyResearchPublicationReopened({page,waitFor,click,fill,choose},saved,journey);
        return;
      }else if(process.env.NANFENG_NATIVE_G11_PDF_DIRECT_ARCHIVE==='1'){
        await waitFor(`!!document.querySelector('[aria-label="当前证券研究档案"]')`);
        assert.equal(await page.evaluate(`!!document.querySelector('[aria-label="本人原报告录入"]')`),false,'direct archive read must not create a new study form');
        assert.equal(await page.evaluate(`document.querySelector('[aria-label="已有研究"]')?.value??''`),'','no saved study selected');
      }else{
        assert.equal(await click('新建研究'),true);
        await waitFor(`!!document.querySelector('[aria-label="本人原报告录入"]')&&!document.querySelector('[aria-label="本人原报告录入"] fieldset')?.disabled`);
      }
      const reopened=await (pdf?readPdfFact:readDocxFact)({page,waitFor,id:saved.id});
      assert.deepEqual(reopened.fact,saved.fact);assert.equal(reopened.visible,saved.visible);
      if(saved.evidence){const again=await readPdfEvidenceFact({page,waitFor,id:saved.evidence.id});assert.deepEqual(again.fact,saved.evidence.fact);assert.equal(again.visible,saved.evidence.visible);console.log('G11 PDF derived evidence normal save/reopen:',JSON.stringify({id:again.id,original_id:again.fact.original_report_id,reference:again.fact.archive_text_reference,locator:again.fact.locator,text_sha256:again.fact.document_sha256,exact_reopened:true}));}
      console.log(`G11 ${pdf?'PDF':'DOCX'} normal save/reopen:`,JSON.stringify({id:saved.id,owner:saved.fact.scope.owner,instrument:saved.instrument,original_sha256:saved.original_sha256,text_sha256:saved.fact.archive_extraction.text_sha256,bytes:saved.fact.document.length,text:saved.fact.archive_extraction.text,paragraphs:saved.fact.archive_extraction.paragraphs,pages:saved.fact.archive_extraction.pages,exact_reopened:true}));
      return;
    }
    if(process.env.NANFENG_NATIVE_G10_MIXED_PROBE==='1'){
      const mixed=await runMixedPortfolio({page,waitFor,click,fill,choose,fillLedger},listing);
      if(process.env.NANFENG_NATIVE_G10_MIXED_INCOME_PROBE==='1'){
        console.log('G10 mixed income phase boundary: 45000ms idle before normal close/reopen; production rate limit unchanged');
        await new Promise(resolve=>setTimeout(resolve,45000));
      }
      const close=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop;if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});assert.equal(close.status,0,close.stderr);
      await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(Error('mixed portfolio did not close normally')),15000))]);page.close();page=undefined;
      const reopenPort=await freeLocalPort();child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);await openSettingsAfterMount();assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);await page.evaluate(`document.querySelector('.identity-auth-main form').requestSubmit()`);await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest)')`);await verifyMixedPortfolio({page,waitFor,click,fill,choose},mixed);return;
    }
    if (process.env.NANFENG_NATIVE_G14_MIXED_PROBE === '1' || process.env.NANFENG_NATIVE_G13_DCF_PROBE === '1' || journalMeetingDraftMode || sellMode || planDueMode || process.env.NANFENG_NATIVE_VALUATION_HANDOFF_PROBE === '1' || process.env.NANFENG_NATIVE_G17_MEETING_ALERT_PROBE === '1' || opportunityFormMode || process.env.NANFENG_NATIVE_RESEARCH_FILE_PROBE === '1' || process.env.NANFENG_NATIVE_RESEARCH_QUESTION_PROBE === '1') {
    const instrument = await page.evaluate(`document.querySelector('select[aria-label="研究证券"]')?.value`);
    let syntheticOpinionId = '';
    // Use the app's explicit synthetic-source workflow; no production identity or market fact is touched.
    await waitFor(`!![...document.querySelectorAll('[aria-label="本地研究证据链"] button')].find(x => x.textContent.trim() === '新建研究' && !x.disabled)`);
    assert.equal(await click('新建研究'), true);
    await waitFor(`!!document.querySelector('[aria-label="本地研究证据链"] textarea[aria-label="研究事实 JSON"]')`);
    const localReportText = '\uFEFFSynthetic local filing\r\nRevenue grew 10%; costs grew 15%.\n';
    const localReportHash = createHash('sha256').update(localReportText).digest('hex');
    for (const [template, kind] of [['填写合成原报告', 'original'], ['填写人工证据', 'evidence'], ['填写人工候选', 'candidate']]) {
      if (kind === 'original' && process.env.NANFENG_NATIVE_RESEARCH_FILE_PROBE === '1') {
        await page.evaluate(`(() => { const details=document.querySelector('details[aria-label="本人原报告录入"]'); if(details)details.open=true; const input=document.querySelector('input[aria-label="选择本地原报告文件"]'); const transfer=new DataTransfer(); transfer.items.add(new File([${JSON.stringify(localReportText)}],'synthetic-filing.md',{type:'text/markdown'})); input.files=transfer.files; input.dispatchEvent(new Event('change',{bubbles:true})); return true; })()`);
        await waitFor(`document.querySelector('textarea[aria-label="原报告正文"]')?.value.includes('Revenue grew 10%')`);
        assert.match(await page.evaluate(`document.querySelector('input[aria-label="原报告来源"]')?.value ?? ''`),new RegExp(localReportHash));
        assert.equal(await fill('input[aria-label="原报告UTC发布时间"]','2026-09-01T00:00'),true);
        assert.equal(await click('生成原报告待核对内容'),true);
      } else {
        await waitFor(`!![...document.querySelectorAll('[aria-label="本地研究证据链"] button')].find(x=>x.textContent.trim()===${JSON.stringify(template)}&&!x.disabled)`);
        assert.equal(await click(template), true);
      }
      await waitFor(`document.querySelector('textarea[aria-label="研究事实 JSON"]')?.value.includes('"kind": "${kind}"')`);
      if(kind==='original' && process.env.NANFENG_NATIVE_RESEARCH_FILE_PROBE === '1')assert.match(await page.evaluate(`document.querySelector('textarea[aria-label="研究事实 JSON"]')?.value ?? ''`),new RegExp(localReportHash));
      await page.evaluate(`[...document.querySelectorAll('[aria-label="本地研究证据链"] label')].find(x => x.textContent.includes('确认有本地存储展示权限'))?.querySelector('input[type=checkbox]')?.click()`);
      assert.equal(await click('保存研究事实'), true);
      await waitFor(`!!document.querySelector('[aria-label="本地研究证据链"] [role="status"]')`);
      assert.doesNotMatch(await page.evaluate(`document.querySelector('[aria-label="本地研究证据链"] [role="status"]')?.textContent ?? ''`), /Error|失败|错误/, `save synthetic ${kind}`);
      if (kind === 'evidence' && process.env.NANFENG_NATIVE_OPPORTUNITY_FORM_PROBE === '1') {
        assert.equal(await click('填写人工证据'), true);
        await waitFor(`document.querySelector('textarea[aria-label="研究事实 JSON"]')?.value.includes('"kind": "evidence"')`);
        syntheticOpinionId = await page.evaluate(`(() => { const input=document.querySelector('textarea[aria-label="研究事实 JSON"]'); const value=JSON.parse(input.value); value.fact.kind='author_opinion'; value.fact.title='合成作者观点，不作财务事实'; Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value').set.call(input,JSON.stringify(value,null,2)); input.dispatchEvent(new Event('input',{bubbles:true})); return value.fact.id; })()`);
        assert.match(syntheticOpinionId, /^[0-9a-f]{32}$/);
        await page.evaluate(`[...document.querySelectorAll('[aria-label="本地研究证据链"] label')].find(x => x.textContent.includes('确认有本地存储展示权限'))?.querySelector('input[type=checkbox]')?.click()`);
        assert.equal(await click('保存研究事实'), true);
        await waitFor(`!!document.querySelector('[aria-label="本地研究证据链"] [role="status"]')`);
        assert.doesNotMatch(await page.evaluate(`document.querySelector('[aria-label="本地研究证据链"] [role="status"]')?.textContent ?? ''`), /Error|失败|错误/);
      }
    }
    await waitFor(`!![...document.querySelectorAll('[aria-label="本地研究证据链"] button')].find(x => x.textContent.trim() === '预览人工发布')`);
    assert.equal(await fill('input[aria-label="研究理由"]', 'Isolated synthetic thesis review'), true);
    assert.equal(await click('预览人工发布'), true);
    await waitFor(`!!document.querySelector('[aria-label="研究发布预览"]')`);
    await page.evaluate(`document.querySelector('input[aria-label="确认人工研究发布"]')?.click()`);
    assert.equal(await click('确认发布研究版本'), true);
    await waitFor(`!![...document.querySelectorAll('[aria-label="本地研究证据链"] summary')].find(x => x.textContent.includes('正式版本 1'))`);
    if (process.env.NANFENG_NATIVE_RESEARCH_QUESTION_PROBE === '1') {
      await waitFor(`!!document.querySelector('[aria-label="本人研究问题"] select[aria-label="研究问题来源"] option:not([value=""])')`);
      const sourceId=await page.evaluate(`document.querySelector('[aria-label="本人研究问题"] select[aria-label="研究问题来源"] option:not([value=""])')?.value`);
      assert.match(sourceId,/^[0-9a-f]{32}$/);
      assert.equal(await fill('textarea[aria-label="研究问题正文"]','成本上升是否侵蚀收入增长？'),true);
      assert.equal(await choose('select[aria-label="研究问题来源"]',sourceId),true);
      await page.evaluate(`document.querySelector('input[aria-label="确认保存研究问题"]')?.click()`);
      assert.equal(await click('保存研究问题'),true);
      await waitFor(`document.querySelector('[aria-label="本人研究问题"]')?.textContent.includes('研究问题已保存到当前身份并重新读取')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="本人研究问题"]')?.textContent ?? ''`),/成本上升是否侵蚀收入增长|查看问题关联的原文或证据/);
    }
    if (process.env.NANFENG_NATIVE_RESEARCH_FILE_PROBE === '1' || process.env.NANFENG_NATIVE_RESEARCH_QUESTION_PROBE === '1') {
      const closeResearchApp=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});
      assert.equal(closeResearchApp.status,0,closeResearchApp.error?.message ?? closeResearchApp.stderr);
      await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(new Error('native research window did not close')),7000))]);
      page.close();page=undefined;
      const reopenPort=await freeLocalPort();
      child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
      await openSettingsAfterMount();
      assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
      assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
      await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="公司研究"]')`);
      await page.evaluate(`document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="公司研究"]')?.click()`);
      await waitFor(`document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="公司研究"]')?.getAttribute('aria-current')==='page'`);
      await waitFor(`!!document.querySelector('select[aria-label="研究证券"] option[value="${instrument}"]')`);
      assert.equal(await choose('select[aria-label="研究证券"]',instrument),true);
      await waitFor(`!!document.querySelector('select[aria-label="已有研究"] option:not([value=""])')`);
      if(process.env.NANFENG_NATIVE_RESEARCH_FILE_PROBE === '1'){
        await waitFor(`!![...document.querySelectorAll('select[aria-label="按证据来源筛选研究"] option')].find(x=>x.textContent.includes(${JSON.stringify(localReportHash)}))`);
        const sourceKey=await page.evaluate(`[...document.querySelectorAll('select[aria-label="按证据来源筛选研究"] option')].find(x=>x.textContent.includes(${JSON.stringify(localReportHash)}))?.value`);
        assert.match(sourceKey,/^archive:本地文件 synthetic-filing\.md · SHA-256 /);
        assert.equal(await choose('select[aria-label="按证据来源筛选研究"]',sourceKey),true);
        await waitFor(`document.querySelectorAll('select[aria-label="已有研究"] option:not([value=""])').length===1`);
      }
      const study=await page.evaluate(`document.querySelector('select[aria-label="已有研究"] option:not([value=""])')?.value`);
      assert.equal(await choose('select[aria-label="已有研究"]',study),true);
      await waitFor(`!![...document.querySelectorAll('[aria-label="本地研究证据链"] summary')].find(x=>x.textContent.includes('正式版本 1'))`);
      if(process.env.NANFENG_NATIVE_RESEARCH_FILE_PROBE === '1'){
        const sources=await page.evaluate(`document.querySelector('[aria-label="已选研究引用来源"]')?.textContent ?? ''`);
        assert.match(sources,new RegExp(localReportHash));
        assert.match(sources,/证据 [0-9a-f]{32}/);
        assert.match(sources,/精确原报告 [0-9a-f]{32}/);
      }
      if(process.env.NANFENG_NATIVE_RESEARCH_QUESTION_PROBE === '1'){
        await waitFor(`document.querySelector('[aria-label="本人研究问题"]')?.textContent.includes('成本上升是否侵蚀收入增长？')`);
        assert.match(await page.evaluate(`document.querySelector('[aria-label="本人研究问题"]')?.textContent ?? ''`),/查看问题关联的原文或证据/);
      }
      return;
    }
    if(process.env.NANFENG_NATIVE_G13_DCF_PROBE==='1'||process.env.NANFENG_NATIVE_G14_MIXED_PROBE==='1'){
      const saved=await runDcfFormProbe({page,waitFor,click,fill,choose},instrument);
      const mixed=process.env.NANFENG_NATIVE_G14_MIXED_PROBE==='1'?await prepareMixedRecovery({page,waitFor,click,fill,choose,fillLedger},saved):null;
      const recovered=mixed?await runMixedRecovery({page,waitFor,click,fill,choose,fillLedger},mixed,root):null;
      const close=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});
      assert.equal(close.status,0,close.stderr);
      await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(Error('DCF saved window did not close normally')),15000))]);
      page.close();page=undefined;
      const reopenPort=await freeLocalPort();
      child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
      await openSettingsAfterMount();
      assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
      assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
      await page.evaluate(`document.querySelector('.identity-auth-main form').requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest)')`);
      if(mixed)await verifyMixedRecoveryReopened({page,waitFor,click,fill,choose},mixed,recovered);
      else await verifyDcfFormReopened({page,waitFor,click,fill,choose},saved);
      return;
    }
    await page.evaluate(`document.querySelector('button[aria-label="估值"]')?.click()`);
    await waitFor(`!!document.querySelector('select[aria-label="估值证券"] option:not([value=""])')`);
    assert.equal(await choose('select[aria-label="估值证券"]', instrument), true);
    await waitFor(`document.querySelector('select[aria-label="估值证券"]')?.value === ${JSON.stringify(instrument)} && !![...document.querySelectorAll('[aria-label="透明估值与机会审阅"] button')].find(x => x.textContent.trim() === '读取估值与机会' && !x.disabled)`);
    assert.equal(await click('读取估值与机会'), true);
    await waitFor(`!!document.querySelector('select[aria-label="P/E 正式 Thesis"] option:not([value=""])')`);
    const thesisPublication = await page.evaluate(`document.querySelector('select[aria-label="P/E 正式 Thesis"] option:not([value=""])')?.value`);
    assert.equal(await choose('select[aria-label="P/E 正式 Thesis"]', thesisPublication), true);
    await new Promise(resolve => setTimeout(resolve, 2000));
    const localTime = ms => { const date = new Date(ms); return new Date(ms-date.getTimezoneOffset()*60000).toISOString().slice(0,19); };
    assert.equal(await fill('textarea[aria-label="P/E 适用性理由"]', '合成非金融企业的常态每股收益为正'), true);
    assert.equal(await fill('input[aria-label="P/E 估值时点"]', localTime(Date.now())), true);
    await waitFor(`!!document.querySelector('[aria-label="人工估值候选表单"] input[aria-label^="财务证据 "]')`);
    if (syntheticOpinionId) {
      assert.equal(await page.evaluate(`document.querySelectorAll('[aria-label="人工估值候选表单"] input[aria-label^="财务证据 "]').length`), 1);
      assert.equal(await page.evaluate(`document.querySelector('[aria-label="财务证据 ${syntheticOpinionId}"]')`), null);
    }
    const financialEvidenceId = await page.evaluate(`document.querySelector('[aria-label="人工估值候选表单"] input[aria-label^="财务证据 "]')?.getAttribute('aria-label')?.slice(5)`);
    assert.match(financialEvidenceId, /^[0-9a-f]{32}$/);
    await page.evaluate(`document.querySelector('[aria-label="人工估值候选表单"] input[aria-label^="财务证据 "]')?.click()`);
    assert.equal(await fill('input[aria-label="P/E 有效期"]', localTime(Date.now()+86400000)), true);
    for (const [name, value, multiple] of [['Bear','4','10'], ['Base','5','12'], ['Bull','6','14']]) {
      assert.equal(await fill(`input[aria-label="${name} 每股收益"]`, value), true);
      assert.equal(await fill(`input[aria-label="${name} P/E 倍数"]`, multiple), true);
    }
    assert.equal(await fill('input[aria-label="P/E 理想边际"]', '0.2'), true);
    assert.equal(await fill('input[aria-label="P/E 吸引力边际"]', '0.4'), true);
    assert.equal(await fill('textarea[aria-label="P/E 关键假设"]', '合成常态盈利假设'), true);
    assert.equal(await fill('textarea[aria-label="P/E 主要风险"]', '盈利下降'), true);
    assert.equal(await fill('textarea[aria-label="P/E 保存理由"]', '本人核对合成财务事实后保存'), true);
    await page.evaluate(`document.querySelector('input[aria-label="确认保存估值候选"]')?.click()`);
    assert.equal(await click('保存估值候选'), true);
    await waitFor(`!![...document.querySelectorAll('[aria-label="透明估值与机会审阅"] summary')].find(x => x.textContent.includes('计算候选') && x.textContent.includes('computed'))`);
    assert.equal(await fill('input[aria-label="估值发布理由"]', 'Isolated synthetic valuation review'), true);
    assert.equal(await click('预览人工估值发布'), true);
    await waitFor(`!!document.querySelector('[aria-label="估值发布预览"]')`);
    assert.equal(await page.evaluate(`document.querySelector('[aria-label="估值发布预览"]')?.textContent.includes(${JSON.stringify(financialEvidenceId)})`), true);
    await page.evaluate(`document.querySelector('input[aria-label="确认人工估值发布"]')?.click()`);
    assert.equal(await click('确认发布估值版本'), true);
    await waitFor(`!![...document.querySelectorAll('[aria-label="透明估值与机会审阅"] button')].find(x => x.textContent.trim() === '引用此正式估值写入投资日志')`);
    const formalValuationId = await page.evaluate(`(() => { const button = [...document.querySelectorAll('[aria-label="透明估值与机会审阅"] button')].find(x => x.textContent.trim() === '引用此正式估值写入投资日志'); return button?.closest('details')?.querySelector('summary')?.textContent?.split('·').at(-1)?.trim() ?? ''; })()`);
    assert.match(formalValuationId, /^[0-9a-f]{32}$/);
    if (process.env.NANFENG_NATIVE_G17_REVIEW_NOTIFICATION_PROBE === '1') {
      await runReviewNotificationProbe({page,waitFor,fill,choose,click,account,formalValuationId,restart:async()=>{
        const close=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});
        assert.equal(close.status,0,close.stderr);
        await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(Error('review notification window did not close')),7000))]);
        page.close();page=null;child=null;
        const reopenPort=await freeLocalPort();
        child=spawn(exe,[],{cwd:dirname(exe),env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`},stdio:'ignore'});
        page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
        await openSettingsAfterMount();
        assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
        assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
        await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
        await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="提醒中心"]')`);
        return page;
      }});
      return;
    }
    if (process.env.NANFENG_NATIVE_G17_DECISION_NOTIFICATION_PROBE === '1') {
      const planDueMode=true,opportunityDecisionMode=false,sellMode=false;
    if (!opportunityDecisionMode) {
      assert.equal(await click('引用此正式估值写入投资日志'), true);
      await waitFor(`!!document.querySelector('[aria-label="正式估值进入投资日志"]')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="正式估值进入投资日志"]')?.textContent ?? ''`), new RegExp(formalValuationId));
    }
    assert.equal(await click(opportunityDecisionMode ? '引用此机会建立决定草稿' : '引用此正式估值建立决定草稿'), true);
    await waitFor(`document.querySelector('select[aria-label="决定证券"]')?.value === ${JSON.stringify(instrument)} && !!document.querySelector('input[aria-label="决定引用估值 ${formalValuationId}"]')?.checked`);
    assert.equal(await choose('select[aria-label="决定账户"]', account), true);
    await waitFor(`document.querySelector('select[aria-label="决定账户"]')?.value === ${JSON.stringify(account)} && !!document.querySelector('select[aria-label="决定上市线"] option:not([value=""])')`);
    const decisionListing = await page.evaluate(`document.querySelector('select[aria-label="决定上市线"] option:not([value=""])')?.value`);
    assert.equal(await choose('select[aria-label="决定上市线"]', decisionListing), true);
    const fillDecisionText = async (label, value) => page.evaluate(`(() => {
      const input = document.querySelector(${JSON.stringify(`textarea[aria-label="${label}"]`)});
      if (!input) return false;
      Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set.call(input, ${JSON.stringify(value)});
      input.dispatchEvent(new Event('input', { bubbles: true })); return true;
    })()`);
    const decisionTitle = planDueMode ? 'Synthetic AAPL unexecuted plan' : 'Synthetic AAPL valuation-backed decision';
    for (const [label, value] of [
      ['决定标题', decisionTitle],
      ['决定理由', 'Human-reviewed synthetic valuation version and source evidence'],
      ['核心假设', 'Synthetic operating assumptions remain reviewable'],
      ['最大风险', 'The synthetic assumptions may not hold'],
      ['逻辑失效条件', 'Source evidence contradicts the thesis'],
      ['替代方案', 'Hold cash and reassess'],
      ['机会成本', 'Potential return from alternative assets'],
      ['未来验证指标', 'New original report and cash flow'],
      ['本版决定记录原因', 'Initial isolated decision record'],
    ]) assert.equal(await fillDecisionText(label, value), true, label);
    if (planDueMode) {
      assert.equal(await choose('select[aria-label="决定记录方式"]', 'retrospective'), true);
      assert.equal(await choose('select[aria-label="类型化日志阶段"]', 'plan'), true);
      assert.equal(await fill('input[aria-label="决定验证日期"]', new Date().toISOString().slice(0, 10)), true);
    }
    if(sellMode)assert.equal(await choose('select[aria-label="投资动作"]','sell'),true);
    assert.equal(await fill('input[aria-label="计划价格"]', '100'), true);
    assert.equal(await fill('input[aria-label="计划数量"]', '2'), true);
    assert.equal(await fill('input[aria-label="计划成交金额（不含费税）"]', '200'), true);
    assert.equal(await fill('input[aria-label="目标仓位比例（0至1）"]', '0.1'), true);
    assert.equal(await fill('input[aria-label="快照UTC时差小时"]', '0'), true);
    await waitFor(`!![...document.querySelectorAll('[aria-label="类型化投资决定"] button')].find(x => x.textContent.trim() === '预览类型化决定' && !x.disabled)`);
    assert.equal(await click('预览类型化决定'), true);
    await waitFor(`!!document.querySelector('[aria-label="类型化决定预览"]')`);
    const decisionPreview = await page.evaluate(`document.querySelector('[aria-label="类型化决定预览"]')?.textContent ?? ''`);
    assert.match(decisionPreview, new RegExp(decisionTitle));
    assert.match(decisionPreview, new RegExp(formalValuationId), 'the exact published valuation must be frozen in the decision preview');
    if (opportunityDecisionMode) assert.match(decisionPreview, new RegExp(opportunityObservationId), 'the exact opportunity report must be frozen in the decision preview');
    await page.evaluate(`document.querySelector('input[aria-label="确认类型化决定"]')?.click()`);
    assert.equal(await click('确认保存投资决定'), true);
    await waitFor(`document.querySelector('[aria-label="类型化决定历史"]')?.textContent.includes(${JSON.stringify(decisionTitle)}) && document.querySelector('[aria-label="类型化投资决定"] [role="status"]')?.textContent.includes('已保存人工决定并重读精确版本')`);
    const savedDecision = await page.evaluate(`(() => {
      const version = [...document.querySelectorAll('details[aria-label^="决定版本 "]')].find(x => x.textContent.includes(${JSON.stringify(decisionTitle)}));
      return {id:version?.getAttribute('aria-label')?.replace('决定版本 ', '') ?? '', frozen:version?.textContent ?? ''};
    })()`);
    assert.match(savedDecision.id, /^[0-9a-f]{32}$/);
    assert.match(savedDecision.frozen, new RegExp(formalValuationId));
    if (opportunityDecisionMode) assert.match(savedDecision.frozen, new RegExp(opportunityObservationId));
    assert.doesNotMatch(savedDecision.frozen, /历史成交关联/, 'saving a decision must not silently attach execution');
      const snapshot=async()=>{
        await page.evaluate(`(()=>{window.__g17Scheduler={status:'pending'};(async()=>{
          const invoke=window.__TAURI_INTERNALS__.invoke,session=await invoke('identity_action',{request:{action:'boot'}});
          if(!session.profile||!session.access_id||session.error)throw Error('identity unavailable');
          const result=await invoke('identity_action',{request:{action:'finance',key:session.profile.authority+'-'+session.profile.user_id,access_id:session.access_id,operation:{action:'watch_scheduler_state'}}});
          if(result.error||!result.finance?.watch_scheduler)throw Error(result.error||'scheduler missing');
          window.__g17Scheduler={status:'ready',receipt:result.finance.watch_scheduler};
        })().catch(e=>window.__g17Scheduler={status:'error',error:String(e)})})()`);
        await waitFor(`window.__g17Scheduler?.status!=='pending'`);
        const r=await page.evaluate(`window.__g17Scheduler`);assert.equal(r.status,'ready',r.error);return r.receipt;
      };
      const awaitReceipt=async(predicate,label,seconds=20)=>{
        for(let i=0;i<seconds;i++){const r=await snapshot();if(predicate(r))return r;await new Promise(resolve=>setTimeout(resolve,1000));}
        assert.fail(label);
      };
      const openNotificationSettings=async()=>{
        await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
        await waitFor(`!!document.querySelector('[aria-label="自动化与通知实际状态"]')`);
        await page.evaluate(`(()=>{const s=document.querySelector('[aria-label="自动化与通知实际状态"]');if(!s.open)s.querySelector('summary')?.click()})()`);
      };
      const clickNotification=label=>page.evaluate(`(()=>{const b=[...document.querySelectorAll('[aria-label="本次会话Windows通知"] button')].find(b=>b.textContent===${JSON.stringify(label)});if(!b||b.disabled)return false;b.click();return true})()`);

      const openDue=async()=>{
        await page.evaluate(`document.querySelector('button[aria-label="提醒中心"]')?.click()`);
        await waitFor(`document.querySelector('[aria-label="决定到期验证"]')?.textContent.includes(${JSON.stringify(decisionTitle)})`);
      };
      const decisionHandling=async()=>{
        await page.evaluate(`(()=>{window.__g17Handling={status:'pending'};(async()=>{
          const invoke=window.__TAURI_INTERNALS__.invoke,session=await invoke('identity_action',{request:{action:'boot'}});
          const result=await invoke('identity_action',{request:{action:'finance',key:session.profile.authority+'-'+session.profile.user_id,access_id:session.access_id,operation:{action:'decision_alert_view'}}});
          if(result.error||!Array.isArray(result.finance?.decision_alert_handling))throw Error(result.error||'handling missing');
          window.__g17Handling={status:'ready',history:result.finance.decision_alert_handling};
        })().catch(e=>window.__g17Handling={status:'error',error:String(e)})})()`);
        await waitFor(`window.__g17Handling?.status!=='pending'`);
        const result=await page.evaluate(`window.__g17Handling`);assert.equal(result.status,'ready',result.error);
        return result.history.filter(h=>h.decision_id===savedDecision.id);
      };
      const empty=await snapshot();assert.deepEqual(empty.jobs,{});assert.equal(empty.notifications.decision_due,false);
      await openNotificationSettings();assert.equal(await clickNotification('读取本机通知实际状态'),true);
      await waitFor(`document.querySelector('[aria-label="本次会话Windows通知"]')?.textContent.includes('本次通知尝试回执 0/32')`);
      assert.equal(await page.evaluate(`document.querySelector('input[aria-label="包含决定验证到期通知"]')?.checked`),false);
      await page.evaluate(`document.querySelector('input[aria-label="授权本次会话Windows通知"]')?.click();document.querySelector('input[aria-label="包含决定验证到期通知"]')?.click()`);
      assert.equal(await clickNotification('启用本次会话Windows通知'),true);
      await waitFor(`document.querySelector('[aria-label="本次会话Windows通知"]')?.textContent.includes('决定验证到期：已授权')`);
      const first=await awaitReceipt(r=>r.notifications.deliveries.length===1&&r.notifications.deliveries[0].history==='present','decision due without watch jobs');
      assert.deepEqual(first.jobs,{});assert.equal(first.notifications.meeting_due,false);
      assert.equal(first.notifications.deliveries[0].decision.decision_id,savedDecision.id);
      assert.equal(first.notifications.deliveries[0].decision.cycle_id,savedDecision.id);
      assert.equal(first.notifications.deliveries[0].job_id,'');
      await new Promise(resolve=>setTimeout(resolve,11000));assert.equal((await snapshot()).notifications.deliveries.length,1);
      await openDue();
      const until=Math.ceil((Date.now()+15000)/60000)*60000;
      const localUntil=new Date(until-new Date().getTimezoneOffset()*60000).toISOString().slice(0,16);
      assert.equal(await fill('input[aria-label="决定延后日期 '+savedDecision.id+'"]',localUntil),true);
      const action=async label=>page.evaluate(`(()=>{const b=document.querySelector(${JSON.stringify('button[aria-label="'+label+' '+savedDecision.id+'"]')});if(!b||b.disabled)return false;b.click();return true})()`);
      assert.equal(await action('延后决定提醒'),true);
      await waitFor(`document.querySelector('[aria-label="决定到期验证"]')?.textContent.includes('已延后至')`);
      const snoozeHistory=await decisionHandling();assert.equal(snoozeHistory.at(-1).choice,'snooze');
      await awaitReceipt(r=>r.notifications.deliveries[0].history==='absent','decision snooze withdrawn');
      const second=await awaitReceipt(r=>r.notifications.deliveries.length===2&&r.notifications.deliveries.some(d=>d.history==='present'),'decision snooze real-clock wake',90);
      const wake=second.notifications.deliveries.find(d=>d.history==='present');
      assert.equal(wake.decision.decision_id,savedDecision.id);
      assert.notEqual(wake.decision.cycle_id,savedDecision.id);
      assert.equal(wake.decision.cycle_id,snoozeHistory.at(-1).id);
      assert.equal(second.notifications.deliveries.find(d=>d.decision.cycle_id===savedDecision.id).history,'absent');
      await openDue();
      assert.equal(await fill('input[aria-label="决定关闭原因 '+savedDecision.id+'"]','Synthetic explicit close'),true);
      assert.equal(await action('关闭决定提醒'),true);
      await waitFor(`!!document.querySelector('button[aria-label="恢复决定提醒 ${savedDecision.id}"]')`);
      await awaitReceipt(r=>r.notifications.deliveries.every(d=>d.history==='absent'),'decision closed withdrawn');
      assert.equal(await action('恢复决定提醒'),true);
      await waitFor(`!!document.querySelector('button[aria-label="确认决定提醒 ${savedDecision.id}"]')`);
      const third=await awaitReceipt(r=>r.notifications.deliveries.length===3&&r.notifications.deliveries.some(d=>d.history==='present'),'decision explicit reopen wake');
      assert.equal(new Set(third.notifications.deliveries.map(d=>d.decision.cycle_id)).size,3);
      const reopenHistory=await decisionHandling();assert.equal(reopenHistory.at(-1).choice,'reopen');
      assert.equal(third.notifications.deliveries.find(d=>d.history==='present').decision.cycle_id,reopenHistory.at(-1).id);
      assert.equal(third.notifications.deliveries.filter(d=>d.history==='present').length,1);
      assert.equal(await action('确认决定提醒'),true);
      await waitFor(`document.querySelector('[aria-label="决定到期验证"]')?.textContent.includes('已确认')`);
      await awaitReceipt(r=>r.notifications.deliveries.every(d=>d.history==='absent'),'decision acknowledged withdrawn');
      await new Promise(resolve=>setTimeout(resolve,11000));assert.equal((await snapshot()).notifications.deliveries.length,3);
      const close=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});
      assert.equal(close.status,0,close.stderr);
      await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(Error('decision notification window did not close')),7000))]);
      page.close();page=undefined;const reopenPort=await freeLocalPort();
      child=spawn(exe,[],{cwd:dirname(exe),env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`},stdio:'ignore'});
      page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
      await openSettingsAfterMount();
      assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
      await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="提醒中心"]')`);
      const restarted=await snapshot();assert.deepEqual(restarted.jobs,{});assert.equal(restarted.notifications.enabled,false);assert.equal(restarted.notifications.decision_due,false);assert.deepEqual(restarted.notifications.deliveries,[]);
      await openDue();assert.match(await page.evaluate(`document.querySelector('[aria-label="决定到期验证"]')?.textContent`),/已确认/);
      assert.equal(await action('打开决定版本'),true);
      await waitFor(`document.querySelector('details[aria-label="决定版本 ${savedDecision.id}"]')?.open`);
      assert.match(await page.evaluate(`document.querySelector('details[aria-label="决定版本 ${savedDecision.id}"]')?.textContent`),new RegExp(formalValuationId));
      await new Promise(resolve=>setTimeout(resolve,11000));assert.deepEqual((await snapshot()).notifications.deliveries,[]);
      console.log('G17 normal decision-only notifications:',JSON.stringify({decision:savedDecision.id,cycles:third.notifications.deliveries.map(d=>d.decision.cycle_id),no_watch_jobs:true,restart_permission:false,real_click:'not exercised'}));
      return;
    }
    if (process.env.NANFENG_NATIVE_G17_MEETING_NOTIFICATION_PROBE === '1') {
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitFor(`document.querySelector('[aria-label="组合范围映射"]')?.open && !!document.querySelector('[aria-label="范围现金 ${account}"]')`);
      assert.equal(await fill('input[aria-label="组合范围名称"]','Synthetic meeting notification scope'),true);
      await page.evaluate(`document.querySelector('[aria-label="范围现金 ${account}"]')?.click()`);
      assert.equal(await fill('input[aria-label="组合范围核对理由"]','Explicit synthetic account for meeting due notification'),true);
      assert.equal(await click('预览所选组合范围'),true);
      await waitFor(`!!document.querySelector('[aria-label="组合范围确认预览"]')`);
      await page.evaluate(`document.querySelector('[aria-label="组合范围确认预览"] input[type=checkbox]')?.click()`);
      assert.equal(await click('确认保存组合范围'),true);
      await waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"]')?.value`);
      await page.evaluate(`document.querySelector('button[aria-label="投资日志与会议"]')?.click()`);
      await waitFor(`!!document.querySelector('details[aria-label="月季投资会议"]')`);
    await page.evaluate(`document.querySelector('details[aria-label="月季投资会议"]')?.setAttribute('open', '')`);
    assert.equal(await click('读取会议日历'), true);
    await waitFor(`!!document.querySelector('input[aria-label="会议计划名称"]')`);
    assert.equal(await fill('input[aria-label="会议计划名称"]', 'Synthetic monthly review'), true);
    assert.equal(await click('读取会议组合范围'), true);
    await waitFor(`!!document.querySelector('select[aria-label="会议组合范围"] option:not([value=""])')`);
    const meetingScope = await page.evaluate(`document.querySelector('select[aria-label="会议组合范围"] option:not([value=""])')?.value ?? ''`);
    assert.match(meetingScope, /^[0-9a-f]{32}$/);
    assert.equal(await choose('select[aria-label="会议组合范围"]', meetingScope), true);
    assert.equal(await fill('input[aria-label="会议报告币种"]', 'USD'), true);
    assert.equal(await fill('input[aria-label="会议起始年月"]', '2026-08'), true);
    assert.equal(await fill('input[aria-label="会议固定时差"]', '0'), true);
    assert.equal(await fill('textarea[aria-label="会议计划说明"]', 'Synthetic August meeting; historical backfill is not a prior notification'), true);
    assert.equal(await click('预览会议日历计划'), true);
    await waitFor(`!!document.querySelector('[aria-label="会议记录预览"]')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="会议记录预览"]')?.textContent ?? ''`), /Synthetic monthly review/);
    await page.evaluate(`document.querySelector('input[aria-label="确认会议记录"]')?.click()`);
    assert.equal(await click('确认保存会议记录'), true);
    await waitFor(`!!document.querySelector('select[aria-label="查看会议日历"] option:not([value=""])')`);
    if(journalMeetingDraftMode)await waitFor(`document.querySelector('input[aria-label="会议计划名称"]')?.value==='' && document.querySelector('input[aria-label="会议固定时差"]')?.value===''`);
    const meetingPlanId = await page.evaluate(`document.querySelector('select[aria-label="查看会议日历"] option:not([value=""])')?.value ?? ''`);
    assert.match(meetingPlanId, /^[0-9a-f]{32}$/);
    assert.equal(await choose('select[aria-label="查看会议日历"]', meetingPlanId), true);
    await waitFor(`!![...document.querySelectorAll('details[aria-label^="会议候选 "]')].find(x => x.textContent.includes('2026-08'))`);
    const augustCandidate = await page.evaluate(`[...document.querySelectorAll('details[aria-label^="会议候选 "]')].find(x => x.textContent.includes('2026-08'))?.textContent ?? ''`);
    assert.match(augustCandidate, /已到期，待本人归档/);
    assert.match(augustCandidate, /历史补列，未在当时通知/);
    if (process.env.NANFENG_NATIVE_G17_MEETING_NOTIFICATION_PROBE === '1') {
      const snapshot=async()=>{
        await page.evaluate(`(()=>{window.__g17Scheduler={status:'pending'};(async()=>{
          const invoke=window.__TAURI_INTERNALS__.invoke,session=await invoke('identity_action',{request:{action:'boot'}});
          if(!session.profile||!session.access_id||session.error)throw Error('identity unavailable');
          const result=await invoke('identity_action',{request:{action:'finance',key:session.profile.authority+'-'+session.profile.user_id,access_id:session.access_id,operation:{action:'watch_scheduler_state'}}});
          if(result.error||!result.finance?.watch_scheduler)throw Error(result.error||'scheduler missing');
          window.__g17Scheduler={status:'ready',receipt:result.finance.watch_scheduler};
        })().catch(e=>window.__g17Scheduler={status:'error',error:String(e)})})()`);
        await waitFor(`window.__g17Scheduler?.status!=='pending'`);
        const r=await page.evaluate(`window.__g17Scheduler`);assert.equal(r.status,'ready',r.error);return r.receipt;
      };
      const awaitReceipt=async(predicate,label,seconds=20)=>{
        for(let i=0;i<seconds;i++){const r=await snapshot();if(predicate(r))return r;await new Promise(resolve=>setTimeout(resolve,1000));}
        assert.fail(label);
      };
      const openNotificationSettings=async()=>{
        await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
        await waitFor(`!!document.querySelector('[aria-label="自动化与通知实际状态"]')`);
        await page.evaluate(`(()=>{const s=document.querySelector('[aria-label="自动化与通知实际状态"]');if(!s.open)s.querySelector('summary')?.click()})()`);
      };
      const clickNotification=label=>page.evaluate(`(()=>{const b=[...document.querySelectorAll('[aria-label="本次会话Windows通知"] button')].find(b=>b.textContent===${JSON.stringify(label)});if(!b||b.disabled)return false;b.click();return true})()`);
      const openDue=async()=>{
        await page.evaluate(`document.querySelector('button[aria-label="提醒中心"]')?.click()`);
        await waitFor(`document.querySelector('[aria-label="月季会议到期"]')?.textContent.includes('Synthetic monthly review')`);
      };
      await openDue();
      const key=await page.evaluate(`document.querySelector('[aria-label="月季会议到期"] button[aria-label^="确认会议提醒 "]')?.getAttribute('aria-label')?.replace('确认会议提醒 ','')`);
      assert.match(key,new RegExp('^'+meetingPlanId+':[0-9a-f]{32}$'));
      const candidate=key.split(':')[1];
      const empty=await snapshot();assert.deepEqual(empty.jobs,{});assert.equal(empty.notifications.enabled,false);assert.equal(empty.notifications.meeting_due,false);
      await openNotificationSettings();assert.equal(await clickNotification('读取本机通知实际状态'),true);
      await waitFor(`document.querySelector('[aria-label="本次会话Windows通知"]')?.textContent.includes('本次通知尝试回执 0/32')`);
      assert.equal(await page.evaluate(`document.querySelector('input[aria-label="包含会议到期待办通知"]')?.checked`),false);
      await page.evaluate(`document.querySelector('input[aria-label="授权本次会话Windows通知"]')?.click();document.querySelector('input[aria-label="包含会议到期待办通知"]')?.click()`);
      assert.equal(await clickNotification('启用本次会话Windows通知'),true);
      await waitFor(`document.querySelector('[aria-label="本次会话Windows通知"]')?.textContent.includes('会议到期：已授权')`);
      const first=await awaitReceipt(r=>r.notifications.deliveries.length===1&&r.notifications.deliveries[0].history==='present','meeting submitted without a watch job');
      assert.deepEqual(first.jobs,{});assert.equal(first.notifications.deliveries[0].meeting.candidate_id,candidate);assert.equal(first.notifications.deliveries[0].meeting.cycle_id,candidate);
      assert.equal(first.notifications.deliveries[0].job_id,'');assert.equal(first.notifications.deliveries[0].status,'submitted');
      await new Promise(resolve=>setTimeout(resolve,11000));assert.equal((await snapshot()).notifications.deliveries.length,1,'ordinary ticks do not repeat same due cycle');
      await openDue();
      const until=Math.ceil((Date.now()+15000)/60000)*60000;
      const localUntil=new Date(until-new Date().getTimezoneOffset()*60000).toISOString().slice(0,16);
      assert.equal(await fill('input[aria-label="会议延后日期 '+key+'"]',localUntil),true);
      await page.evaluate(`document.querySelector(${JSON.stringify('button[aria-label="延后会议提醒 '+key+'"]')})?.click()`);
      await waitFor(`document.querySelector('[aria-label="月季会议到期"]')?.textContent.includes('已延后至')`);
      const deferred=await awaitReceipt(r=>r.notifications.deliveries[0].history==='absent','snoozed exact notification withdrawn');assert.equal(deferred.notifications.deliveries.length,1);
      const second=await awaitReceipt(r=>r.notifications.deliveries.length===2&&r.notifications.deliveries.some(d=>d.history==='present'),'snooze due creates one new wake cycle',90);
      const wake=second.notifications.deliveries.find(d=>d.history==='present');assert.equal(wake.meeting.candidate_id,candidate);assert.notEqual(wake.meeting.cycle_id,candidate);
      await openDue();assert.equal(await fill('input[aria-label="会议关闭原因 '+key+'"]','Synthetic explicit close'),true);
      await page.evaluate(`document.querySelector(${JSON.stringify('button[aria-label="关闭会议提醒 '+key+'"]')})?.click()`);
      await waitFor(`!!document.querySelector(${JSON.stringify('button[aria-label="恢复会议提醒 '+key+'"]')})`);
      await awaitReceipt(r=>r.notifications.deliveries.every(d=>d.history==='absent'),'closed cycle withdrawn');
      await page.evaluate(`document.querySelector(${JSON.stringify('button[aria-label="恢复会议提醒 '+key+'"]')})?.click()`);
      await waitFor(`!!document.querySelector(${JSON.stringify('button[aria-label="确认会议提醒 '+key+'"]')})`);
      const third=await awaitReceipt(r=>r.notifications.deliveries.length===3&&r.notifications.deliveries.some(d=>d.history==='present'),'explicit reopen produces new cycle');
      assert.equal(new Set(third.notifications.deliveries.map(d=>d.meeting.cycle_id)).size,3);
      await page.evaluate(`document.querySelector(${JSON.stringify('button[aria-label="确认会议提醒 '+key+'"]')})?.click()`);
      await waitFor(`document.querySelector('[aria-label="月季会议到期"]')?.textContent.includes('已确认')`);
      await awaitReceipt(r=>r.notifications.deliveries.every(d=>d.history==='absent'),'acknowledged meeting withdrawn');
      await new Promise(resolve=>setTimeout(resolve,11000));assert.equal((await snapshot()).notifications.deliveries.length,3);
      // Real normal window close and same isolated identity restart: permission is session-only.
      const close=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});
      assert.equal(close.status,0,close.stderr);
      await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(Error('meeting notification window did not close')),7000))]);
      page.close();page=undefined;const reopenPort=await freeLocalPort();
      child=spawn(exe,[],{cwd:dirname(exe),env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`},stdio:'ignore'});
      page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
      await openSettingsAfterMount();assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
      await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="提醒中心"]')`);
      const restarted=await snapshot();assert.deepEqual(restarted.jobs,{});assert.equal(restarted.notifications.enabled,false);assert.equal(restarted.notifications.meeting_due,false);assert.deepEqual(restarted.notifications.deliveries,[]);
      await openDue();assert.match(await page.evaluate(`document.querySelector('[aria-label="月季会议到期"]')?.textContent`),/已确认/);
      await new Promise(resolve=>setTimeout(resolve,11000));assert.deepEqual((await snapshot()).notifications.deliveries,[]);
      console.log('G17 normal meeting-only notifications:',JSON.stringify({plan:meetingPlanId,candidate,cycles:third.notifications.deliveries.map(d=>d.meeting.cycle_id),no_watch_jobs:true,restart_permission:false,real_click:'not exercised'}));
      return;
    }
    }
    if (process.env.NANFENG_NATIVE_G21_SCHEDULER_PROBE === '1') {
      const notificationMode=process.env.NANFENG_NATIVE_G21_NOTIFICATION_PROBE==='1';
      const clickNotification=async label=>page.evaluate(`(() => {const button=[...document.querySelectorAll('[aria-label="本次会话Windows通知"] button')].find(x=>x.textContent.trim()===${JSON.stringify(label)}&&!x.disabled);button?.click();return !!button})()`);
      if(notificationMode){
        await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
        await waitFor(`!!document.querySelector('[aria-label="本次会话Windows通知"]')`);
        await page.evaluate(`document.querySelector('[aria-label="自动化与通知实际状态"]')?.setAttribute('open','')`);
        assert.equal(await clickNotification('读取本机通知实际状态'),true);
        await waitFor(`!document.querySelector('input[aria-label="授权本次会话Windows通知"]')?.disabled`);
        await page.evaluate(`document.querySelector('input[aria-label="授权本次会话Windows通知"]')?.click()`);
        assert.equal(await clickNotification('启用本次会话Windows通知'),true);
        await waitFor(`document.querySelector('[aria-label="本次会话Windows通知"] [role="status"]')?.textContent.includes('本次会话已开启')`);
      }
      const clickWatch = async label => page.evaluate(`(() => {const button=[...document.querySelectorAll('[aria-label="本地观察与提醒"] button')].find(x=>x.textContent.trim()===${JSON.stringify(label)}&&!x.disabled);button?.click();return !!button})()`);
      const openWatch = async () => {
        await page.evaluate(`document.querySelector('button[aria-label="提醒中心"]')?.click()`);
        await waitFor(`!!document.querySelector('select[aria-label="观察证券"]:not(:disabled) option[value="${instrument}"]')`);
        assert.equal(await choose('select[aria-label="观察证券"]', instrument), true);
        await waitFor(`!![...document.querySelectorAll('[aria-label="本地观察与提醒"] button')].find(x=>x.textContent.trim()==='读取观察与本地来源'&&!x.disabled)`);
        assert.equal(await clickWatch('读取观察与本地来源'), true,await page.evaluate(`JSON.stringify({buttons:[...document.querySelectorAll('[aria-label="本地观察与提醒"] button')].map(x=>({text:x.textContent,disabled:x.disabled})),status:document.querySelector('[aria-label="本地观察与提醒"] [role="status"]')?.textContent})`));
        await waitFor(`!!document.querySelector('select[aria-label="观察估值版本"] option[value="${formalValuationId}"]')`);
      };
      const readFacts = () => page.evaluate(`JSON.parse([...document.querySelectorAll('[aria-label="观察报告"] details')].find(x=>x.querySelector('summary')?.textContent==='运行、尝试、失败与费用事实')?.querySelector('pre')?.textContent ?? '[]')`);
      const refresh = async () => {
        assert.equal(await clickWatch('读取观察与本地来源'), true);
        await waitFor(`!!document.querySelector('[aria-label="观察报告"]')`);
        // Await IPC completion, not a manual Tick or injected clock.
        await new Promise(resolve=>setTimeout(resolve,300));
        return readFacts();
      };
      await openWatch();
      assert.equal(await choose('select[aria-label="观察估值版本"]',formalValuationId),true);
      assert.equal(await fill('input[aria-label="观察任务键"]','Synthetic G21 local scheduler'),true);
      assert.equal(await fill('input[aria-label="观察间隔"]','10000'),true);
      await page.evaluate(`(()=>{window.__g21Listing={state:'pending'};(async()=>{const invoke=window.__TAURI_INTERNALS__.invoke;const session=await invoke('identity_action',{request:{action:'boot'}});const response=await invoke('identity_action',{request:{action:'finance',key:session.profile.authority+'-'+session.profile.user_id,access_id:session.access_id,operation:{action:'open',create:false}}});if(response.error)throw Error(response.error);window.__g21Listing={state:'ready',timezone:response.finance?.securities?.find(item=>item.instrument===${JSON.stringify(instrument)})?.timezone}})().catch(error=>window.__g21Listing={state:'failed',error:String(error)});return true})()`);
      await waitFor(`window.__g21Listing?.state!=='pending'`);
      const listingRead=await page.evaluate(`window.__g21Listing`);assert.equal(listingRead.state,'ready',JSON.stringify(listingRead));
      const listingTimezone=listingRead.timezone;
      assert.ok(listingTimezone,'read actual synthetic listing timezone');
      const offsetLabel=new Intl.DateTimeFormat('en-US',{timeZone:listingTimezone,timeZoneName:'longOffset'}).formatToParts(new Date()).find(part=>part.type==='timeZoneName')?.value;
      const offsetMatch=offsetLabel?.match(/^GMT(?:([+-])(\d{2}):(\d{2}))?$/);assert.ok(offsetMatch,'actual listing UTC offset');
      const utcOffset=offsetMatch[1]?(offsetMatch[1]==='-'?-1:1)*(Number(offsetMatch[2])*60+Number(offsetMatch[3])):0;
      assert.equal(await fill('input[aria-label="观察UTC偏移"]',String(utcOffset)),true);
      await page.evaluate(`document.querySelector('input[aria-label="允许本地观察读取研究"]')?.click()`);
      assert.equal(await clickWatch('预览创建观察'),true);
      await waitFor(`!!document.querySelector('[aria-label="观察动作预览"]')`);
      await page.evaluate(`document.querySelector('input[aria-label="确认冻结观察动作"]')?.click()`);
      assert.equal(await clickWatch('确认本地观察动作'),true);
      await waitFor(`!!document.querySelector('[aria-label="本次会话本地调度"]')`);
      const jobId=await page.evaluate(`document.querySelector('select[aria-label="观察任务选择"]')?.value`);
      assert.match(jobId,/^[0-9a-f]{32}$/);
      assert.equal(await clickWatch('读取调度状态与运行历史'),true);
      await waitFor(`document.querySelector('[aria-label="本次会话本地调度"]')?.textContent.includes('本次会话未开启')`);
      await page.evaluate(`document.querySelector('input[aria-label="授权本次会话本地跟踪"]')?.click()`);
      assert.equal(await clickWatch('开启或恢复本地跟踪'),true);
      await waitFor(`document.querySelector('[aria-label="本次会话本地调度"]')?.textContent.includes('已开启本地调度')`);
      await new Promise(resolve=>setTimeout(resolve,6000));
      let facts=await refresh();
      assert.equal(facts.filter(f=>f.kind==='run').length,1,'natural native timer commits a frozen run');
      assert.equal(facts.filter(f=>f.kind==='attempt').length,1);
      assert.equal(facts.filter(f=>f.kind==='completion').length,1);
      assert.equal(facts.find(f=>f.kind==='completion').value.outcome,'unknown_calendar');
      const noticeCount=facts.filter(f=>f.kind==='notification').length;
      assert.equal(noticeCount,1,'unknown calendar is visible as one local reminder');
      if(notificationMode){
        await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
        assert.equal(await clickNotification('读取本机通知实际状态'),true);
        await waitFor(`document.querySelector('[aria-label="本次会话Windows通知"]')?.textContent.includes('已提交Windows')`);
        const cue=await page.evaluate(`document.querySelector('[aria-label="本次会话Windows通知"]')?.innerText`);
        assert.match(cue,/通知尝试回执 1\/32/);assert.match(cue,/当前系统历史存在/);
        console.log('G21 normal Windows notification receipt:',cue);
        if(process.env.NANFENG_NATIVE_G21_NOTIFICATION_CLICK_PROBE==='1'){
          console.log('G21 awaiting real Windows notification click; job:',jobId);
          let activated=false;
          for(let attempt=0;attempt<900;attempt++){
            if(await page.evaluate(`document.querySelector('button[aria-label="提醒中心"]')?.getAttribute('aria-current')==='page'&&document.querySelector('select[aria-label="观察任务选择"]')?.value===${JSON.stringify(jobId)}`)){activated=true;break;}
            await new Promise(resolve=>setTimeout(resolve,100));
          }
          assert.equal(activated,true,'real OS Activated routes to this exact current-owner reminder and frozen job');
          assert.equal((await readFacts()).filter(f=>f.kind==='job').map(f=>f.value.id).join(','),jobId);
          await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
          assert.equal(await clickNotification('读取本机通知实际状态'),true);
          await waitFor(`document.querySelector('[aria-label="本次会话Windows通知"]')?.textContent.includes('收到本次进程点击回调')`);
          console.log('G21 real OS click receipt:',await page.evaluate(`document.querySelector('[aria-label="本次会话Windows通知"]')?.innerText`));
          return;
        }
        await page.evaluate(`document.querySelector('button[aria-label="提醒中心"]')?.click()`);
      }
      assert.equal(await page.evaluate(`document.querySelector('[aria-label="观察报告"]')?.textContent.includes('日历未知')`),true);
      assert.equal(await choose('select[aria-label="观察任务选择"]',''),true);
      await waitFor(`!![...document.querySelectorAll('[aria-label="本地提醒收件箱"] article')].find(x=>x.textContent.includes('Synthetic G21 local scheduler'))`);
      await page.evaluate(`(()=>{const article=[...document.querySelectorAll('[aria-label="本地提醒收件箱"] article')].find(x=>x.textContent.includes('Synthetic G21 local scheduler'));if(!article)throw Error('exact scheduler reminder missing');[...article.querySelectorAll('button')].find(x=>x.textContent==='查看冻结详情')?.click()})()`);
      await waitFor(`document.querySelector('select[aria-label="观察任务选择"]')?.value===${JSON.stringify(jobId)}`);
      assert.equal((await readFacts()).filter(f=>f.kind==='job').map(f=>f.value.id).join(','),jobId,'reminder returns to this exact frozen job');
      assert.equal(await clickWatch('读取调度状态与运行历史'),true);
      await waitFor(`document.querySelector('[aria-label="本次会话本地调度"]')?.textContent.includes('已开启本地调度')`);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      await waitFor(`!!document.querySelector('[aria-label="自动化与通知实际状态"]')`);
      await page.evaluate(`(()=>{const section=document.querySelector('[aria-label="自动化与通知实际状态"]');if(section&&!section.open)section.querySelector('summary')?.click()})()`);
      const clickSettingsScheduler = label => page.evaluate(`(()=>{const button=[...document.querySelectorAll('[aria-label="自动化与通知实际状态"] button')].find(x=>x.textContent===${JSON.stringify(label)}&&!x.disabled);button?.click();return !!button})()`);
      assert.equal(await clickSettingsScheduler('读取本次会话全部调度状态'),true);
      await waitFor(`document.querySelector('[aria-label="自动化与通知实际状态"]')?.textContent.includes('已授权自动跟踪 1 项')`);
      assert.equal(await page.evaluate(`document.querySelector('[aria-label="自动化与通知实际状态"]')?.textContent.includes('最近原生轮询')`),true);
      assert.equal(await clickSettingsScheduler('停止本次会话全部本地跟踪'),true);
      await waitFor(`document.querySelector('[aria-label="自动化与通知实际状态"]')?.textContent.includes('已授权自动跟踪 0 项')`);
      if(notificationMode){
        assert.equal(await clickNotification('读取本机通知实际状态'),true);
        await waitFor(`document.querySelector('[aria-label="本次会话Windows通知"] [role="status"]')?.textContent.includes('本次会话未开启或已停止')`);
        assert.match(await page.evaluate(`document.querySelector('[aria-label="本次会话Windows通知"]')?.innerText`),/当前系统历史不存在/);
      }
      await page.evaluate(`document.querySelector('button[aria-label="提醒中心"]')?.click()`);
      assert.equal(await clickWatch('读取调度状态与运行历史'),true);
      await waitFor(`document.querySelector('[aria-label="本次会话本地调度"]')?.textContent.includes('本次会话未开启或已停止')`);
      await new Promise(resolve=>setTimeout(resolve,11000));
      facts=await refresh();assert.equal(facts.filter(f=>f.kind==='run').length,1,'stopped past due time adds nothing');
      await page.evaluate(`document.querySelector('input[aria-label="授权本次会话本地跟踪"]')?.click()`);
      assert.equal(await clickWatch('开启或恢复本地跟踪'),true);
      await waitFor(`document.querySelector('[aria-label="本次会话本地调度"]')?.textContent.includes('已开启本地调度')`);
      await new Promise(resolve=>setTimeout(resolve,6000));
      facts=await refresh();assert.equal(facts.filter(f=>f.kind==='run').length,2);
      assert.equal(facts.filter(f=>f.kind==='notification').length,noticeCount,'unchanged unknown calendar does not spam');
      const close=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});
      assert.equal(close.status,0,close.stderr);
      await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(new Error('scheduler sample did not close')),7000))]);
      page.close();page=undefined;
      const reopenPort=await freeLocalPort();
      child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
      await openSettingsAfterMount();
      assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
      assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
      await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="提醒中心"]')`);
      await page.evaluate(`document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="设置"]')?.click()`);
      await waitFor(`!!document.querySelector('[aria-label="自动化与通知实际状态"]')`);
      await page.evaluate(`(()=>{const section=document.querySelector('[aria-label="自动化与通知实际状态"]');if(section&&!section.open)section.querySelector('summary')?.click()})()`);
      assert.equal(await clickSettingsScheduler('读取本次会话全部调度状态'),true);
      await waitFor(`document.querySelector('[aria-label="自动化与通知实际状态"]')?.textContent.includes('已授权自动跟踪 0 项')`);
      assert.equal(await page.evaluate(`document.querySelector('[aria-label="自动化与通知实际状态"]')?.textContent.includes('本次会话没有授权任务')`),true);
      if(notificationMode){
        assert.equal(await clickNotification('读取本机通知实际状态'),true);
        await waitFor(`document.querySelector('[aria-label="本次会话Windows通知"] [role="status"]')?.textContent.includes('本次会话未开启或已停止')`);
        assert.match(await page.evaluate(`document.querySelector('[aria-label="本次会话Windows通知"]')?.innerText`),/通知尝试回执 0\/32/);
      }
      await openWatch();assert.equal(await choose('select[aria-label="观察任务选择"]',jobId),true);
      assert.equal(await clickWatch('读取调度状态与运行历史'),true);
      await waitFor(`document.querySelector('[aria-label="本次会话本地调度"]')?.textContent.includes('本次会话未开启或已停止')`);
      await new Promise(resolve=>setTimeout(resolve,11000));
      facts=await refresh();assert.equal(facts.filter(f=>f.kind==='run').length,2,'restart keeps exact history without authorization');
      return;
    }
    let opportunityObservationId = '';
    if (opportunityFormMode) {
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitFor(`!!document.querySelector('button[aria-label="核对Synthetic source account行情证据"]')`);
      await page.evaluate(`document.querySelector('button[aria-label="核对Synthetic source account行情证据"]')?.click()`);
      await waitFor(`!!document.querySelector('select[aria-label="行情证券"]')`);
      assert.equal(await choose('select[aria-label="行情证券"]', listing), true);
      const marketNow = Date.now();
      const zoneParts = Intl.DateTimeFormat('en-US', {timeZone:'America/New_York', timeZoneName:'shortOffset', year:'numeric', month:'2-digit', day:'2-digit'}).formatToParts(new Date(marketNow));
      const zonePart = type => zoneParts.find(part => part.type === type).value;
      const marketDate = `${zonePart('year')}-${zonePart('month')}-${zonePart('day')}`;
      const offsetMatch = /^GMT([+-])(\d{1,2})(?::(\d{2}))?$/.exec(zonePart('timeZoneName'));
      assert.ok(offsetMatch, 'the synthetic listing timezone needs an explicit observed offset');
      const marketOffset = (offsetMatch[1] === '+' ? 1 : -1) * (Number(offsetMatch[2]) * 60 + Number(offsetMatch[3] ?? 0));
      const archiveMarket = async (kind, raw) => {
        await page.evaluate(`document.querySelector('[aria-label="统一账户与市场视图"] details')?.setAttribute('open', '')`);
        if (kind === 'session') await page.evaluate(`(() => { const input = [...document.querySelectorAll('[aria-label="统一账户与市场视图"] select')].find(x => x.closest('label')?.textContent.includes('覆盖程度')); input.value='complete'; input.dispatchEvent(new Event('change',{bubbles:true})); })()`);
        assert.equal(await fill('input[aria-label="行情来源名称"]', 'isolated-local-quote'), true);
        assert.equal(await page.evaluate(`(() => { const input = document.querySelector('input[aria-label="本地行情JSON"]'); const transfer = new DataTransfer(); transfer.items.add(new File([${JSON.stringify(JSON.stringify(raw))}], '${kind}.json', {type:'application/json'})); input.files = transfer.files; input.dispatchEvent(new Event('change', {bubbles:true})); return input.files.length === 1; })()`), true);
        await waitFor(`document.querySelector('input[aria-label="行情市场日期"]')?.value === ${JSON.stringify(marketDate)} && document.querySelector('input[aria-label="终端UTC偏移"]')?.value === ${JSON.stringify(String(marketOffset))} && document.querySelector('input[aria-label="行情覆盖起始"]')?.value === ${JSON.stringify(String(marketNow))} && document.querySelector('select[aria-label="文件类型"]')?.value === ${JSON.stringify(kind)}`);
        await page.evaluate(`document.querySelector('[aria-label="统一账户与市场视图"] input[type="checkbox"]:not(:checked)')?.click()`);
        await waitFor(`!![...document.querySelectorAll('[aria-label="统一账户与市场视图"] button')].find(x => x.textContent.includes('归档行情文件') && !x.disabled)`);
        const previousReceipt = await page.evaluate(`document.querySelector('[aria-label="统一账户与市场视图"] > p[role="status"]')?.innerText ?? ''`);
        assert.equal(await click('归档行情文件并保留原始证据'), true);
        await waitFor(`(() => { const receipt = document.querySelector('[aria-label="统一账户与市场视图"] > p[role="status"]')?.innerText ?? ''; return receipt.includes('已归档') && receipt !== ${JSON.stringify(previousReceipt)}; })()`);
        const receipt = await page.evaluate(`document.querySelector('[aria-label="统一账户与市场视图"] > p[role="status"]')?.innerText ?? ''`);
        assert.match(receipt, /可读取状态；金融账本未写入/);
      };
      await archiveMarket('quote', {kind:'quote', effective_ms:marketNow, price:'120', status:'derived_estimate', interval:'tick'});
      await archiveMarket('session', {kind:'session', effective_ms:marketNow, status:'trading'});
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitFor(`!!document.querySelector('[aria-label="身份多币种汇总"]')`);
      await waitFor(`!![...document.querySelectorAll('[aria-label="身份多币种汇总"] button')].find(x => x.textContent.trim() === '读取跨币汇总' && !x.disabled)`);
      assert.equal(await click('读取跨币汇总'), true);
      await waitFor(`!!document.querySelector('[aria-label="当前跨币汇总"]')`);
      await waitFor(`!![...document.querySelectorAll('[aria-label="身份多币种汇总"] button')].find(x => x.textContent.trim() === '读取跨币汇总' && !x.disabled)`);
      await page.evaluate(`(() => { const checkbox=[...document.querySelectorAll('[aria-label="身份多币种汇总"] label')].find(x => x.textContent.includes('确认冻结上述参数'))?.querySelector('input[type=checkbox]'); if(checkbox && !checkbox.checked)checkbox.click(); })()`);
      const summaryFreezeState = await page.evaluate(`({checked:[...document.querySelectorAll('[aria-label="身份多币种汇总"] label')].find(x => x.textContent.includes('确认冻结上述参数'))?.querySelector('input[type=checkbox]')?.checked,checkboxDisabled:[...document.querySelectorAll('[aria-label="身份多币种汇总"] label')].find(x => x.textContent.includes('确认冻结上述参数'))?.querySelector('input[type=checkbox]')?.disabled,disabled:[...document.querySelectorAll('[aria-label="身份多币种汇总"] button')].find(x => x.textContent.trim() === '确认冻结汇总')?.disabled,stale:!!document.querySelector('[aria-label="过期跨币汇总"]'),status:document.querySelector('[aria-label="身份多币种汇总"] [role="status"]')?.textContent})`);
      assert.equal(summaryFreezeState.checked, true, JSON.stringify(summaryFreezeState));
      await waitFor(`!![...document.querySelectorAll('[aria-label="身份多币种汇总"] button')].find(x => x.textContent.trim() === '确认冻结汇总' && !x.disabled)`);
      assert.equal(await click('确认冻结汇总'), true);
      await waitFor(`!![...document.querySelectorAll('[aria-label="身份多币种汇总"] summary')].find(x => x.textContent.startsWith('冻结 '))`);
      await page.evaluate(`document.querySelector('button[aria-label="估值"]')?.click()`);
      await waitFor(`!!document.querySelector('select[aria-label="估值证券"] option:not([value=""])')`);
      assert.equal(await choose('select[aria-label="估值证券"]', instrument), true);
      assert.equal(await click('读取估值与机会'), true);
      await waitFor(`!!document.querySelector('select[aria-label="观察所用正式估值"] option:not([value=""])')`);
      assert.equal(await click('读取本人冻结汇总'), true);
      await waitFor(`!!document.querySelector('select[aria-label="机会组合冻结汇总"] option:not([value=""])')`);
      const summaryId = await page.evaluate(`document.querySelector('select[aria-label="机会组合冻结汇总"] option:not([value=""])')?.value`);
      assert.match(summaryId, /^[0-9a-f]{32}$/);
      assert.equal(await choose('select[aria-label="机会组合冻结汇总"]', summaryId), true);
      assert.equal(await click('读取所选证券的冻结组合来源'), true);
      await waitFor(`document.querySelector('[aria-label="人工机会观察表单"]')?.innerText.includes(${JSON.stringify(summaryId)})`);
      assert.equal(await choose('select[aria-label="观察所用正式估值"]', formalValuationId), true);
      assert.equal(await fill('input[aria-label="机会观察审阅依据"]', 'Synthetic valuation and frozen summary reviewed; missing price remains unknown'), true);
      await page.evaluate(`document.querySelector('input[aria-label="确认人工机会条件"]')?.click()`);
      assert.equal(await click('预览人工机会观察条件'), true);
      await waitFor(`!!document.querySelector('[aria-label="机会观察预览"]')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="机会观察预览"]')?.innerText ?? ''`), new RegExp(formalValuationId));
      assert.equal(await fill('input[aria-label="机会观察审阅依据"]', 'Synthetic sources reviewed again; missing price remains unknown'), true);
      await waitFor(`!document.querySelector('[aria-label="机会观察预览"]')`);
      await waitFor(`!!document.querySelector('input[aria-label="确认人工机会条件"]:not(:disabled)')`);
      await page.evaluate(`document.querySelector('input[aria-label="确认人工机会条件"]')?.click()`);
      await waitFor(`!![...document.querySelectorAll('[aria-label="人工机会观察表单"] button')].find(x => x.textContent.trim() === '预览人工机会观察条件' && !x.disabled)`);
      assert.equal(await click('预览人工机会观察条件'), true);
      await waitFor(`!!document.querySelector('[aria-label="机会观察预览"]')`);
      await page.evaluate(`document.querySelector('input[aria-label="确认人工机会观察"]')?.click()`);
      assert.equal(await click('确认保存机会观察'), true);
      await waitFor(`!!document.querySelector('[aria-label="透明估值与机会审阅"] [aria-label^="机会报告 "]')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="透明估值与机会审阅"] [aria-label^="机会报告 "]')?.innerText ?? ''`), /Unknown|未知/);
      if (!opportunityDecisionMode) {
        opportunityObservationId = await page.evaluate(`document.querySelector('[aria-label="透明估值与机会审阅"] [aria-label^="机会报告 "]')?.getAttribute('aria-label')?.replace('机会报告 ', '') ?? ''`);
        assert.match(opportunityObservationId, /^[0-9a-f]{32}$/);
        const closeOpportunityApp = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`], {windowsHide:true, encoding:'utf8', timeout:15000});
        assert.equal(closeOpportunityApp.status, 0, closeOpportunityApp.error?.message ?? closeOpportunityApp.stderr);
        await Promise.race([new Promise(resolve => child.once('exit', resolve)), new Promise((_, reject) => setTimeout(() => reject(new Error('native opportunity window did not close')), 7000))]);
        page.close(); page = undefined;
        const opportunityReopenPort = await freeLocalPort();
        child = spawn(exe, [], {cwd:dirname(exe), stdio:'ignore', env:{...process.env, APPDATA:join(root,'Roaming'), LOCALAPPDATA:join(root,'Local'), NANFENG_FOUNDATION_PROBE_ROOT:root, WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${opportunityReopenPort}`}});
        page = await connectPage((await waitForPage(opportunityReopenPort, child)).webSocketDebuggerUrl);
        await openSettingsAfterMount();
        assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
        assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
        await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
        await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="估值"]')`);
        await page.evaluate(`document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="估值"]')?.click()`);
        await waitFor(`!!document.querySelector('select[aria-label="估值证券"] option[value="${instrument}"]')`);
        assert.equal(await choose('select[aria-label="估值证券"]', instrument), true);
        await waitFor(`!![...document.querySelectorAll('[aria-label="透明估值与机会审阅"] button')].find(x => x.textContent.trim() === '读取估值与机会' && !x.disabled)`);
        assert.equal(await click('读取估值与机会'), true);
        await waitFor(`!!document.querySelector('[aria-label="机会报告 ${opportunityObservationId}"]')`);
        const reopenedOpportunity = await page.evaluate(`document.querySelector('[aria-label="机会报告 ${opportunityObservationId}"]')?.textContent ?? ''`);
        assert.match(reopenedOpportunity, /Unknown|未知/);
        assert.match(reopenedOpportunity, /price · unknown/);
        assert.match(reopenedOpportunity, new RegExp(formalValuationId));
        const reopenedPublication = await page.evaluate(`(() => { const details=[...document.querySelectorAll('[aria-label="透明估值与机会审阅"] details')].find(x=>x.querySelector('summary')?.textContent.includes('正式估值 v1 · ${formalValuationId}')); return details?.textContent ?? ''; })()`);
        assert.match(reopenedPublication, new RegExp(financialEvidenceId));
        return;
      }
      opportunityObservationId = await page.evaluate(`document.querySelector('[aria-label="透明估值与机会审阅"] [aria-label^="机会报告 "]')?.getAttribute('aria-label')?.replace('机会报告 ', '') ?? ''`);
      assert.match(opportunityObservationId, /^[0-9a-f]{32}$/);
      await waitFor(`!!document.querySelector('button[aria-label="以机会观察 ${opportunityObservationId} 建立决定"]:not(:disabled)')`);
      assert.equal(await page.evaluate(`(() => { const button=document.querySelector('button[aria-label="以机会观察 ${opportunityObservationId} 建立决定"]'); button?.click(); return !!button; })()`), true);
      await waitFor(`!!document.querySelector('[aria-label="精确机会进入投资日志"]')`);
    }
    if (!opportunityDecisionMode) {
      assert.equal(await click('引用此正式估值写入投资日志'), true);
      await waitFor(`!!document.querySelector('[aria-label="正式估值进入投资日志"]')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="正式估值进入投资日志"]')?.textContent ?? ''`), new RegExp(formalValuationId));
    }
    assert.equal(await click(opportunityDecisionMode ? '引用此机会建立决定草稿' : '引用此正式估值建立决定草稿'), true);
    await waitFor(`document.querySelector('select[aria-label="决定证券"]')?.value === ${JSON.stringify(instrument)} && !!document.querySelector('input[aria-label="决定引用估值 ${formalValuationId}"]')?.checked`);
    assert.equal(await choose('select[aria-label="决定账户"]', account), true);
    await waitFor(`document.querySelector('select[aria-label="决定账户"]')?.value === ${JSON.stringify(account)} && !!document.querySelector('select[aria-label="决定上市线"] option:not([value=""])')`);
    const decisionListing = await page.evaluate(`document.querySelector('select[aria-label="决定上市线"] option:not([value=""])')?.value`);
    assert.equal(await choose('select[aria-label="决定上市线"]', decisionListing), true);
    const fillDecisionText = async (label, value) => page.evaluate(`(() => {
      const input = document.querySelector(${JSON.stringify(`textarea[aria-label="${label}"]`)});
      if (!input) return false;
      Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set.call(input, ${JSON.stringify(value)});
      input.dispatchEvent(new Event('input', { bubbles: true })); return true;
    })()`);
    const decisionTitle = planDueMode ? 'Synthetic AAPL unexecuted plan' : 'Synthetic AAPL valuation-backed decision';
    for (const [label, value] of [
      ['决定标题', decisionTitle],
      ['决定理由', 'Human-reviewed synthetic valuation version and source evidence'],
      ['核心假设', 'Synthetic operating assumptions remain reviewable'],
      ['最大风险', 'The synthetic assumptions may not hold'],
      ['逻辑失效条件', 'Source evidence contradicts the thesis'],
      ['替代方案', 'Hold cash and reassess'],
      ['机会成本', 'Potential return from alternative assets'],
      ['未来验证指标', 'New original report and cash flow'],
      ['本版决定记录原因', 'Initial isolated decision record'],
    ]) assert.equal(await fillDecisionText(label, value), true, label);
    if (planDueMode) {
      assert.equal(await choose('select[aria-label="决定记录方式"]', 'retrospective'), true);
      assert.equal(await choose('select[aria-label="类型化日志阶段"]', 'plan'), true);
      assert.equal(await fill('input[aria-label="决定验证日期"]', new Date().toISOString().slice(0, 10)), true);
    }
    if(sellMode)assert.equal(await choose('select[aria-label="投资动作"]','sell'),true);
    assert.equal(await fill('input[aria-label="计划价格"]', '100'), true);
    assert.equal(await fill('input[aria-label="计划数量"]', '2'), true);
    assert.equal(await fill('input[aria-label="计划成交金额（不含费税）"]', '200'), true);
    assert.equal(await fill('input[aria-label="目标仓位比例（0至1）"]', '0.1'), true);
    assert.equal(await fill('input[aria-label="快照UTC时差小时"]', '0'), true);
    await waitFor(`!![...document.querySelectorAll('[aria-label="类型化投资决定"] button')].find(x => x.textContent.trim() === '预览类型化决定' && !x.disabled)`);
    assert.equal(await click('预览类型化决定'), true);
    await waitFor(`!!document.querySelector('[aria-label="类型化决定预览"]')`);
    const decisionPreview = await page.evaluate(`document.querySelector('[aria-label="类型化决定预览"]')?.textContent ?? ''`);
    assert.match(decisionPreview, new RegExp(decisionTitle));
    assert.match(decisionPreview, new RegExp(formalValuationId), 'the exact published valuation must be frozen in the decision preview');
    if (opportunityDecisionMode) assert.match(decisionPreview, new RegExp(opportunityObservationId), 'the exact opportunity report must be frozen in the decision preview');
    await page.evaluate(`document.querySelector('input[aria-label="确认类型化决定"]')?.click()`);
    assert.equal(await click('确认保存投资决定'), true);
    await waitFor(`document.querySelector('[aria-label="类型化决定历史"]')?.textContent.includes(${JSON.stringify(decisionTitle)}) && document.querySelector('[aria-label="类型化投资决定"] [role="status"]')?.textContent.includes('已保存人工决定并重读精确版本')`);
    const savedDecision = await page.evaluate(`(() => {
      const version = [...document.querySelectorAll('details[aria-label^="决定版本 "]')].find(x => x.textContent.includes(${JSON.stringify(decisionTitle)}));
      return {id:version?.getAttribute('aria-label')?.replace('决定版本 ', '') ?? '', frozen:version?.textContent ?? ''};
    })()`);
    assert.match(savedDecision.id, /^[0-9a-f]{32}$/);
    assert.match(savedDecision.frozen, new RegExp(formalValuationId));
    if (opportunityDecisionMode) assert.match(savedDecision.frozen, new RegExp(opportunityObservationId));
    assert.doesNotMatch(savedDecision.frozen, /历史成交关联/, 'saving a decision must not silently attach execution');
    const closeDecisionApp = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`], {windowsHide:true, encoding:'utf8', timeout:15000});
    assert.equal(closeDecisionApp.status, 0, closeDecisionApp.error?.message ?? closeDecisionApp.stderr);
    await Promise.race([new Promise(resolve => child.once('exit', resolve)), new Promise((_, reject) => setTimeout(() => reject(new Error('native decision window did not close')), 7000))]);
    page.close(); page = undefined;
    const decisionReopenPort = await freeLocalPort();
    child = spawn(exe, [], {cwd:dirname(exe), stdio:'ignore', env:{...process.env, APPDATA:join(root,'Roaming'), LOCALAPPDATA:join(root,'Local'), NANFENG_FOUNDATION_PROBE_ROOT:root, WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${decisionReopenPort}`}});
    page = await connectPage((await waitForPage(decisionReopenPort, child)).webSocketDebuggerUrl);
    await openSettingsAfterMount();
    await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
    assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
    assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
    await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
    await openJournalAfterLogin();
    await waitFor(`!![...document.querySelectorAll('[aria-label="类型化投资决定"] button')].find(x => x.textContent.trim() === '读取决定与执行关联' && !x.disabled)`);
    assert.equal(await click('读取决定与执行关联'), true);
    await waitFor(`!!document.querySelector('details[aria-label="决定版本 ${savedDecision.id}"]')`);
    const reopenedDecision = await page.evaluate(`document.querySelector('details[aria-label="决定版本 ${savedDecision.id}"]')?.textContent ?? ''`);
    assert.match(reopenedDecision, new RegExp(decisionTitle));
    assert.match(reopenedDecision, new RegExp(formalValuationId), 'the reopened frozen decision must retain the exact valuation version');
    if (planDueMode) {
      assert.match(reopenedDecision, /计划/);
      assert.doesNotMatch(reopenedDecision, /历史成交关联/);
      await page.evaluate(`document.querySelector('button[aria-label="打开提醒中心"]')?.click()`);
      await waitFor(`!!document.querySelector('button[aria-label="打开决定版本 ${savedDecision.id}"]')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="决定到期验证"]')?.textContent ?? ''`), /计划待核/);
      assert.equal(await page.evaluate(`(() => { const button=document.querySelector('button[aria-label="确认决定提醒 ${savedDecision.id}"]'); button?.click(); return !!button; })()`), true);
      await waitFor(`document.querySelector('[aria-label="决定到期验证"]')?.textContent.includes('已确认')`);
      assert.equal(await page.evaluate(`(() => { const button=document.querySelector('button[aria-label="打开决定版本 ${savedDecision.id}"]'); button?.click(); return !!button; })()`), true);
      await waitFor(`document.querySelector('details[aria-label="决定版本 ${savedDecision.id}"]')?.open`);
      await waitFor(`!![...document.querySelectorAll('details[aria-label="决定版本 ${savedDecision.id}"] button')].find(button => button.textContent.trim() === '以此计划开始复盘' && !button.disabled)`);
      assert.equal(await click('以此计划开始复盘'), true);
      await waitFor(`document.querySelector('[aria-label="冻结计划或决定进入复盘"]')?.textContent.includes(${JSON.stringify(savedDecision.id)})`);
      assert.doesNotMatch(await page.evaluate(`document.querySelector('[aria-label="投资复盘历史"]')?.textContent ?? ''`), /Synthetic AAPL unexecuted plan/, 'opening a review draft must not save a review');
      if (!planDueReviewMode) return;
      assert.equal(await click('引用此版本建立复盘草稿'), true);
      await waitFor(`!!document.querySelector('input[aria-label="引用投资决定 ${savedDecision.id}"]')?.checked`);
    }
    if (opportunityDecisionMode) {
      assert.match(reopenedDecision, new RegExp(opportunityObservationId), 'the reopened decision must retain the exact opportunity report');
      assert.match(reopenedDecision, /决定形成时的精确机会报告/);
      return;
    }
    let executionChoice;
    if (!planDueReviewMode) {
    assert.equal(await click('读取可关联规范成交'), true);
    await waitFor(`!!document.querySelector('input[aria-label^="选择规范成交 "]')`);
    executionChoice = await page.evaluate(`(() => {
      const checkbox = document.querySelector('input[aria-label^="选择规范成交 "]');
      return {id:checkbox?.getAttribute('aria-label')?.replace('选择规范成交 ', '') ?? '', text:checkbox?.closest('label')?.textContent ?? ''};
    })()`);
    assert.match(executionChoice.id, /^[0-9a-f]{32}$/);
    assert.match(executionChoice.text, sellMode ? /1 × 100 USD/ : /2 × 100 USD/);
    await page.evaluate(`document.querySelector('input[aria-label="选择规范成交 ${executionChoice.id}"]')?.click()`);
    await page.evaluate(`document.querySelector('input[aria-label="确认事后成交关联"]')?.click()`);
    assert.equal(await fillDecisionText('规范成交关联理由', 'Synthetic confirmed trade occurred before this recorded decision; retrospective link only'), true);
    assert.equal(await click('预览规范成交关联'), true);
    await waitFor(`!!document.querySelector('[aria-label="规范成交关联预览"]')`);
    const linkPreviewText = await page.evaluate(`document.querySelector('[aria-label="规范成交关联预览"]')?.textContent ?? ''`);
    assert.match(linkPreviewText, new RegExp(executionChoice.id));
    await page.evaluate(`document.querySelector('input[aria-label="确认规范成交关联"]')?.click()`);
    assert.equal(await click('确认保存成交关联'), true);
    await waitFor(`!!document.querySelector('details[aria-label="决定版本 ${savedDecision.id}"] details[aria-label^="执行关联 "]')`);
    const linkedDecision = await page.evaluate(`document.querySelector('details[aria-label="决定版本 ${savedDecision.id}"]')?.textContent ?? ''`);
    assert.match(linkedDecision, new RegExp(executionChoice.id));
    assert.match(linkedDecision, /事后关联，不证明成交前已有本版决定/);
    assert.equal(await click('读取复盘与收益来源'), true);
    await waitFor(`!!document.querySelector('textarea[aria-label="复盘标题"]')`);
    assert.equal(await fillDecisionText('复盘标题', 'Unsubmitted review draft'), true);
    assert.equal(await click('以此决定开始复盘'), true);
    await waitFor(`document.querySelector('[aria-label="冻结计划或决定进入复盘"]')?.textContent.includes(${JSON.stringify(savedDecision.id)})`);
    assert.equal(await page.evaluate(`document.querySelector('textarea[aria-label="复盘标题"]')?.value`), 'Unsubmitted review draft', 'the handoff must preserve a review draft until explicitly applied');
    assert.equal(await click('放弃当前未保存复盘草稿并引用此版本'), true);
    await waitFor(`!!document.querySelector('input[aria-label="引用投资决定 ${savedDecision.id}"]')?.checked`);
    assert.equal(await page.evaluate(`document.querySelector('textarea[aria-label="复盘标题"]')?.value`), '');
    }
    await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
    await waitFor(`document.querySelector('[aria-label="组合范围映射"]')?.open && !!document.querySelector('[aria-label="范围现金 ${account}"]')`);
    assert.equal(await fill('input[aria-label="组合范围名称"]', 'Synthetic review scope'), true);
    await page.evaluate(`document.querySelector('[aria-label="范围现金 ${account}"]')?.click()`);
    assert.equal(await fill('input[aria-label="组合范围核对理由"]', 'Exact synthetic account scope for a review with unknown quotation'), true);
    assert.equal(await click('预览所选组合范围'), true);
    await waitFor(`!!document.querySelector('[aria-label="组合范围确认预览"]')`);
    await page.evaluate(`document.querySelector('[aria-label="组合范围确认预览"] input[type=checkbox]')?.click()`);
    assert.equal(await click('确认保存组合范围'), true);
    await waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"]')?.value`);
    assert.equal(await fill('input[aria-label="收益期初 UTC 日期时间"]', '2026-09-01T00:00'), true);
    assert.equal(await click('读取范围收益来源'), true);
    await waitFor(`!!document.querySelector('input[aria-label="收益审阅说明"]')`);
    assert.equal(await fill('input[aria-label="收益审阅说明"]', 'Synthetic source is incomplete: no confirmed price; retain Unknown'), true);
    await page.evaluate(`document.querySelector('input[aria-label="确认收益口径"]')?.click()`);
    assert.equal(await click('预览范围收益'), true);
    await waitFor(`!!document.querySelector('[aria-label="预览范围收益"]')`);
    const returnPreview = await page.evaluate(`document.querySelector('[aria-label="预览范围收益"]')?.textContent ?? ''`);
    assert.match(returnPreview, /未知|未完整/, 'missing market evidence must remain explicitly incomplete');
    await page.evaluate(`document.querySelector('input[aria-label="确认冻结收益"]')?.click()`);
    assert.equal(await click('冻结范围收益'), true);
    await waitFor(`!![...document.querySelectorAll('[aria-label="范围收益分析"] summary')].find(x => x.textContent.startsWith('收益冻结 '))`);
    const frozenReturnId = await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].find(x => x.textContent.startsWith('收益冻结 '))?.textContent.replace('收益冻结 ', '').trim() ?? ''`);
    assert.match(frozenReturnId, /^[0-9a-f]{32}$/);
    await page.evaluate(`document.querySelector('button[aria-label="投资日志与会议"]')?.click()`);
    await waitFor(`!!document.querySelector('input[aria-label="引用投资决定 ${savedDecision.id}"]')?.checked`);
    assert.equal(await click('读取复盘与收益来源'), true);
    await waitFor(`!!document.querySelector('select[aria-label="复盘收益冻结"] option[value="${frozenReturnId}"]')`);
    assert.equal(await choose('select[aria-label="复盘收益冻结"]', frozenReturnId), true);
    for (const [label, value] of [
      ['复盘标题', planDueReviewMode ? 'Synthetic unexecuted plan review' : 'Synthetic valuation-backed decision review'],
      ['原判断与依据', 'Original frozen decision and exact valuation version'],
      ['结果与原判断对照', 'Quotation remains unknown; no performance conclusion is asserted'],
      ['纪律与风险检查', planDueReviewMode ? 'No execution is linked; due alert confirmation is not plan execution' : 'Retrospective execution link is not proof of a prior decision'],
      ['替代解释', 'Incomplete price evidence can explain an unknown return'],
      ['本次资料缺口', 'Missing independently confirmed AAPL quotation'],
      ['本版记录原因', 'Initial isolated review version'],
    ]) assert.equal(await fillDecisionText(label, value), true, label);
    assert.equal(await fill('input[aria-label="行动1内容"]', 'Obtain and review independent quotation evidence'), true);
    assert.equal(await click('预览人工复盘'), true);
    await waitFor(`!!document.querySelector('[aria-label="人工复盘预览"]')`);
    const reviewPreview = await page.evaluate(`document.querySelector('[aria-label="人工复盘预览"]')?.textContent ?? ''`);
    assert.match(reviewPreview, new RegExp(savedDecision.id));
    assert.match(reviewPreview, new RegExp(frozenReturnId));
    await page.evaluate(`document.querySelector('input[aria-label="确认人工复盘"]')?.click()`);
    assert.equal(await click('确认保存复盘版本'), true);
    const reviewTitle = planDueReviewMode ? 'Synthetic unexecuted plan review' : 'Synthetic valuation-backed decision review';
    await waitFor(`!![...document.querySelectorAll('[aria-label="投资复盘历史"] summary')].find(x => x.textContent.includes(${JSON.stringify(reviewTitle)}))`);
    const frozenReviewId = await page.evaluate(`[...document.querySelectorAll('details[aria-label^="复盘版本 "]')].find(x => x.textContent.includes(${JSON.stringify(reviewTitle)}))?.getAttribute('aria-label')?.replace('复盘版本 ', '') ?? ''`);
    assert.match(frozenReviewId, /^[0-9a-f]{32}$/);
    let savedSellPlanId = null;
    if (sellMode) {
      assert.equal(await page.evaluate(`(() => { const button=document.querySelector('button[aria-label="以成交 ${executionChoice.id} 建立卖后跟踪"]'); button?.click(); return !!button; })()`), true);
      await waitFor(`document.querySelector('[aria-label="卖出成交进入卖后跟踪"]')?.textContent.includes("${savedDecision.id}")`);
      await waitFor(`!![...document.querySelectorAll('[aria-label="卖出成交进入卖后跟踪"] button')].find(x=>x.textContent.trim()==='核对并应用此卖出成交'&&!x.disabled)`);
      assert.equal(await click('核对并应用此卖出成交'), true);
      if(sellNotificationMode)console.log('G17 sell handoff snapshot:',JSON.stringify(await page.evaluate(`({sell:document.querySelector('[aria-label="卖出后复盘跟踪"]')?.textContent?.slice(0,1800),decision:document.querySelector('select[aria-label="跟踪卖出决定"]')?.value,trade:document.querySelector('select[aria-label="跟踪规范卖出"]')?.value})`)));
      await waitFor(`document.querySelector('select[aria-label="跟踪卖出决定"]')?.value === "${savedDecision.id}" && document.querySelector('select[aria-label="跟踪规范卖出"]')?.value === "${executionChoice.id}"`);
      for (const [label, value] of [
        ['跟踪原卖出理由', 'Synthetic position control decision, reviewed with the exact sale'],
        ['跟踪当时可得信息', 'Frozen valuation and current confirmed execution are distinct'],
        ['卖出后的计划', 'Review after one, three, six and twelve calendar months'],
      ]) assert.equal(await fillDecisionText(label, value), true, label);
      assert.equal(await fill('input[aria-label="跟踪固定时差"]', '480'), true);
      assert.equal(await click('预览卖后计划'), true);
      await waitFor(`!!document.querySelector('[aria-label="卖后跟踪预览"]')`);
      const sellPreview = await page.evaluate(`document.querySelector('[aria-label="卖后跟踪预览"]')?.textContent ?? ''`);
      assert.match(sellPreview, new RegExp(savedDecision.id));
      assert.match(sellPreview, new RegExp(executionChoice.id));
      for (const month of [1, 3, 6, 12]) assert.ok(sellPreview.includes(`${month} 个月`));
      await page.evaluate(`document.querySelector('input[aria-label="确认卖后跟踪"]')?.click()`);
      if(journalSellDraftMode){
        assert.equal(await click('读取会议日历'),true);
        await waitFor(`!!document.querySelector('input[aria-label="会议计划名称"]') && !document.querySelector('input[aria-label="会议计划名称"]')?.closest('fieldset')?.disabled`);
        assert.equal(await fill('input[aria-label="会议计划名称"]','G04 independent unsaved meeting'),true);
      }
      assert.equal(await click('确认保存卖后跟踪'), true);
      await waitFor(`!!document.querySelector('details[aria-label^="卖后计划 "]')`);
      savedSellPlanId = await page.evaluate(`document.querySelector('details[aria-label^="卖后计划 "]')?.getAttribute('aria-label')?.replace('卖后计划 ', '') ?? ''`);
      assert.match(savedSellPlanId, /^[0-9a-f]{32}$/);
      const candidateText = await page.evaluate(`document.querySelector('[aria-label="卖后跟踪候选"]')?.textContent ?? ''`);
      for (const month of [1, 3, 6, 12]) assert.ok(candidateText.includes(`${month} 个月`));
    }
    if(journalSellDraftMode||sellReportMode){
      await (sellReportMode?runSellReportLifecycleProbe:runJournalSellDraftProbe)({page,waitFor,fill,click,planId:savedSellPlanId,decisionId:savedDecision.id,reviewId:frozenReviewId,restart:async({continueEditing,discardDraft})=>{
        const close=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});
        assert.equal(close.status,0,close.stderr);
        if(continueEditing){
          await waitFor(`!!document.querySelector('[aria-label="退出南枫智投"]')`);
          const dialog=await page.evaluate(`document.querySelector('[aria-label="退出南枫智投"]')?.textContent ?? ''`);
          assert.doesNotMatch(dialog,/返回核对回执|退出，稍后核对回执/,'unknown result cannot be discarded');
          assert.equal(await page.evaluate(`(()=>{const b=[...document.querySelectorAll('[aria-label="退出南枫智投"] button')].find(x=>x.textContent==='继续编辑');if(!b||b.disabled)return false;b.click();return true})()`),true);
          await waitFor(`!document.querySelector('[aria-label="退出南枫智投"]')`);return page;
        }
        if(discardDraft){
          await waitFor(`!!document.querySelector('[aria-label="退出南枫智投"]')`);
          const dialog=await page.evaluate(`document.querySelector('[aria-label="退出南枫智投"]')?.textContent??''`);
          assert.doesNotMatch(dialog,/返回核对回执|退出，稍后核对回执/,'known saved reports must be reconciled before ordinary draft discard');
          assert.equal(await page.evaluate(`(()=>{const b=[...document.querySelectorAll('[aria-label="退出南枫智投"] button')].find(x=>x.textContent==='丢弃草稿并退出');if(!b||b.disabled)return false;b.click();return true})()`),true);
        }
        await new Promise(resolve=>setTimeout(resolve,300));
        assert.equal(await page.evaluate(`!!document.querySelector('[aria-label="退出南枫智投"]')`).catch(()=>false),false,'saved journal forms must not create a phantom exit draft');
        await Promise.race([new Promise(resolve=>{if(child.exitCode!==null)resolve();else child.once('exit',resolve)}),new Promise((_,reject)=>setTimeout(()=>reject(Error('clean journal window did not close')),7000))]);
        page.close();page=null;child=null;
        const reopenPort=await freeLocalPort();
        child=spawn(exe,[],{cwd:dirname(exe),env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`},stdio:'ignore'});
        page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
        await openSettingsAfterMount();
        await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
        assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
        assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
        await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
        await openJournalAfterLogin();return page;
      }});return;
    }
    if (sellNotificationMode) {
      await runSellNotificationProbe({page,waitFor,fill,click,planId:savedSellPlanId,restart:async()=>{
        const close=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',`$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],{windowsHide:true,encoding:'utf8',timeout:15000});
        assert.equal(close.status,0,close.stderr);
        const exitDialog=await page.evaluate(`document.querySelector('[aria-label="退出南枫智投"]')?.textContent ?? ''`);
        if(exitDialog){
          console.log('G17 sell normal exit protection:',exitDialog);
          assert.doesNotMatch(exitDialog,/返回核对回执|退出，稍后核对回执/,'unknown saved facts must be reconciled before exit');
          assert.equal(await page.evaluate(`(()=>{const b=[...document.querySelectorAll('[aria-label="退出南枫智投"] button')].find(x=>x.textContent==='丢弃草稿并退出');if(!b||b.disabled)return false;b.click();return true})()`),true,'explicitly discard remaining isolated form draft through normal exit');
        }
        await Promise.race([new Promise(resolve=>child.once('exit',resolve)),new Promise((_,reject)=>setTimeout(()=>reject(Error('sell notification window did not close')),7000))]);
        page.close();page=null;child=null;
        const reopenPort=await freeLocalPort();
        child=spawn(exe,[],{cwd:dirname(exe),env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`},stdio:'ignore'});
        page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
        await openSettingsAfterMount();
        await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
        assert.equal(await fill('input[placeholder="name@example.com"]','compact-e2e@example.test'),true);
        assert.equal(await fill('input[placeholder="输入密码"]','SyntheticCompactPass-2026!'),true);
        await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
        await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="提醒中心"]')`);
        return page;
      }});
      return;
    }
    const closeReviewApp = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`], {windowsHide:true, encoding:'utf8', timeout:15000});
    assert.equal(closeReviewApp.status, 0, closeReviewApp.error?.message ?? closeReviewApp.stderr);
    await Promise.race([new Promise(resolve => child.once('exit', resolve)), new Promise((_, reject) => setTimeout(() => reject(new Error('native review window did not close')), 7000))]);
    page.close(); page = undefined;
    const reviewReopenPort = await freeLocalPort();
    child = spawn(exe, [], {cwd:dirname(exe), stdio:'ignore', env:{...process.env, APPDATA:join(root,'Roaming'), LOCALAPPDATA:join(root,'Local'), NANFENG_FOUNDATION_PROBE_ROOT:root, WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reviewReopenPort}`}});
    page = await connectPage((await waitForPage(reviewReopenPort, child)).webSocketDebuggerUrl);
    await openSettingsAfterMount();
    await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
    assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
    assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
    await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
    await openJournalAfterLogin();
    await waitFor(`!![...document.querySelectorAll('[aria-label="区间投资复盘"] button')].find(x => x.textContent.trim() === '读取复盘与收益来源' && !x.disabled)`);
    assert.equal(await click('读取复盘与收益来源'), true);
    await waitFor(`!!document.querySelector('details[aria-label="复盘版本 ${frozenReviewId}"]')`);
    const reopenedReview = await page.evaluate(`document.querySelector('details[aria-label="复盘版本 ${frozenReviewId}"]')?.textContent ?? ''`);
    assert.match(reopenedReview, new RegExp(savedDecision.id));
    assert.match(reopenedReview, new RegExp(frozenReturnId));
    assert.match(reopenedReview, /Missing independently confirmed AAPL quotation/);
    if (planDueReviewMode) {
      assert.equal(await fill('input[aria-label="更早收益冻结 ID"]', frozenReturnId), true);
      assert.equal(await click('按精确 ID 读取收益冻结'), true);
      await waitFor(`document.querySelector('details[aria-label="区间投资复盘"] > p[role="status"]')?.textContent.includes(${JSON.stringify(frozenReturnId)})`);
      assert.equal(await page.evaluate(`!!document.querySelector('select[aria-label="复盘收益冻结"] option[value="${frozenReturnId}"]')`), true);
      assert.match(reopenedReview, /No execution is linked/);
      assert.doesNotMatch(reopenedReview, /规范成交当前有效|历史成交关联/);
      assert.equal(await click('读取决定与执行关联'), true);
      await waitFor(`!!document.querySelector('details[aria-label="决定版本 ${savedDecision.id}"]')`);
      assert.doesNotMatch(await page.evaluate(`document.querySelector('details[aria-label="决定版本 ${savedDecision.id}"]')?.textContent ?? ''`), /历史成交关联/);
      return;
    }
    if (sellMode) {
      assert.equal(await click('读取卖后跟踪'), true);
      await waitFor(`!!document.querySelector('details[aria-label="卖后计划 ${savedSellPlanId}"]')`);
      const reopenedPlan = await page.evaluate(`document.querySelector('details[aria-label="卖后计划 ${savedSellPlanId}"]')?.textContent ?? ''`);
      assert.match(reopenedPlan, new RegExp(savedDecision.id));
      assert.match(reopenedPlan, new RegExp(executionChoice.id));
      for (const month of [1, 3, 6, 12]) assert.ok(reopenedPlan.includes(`${month} 个月`));
      return;
    }
    await page.evaluate(`document.querySelector('details[aria-label="月季投资会议"]')?.setAttribute('open', '')`);
    assert.equal(await click('读取会议日历'), true);
    await waitFor(`!!document.querySelector('input[aria-label="会议计划名称"]')`);
    assert.equal(await fill('input[aria-label="会议计划名称"]', 'Synthetic monthly review'), true);
    assert.equal(await click('读取会议组合范围'), true);
    await waitFor(`!!document.querySelector('select[aria-label="会议组合范围"] option:not([value=""])')`);
    const meetingScope = await page.evaluate(`document.querySelector('select[aria-label="会议组合范围"] option:not([value=""])')?.value ?? ''`);
    assert.match(meetingScope, /^[0-9a-f]{32}$/);
    assert.equal(await choose('select[aria-label="会议组合范围"]', meetingScope), true);
    assert.equal(await fill('input[aria-label="会议报告币种"]', 'USD'), true);
    assert.equal(await fill('input[aria-label="会议起始年月"]', '2026-08'), true);
    assert.equal(await fill('input[aria-label="会议固定时差"]', '0'), true);
    assert.equal(await fillDecisionText('会议计划说明', 'Synthetic August meeting; historical backfill is not a prior notification'), true);
    assert.equal(await click('预览会议日历计划'), true);
    await waitFor(`!!document.querySelector('[aria-label="会议记录预览"]')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="会议记录预览"]')?.textContent ?? ''`), /Synthetic monthly review/);
    await page.evaluate(`document.querySelector('input[aria-label="确认会议记录"]')?.click()`);
    assert.equal(await click('确认保存会议记录'), true);
    await waitFor(`!!document.querySelector('select[aria-label="查看会议日历"] option:not([value=""])')`);
    const meetingPlanId = await page.evaluate(`document.querySelector('select[aria-label="查看会议日历"] option:not([value=""])')?.value ?? ''`);
    assert.match(meetingPlanId, /^[0-9a-f]{32}$/);
    assert.equal(await choose('select[aria-label="查看会议日历"]', meetingPlanId), true);
    await waitFor(`!![...document.querySelectorAll('details[aria-label^="会议候选 "]')].find(x => x.textContent.includes('2026-08'))`);
    const augustCandidate = await page.evaluate(`[...document.querySelectorAll('details[aria-label^="会议候选 "]')].find(x => x.textContent.includes('2026-08'))?.textContent ?? ''`);
    assert.match(augustCandidate, /已到期，待本人归档/);
    assert.match(augustCandidate, /历史补列，未在当时通知/);
    if (process.env.NANFENG_NATIVE_G17_MEETING_ALERT_PROBE === '1') {
      await page.evaluate(`document.querySelector('button[aria-label="提醒中心"]')?.click()`);
      await waitFor(`document.querySelector('[aria-label="月季会议到期"]')?.textContent.includes('Synthetic monthly review')`);
      const key = await page.evaluate(`document.querySelector('[aria-label="月季会议到期"] button[aria-label^="确认会议提醒 "]')?.getAttribute('aria-label')?.replace('确认会议提醒 ', '') ?? ''`);
      assert.match(key, new RegExp(`^${meetingPlanId}:[0-9a-f]{32}$`));
      assert.match(await page.evaluate(`document.querySelector('[aria-label="月季会议到期"]')?.textContent ?? ''`), /未读/);
      assert.equal(await page.evaluate(`(() => { const button=document.querySelector(${JSON.stringify(`button[aria-label="确认会议提醒 ${key}"]`)}); button?.click(); return !!button; })()`), true);
      await waitFor(`document.querySelector('[aria-label="月季会议到期"] [role="alert"]')?.textContent.includes('处理结果尚未确定')`);
      assert.equal(await page.evaluate(`document.querySelector(${JSON.stringify(`button[aria-label="确认会议提醒 ${key}"]`)})?.disabled`), true);
      assert.equal(await page.evaluate(`document.querySelector('[aria-label="月季会议到期"] button[aria-label^="延后会议提醒 "]')?.disabled`), true);
      assert.equal(await page.evaluate(`(() => { const button=[...document.querySelectorAll('[aria-label="月季会议到期"] > button')].find(x=>x.textContent.trim()==='重新读取会议到期期间'); button?.click(); return !!button; })()`), true);
      await waitFor(`document.querySelector('[aria-label="月季会议到期"]')?.textContent.includes('已确认') && !document.querySelector('[aria-label="月季会议到期"] [role="alert"]')`);
      const handling = await page.evaluate(`document.querySelector('[aria-label="月季会议到期"]')?.textContent ?? ''`);
      assert.equal((handling.match(/已确认/g) ?? []).length, 1);
      const readHistory = async () => {
        await page.evaluate(`(() => {
          window.__g17MeetingHistory = {status:'pending'};
          (async () => {
            const invoke = window.__TAURI_INTERNALS__.invoke;
            const session = await invoke('identity_action', {request:{action:'boot'}});
            if (!session.profile || !session.access_id || session.error) throw Error('synthetic identity session unavailable');
            const result = await invoke('identity_action', {request:{action:'finance',key:session.profile.authority+'-'+session.profile.user_id,
              access_id:session.access_id,operation:{action:'meeting_alert_view'}}});
            if (result.error || !Array.isArray(result.finance?.meeting_alert_handling)) throw Error(result.error || 'meeting alert history missing');
            window.__g17MeetingHistory = {status:'ready',rows:result.finance.meeting_alert_handling};
          })().catch(error => { window.__g17MeetingHistory = {status:'error',message:String(error)}; });
        })()`);
        await waitFor(`window.__g17MeetingHistory?.status !== 'pending'`);
        const result = await page.evaluate(`window.__g17MeetingHistory`);
        assert.equal(result.status, 'ready', result.message);
        return result.rows.filter(row => `${row.plan_id}:${row.candidate_id}` === key);
      };
      const beforeRestart = await readHistory();
      assert.equal(beforeRestart.length, 1, 'one persisted handling must exist after the lost reply');
      assert.equal(beforeRestart[0].choice, 'acknowledge');
      assert.match(beforeRestart[0].owner, /.+/);
      const close = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`], {windowsHide:true, encoding:'utf8', timeout:15000});
      assert.equal(close.status, 0, close.error?.message ?? close.stderr);
      await Promise.race([new Promise(resolve => child.once('exit', resolve)), new Promise((_, reject) => setTimeout(() => reject(new Error('native meeting alert window did not close')), 7000))]);
      page.close(); page = undefined;
      const reopenPort = await freeLocalPort();
      child = spawn(exe, [], {cwd:dirname(exe), stdio:'ignore', env:{...process.env, APPDATA:join(root,'Roaming'), LOCALAPPDATA:join(root,'Local'), NANFENG_FOUNDATION_PROBE_ROOT:root, WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page = await connectPage((await waitForPage(reopenPort, child)).webSocketDebuggerUrl);
      await openSettingsAfterMount();
      assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
      assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
      await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
      await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="提醒中心"]')`);
      await page.evaluate(`document.querySelector('button[aria-label="提醒中心"]')?.click()`);
      await waitFor(`document.querySelector('[aria-label="月季会议到期"]')?.textContent.includes('Synthetic monthly review')`);
      const reopened = await page.evaluate(`document.querySelector('[aria-label="月季会议到期"]')?.textContent ?? ''`);
      assert.equal((reopened.match(/已确认/g) ?? []).length, 1, 'same-identity persisted handling must remain singular');
      assert.equal(await page.evaluate(`!!document.querySelector(${JSON.stringify(`button[aria-label="确认会议提醒 ${key}"]`)})`), false);
      const afterRestart = await readHistory();
      assert.deepEqual(afterRestart, beforeRestart, 'the exact handling fact must survive restart without a second write');
      return;
    }
    await page.evaluate(`[...document.querySelectorAll('details[aria-label^="会议候选 "]')].find(x => x.textContent.includes('2026-08'))?.setAttribute('open', '')`);
    await waitFor(`!![...document.querySelectorAll('details[aria-label^="会议候选 "]')].find(x => x.textContent.includes('2026-08'))?.querySelector('button:not([disabled])')`);
    assert.equal(await click('开始本期复盘流程'), true);
    await waitFor(`!!document.querySelector('[aria-label="会议连续复盘流程"]')`);
    assert.equal(await click('按本期范围核对收益来源'), true);
    await waitFor(`!!document.querySelector('[aria-label="会议连续复盘流程"] button')`);
    assert.equal(await click('读取范围收益来源'), true);
    await waitFor(`!!document.querySelector('[aria-label="会议连续复盘流程"] input[aria-label="收益审阅说明"]')`);
    assert.equal(await fill('input[aria-label="收益审阅说明"]', 'Historical August interval has no complete source-backed valuation'), true);
    await page.evaluate(`document.querySelector('[aria-label="会议连续复盘流程"] input[aria-label="确认收益口径"]')?.click()`);
    assert.equal(await click('预览范围收益'), true);
    await waitFor(`!!document.querySelector('[aria-label="会议连续复盘流程"] [aria-label="预览范围收益"]')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="会议连续复盘流程"] [aria-label="预览范围收益"]')?.textContent ?? ''`), /未完整|未知/);
    await page.evaluate(`document.querySelector('[aria-label="会议连续复盘流程"] input[aria-label="确认冻结收益"]')?.click()`);
    assert.equal(await click('冻结范围收益'), true);
    await waitFor(`!![...document.querySelectorAll('[aria-label="会议连续复盘流程"] summary')].find(x => x.textContent.startsWith('收益冻结 '))`);
    const meetingReturnId = await page.evaluate(`[...document.querySelectorAll('[aria-label="会议连续复盘流程"] summary')].find(x => x.textContent.startsWith('收益冻结 '))?.textContent.replace('收益冻结 ', '').trim() ?? ''`);
    assert.match(meetingReturnId, /^[0-9a-f]{32}$/);
    assert.equal(await click('继续填写本期复盘'), true);
    await waitFor(`!!document.querySelector('[aria-label="会议连续复盘流程"] textarea[aria-label="复盘标题"]')`);
    const fillMeetingText = async (label, value) => page.evaluate(`(() => {
      const input = document.querySelector(${JSON.stringify(`[aria-label="会议连续复盘流程"] textarea[aria-label="${label}"]`)});
      if (!input) return false;
      Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set.call(input, ${JSON.stringify(value)});
      input.dispatchEvent(new Event('input', { bubbles: true })); return true;
    })()`);
    const fillMeetingInput = async (label, value) => page.evaluate(`(() => {
      const input = document.querySelector(${JSON.stringify(`[aria-label="会议连续复盘流程"] input[aria-label="${label}"]`)});
      if (!input) return false;
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(input, ${JSON.stringify(value)});
      input.dispatchEvent(new Event('input', { bubbles: true })); return true;
    })()`);
    const clickMeeting = async label => page.evaluate(`(() => { const button = [...document.querySelectorAll('[aria-label="会议连续复盘流程"] button')].find(x => x.textContent.trim() === ${JSON.stringify(label)} && !x.disabled); button?.click(); return !!button; })()`);
    for (const [label, value] of [
      ['复盘标题', 'Synthetic August monthly review'],
      ['原判断与依据', 'No August decision existed; this is a later factual review'],
      ['结果与原判断对照', 'Period return remains incomplete and cannot prove performance'],
      ['纪律与风险检查', 'No retrospective trade is attributed to August'],
      ['替代解释', 'Source history begins after this meeting interval'],
      ['本次资料缺口', 'Missing August source-backed prices and cash history'],
      ['本版记录原因', 'Initial synthetic period review'],
    ]) assert.equal(await fillMeetingText(label, value), true, label);
    assert.equal(await fillMeetingInput('行动1内容', 'Record missing August source evidence before any conclusion'), true);
    assert.equal(await clickMeeting('预览人工复盘'), true);
    await waitFor(`!!document.querySelector('[aria-label="会议连续复盘流程"] [aria-label="人工复盘预览"]')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="会议连续复盘流程"] [aria-label="人工复盘预览"]')?.textContent ?? ''`), new RegExp(meetingReturnId));
    await page.evaluate(`document.querySelector('[aria-label="会议连续复盘流程"] input[aria-label="确认人工复盘"]')?.click()`);
    assert.equal(await clickMeeting('确认保存复盘版本'), true);
    await waitFor(`!!document.querySelector('input[aria-label="会议复盘ID"]')`);
    const meetingReviewId = await page.evaluate(`document.querySelector('input[aria-label="会议复盘ID"]')?.value ?? ''`);
    assert.match(meetingReviewId, /^[0-9a-f]{32}$/);
    assert.equal(await fillDecisionText('本人会议摘要', 'August meeting archive: incomplete return retained; no retroactive decision claim'), true);
    assert.equal(await click('预览本期会议归档'), true);
    await waitFor(`!!document.querySelector('[aria-label="会议记录预览"]')`);
    const meetingPreview = await page.evaluate(`document.querySelector('[aria-label="会议记录预览"]')?.textContent ?? ''`);
    assert.match(meetingPreview, new RegExp(meetingReviewId));
    assert.match(meetingPreview, new RegExp(meetingReturnId));
    await page.evaluate(`document.querySelector('input[aria-label="确认会议记录"]')?.click()`);
    assert.equal(await click('确认保存会议记录'), true);
    if(!journalMeetingDraftMode){
      await waitFor(`document.querySelector('details[aria-label="月季投资会议"] [role="alert"]')?.textContent.includes('写入结果未确定')`);
      assert.equal(await page.evaluate(`[...document.querySelectorAll('details[aria-label="月季投资会议"] button')].find(x => x.textContent.trim() === '读取会议日历')?.disabled`), true, 'the meeting must stay locked until the exact receipt is read');
      assert.equal(await click('按原令牌核对会议历史'), true);
    }
    await waitFor(`document.querySelector('details[aria-label="月季投资会议"]')?.textContent.includes('会议记录已保存') && !document.querySelector('details[aria-label="月季投资会议"] [role="alert"]')`);
    assert.equal(await page.evaluate(`[...document.querySelectorAll('details[aria-label^="会议归档 "]')].filter(x => x.textContent.includes('August meeting archive')).length`), 1, 'recovery must not publish a second meeting fact');
    await waitFor(`!![...document.querySelectorAll('details[aria-label^="会议归档 "]')].find(x => x.textContent.includes('August meeting archive'))`);
    const meetingArchiveId = await page.evaluate(`[...document.querySelectorAll('details[aria-label^="会议归档 "]')].find(x => x.textContent.includes('August meeting archive'))?.getAttribute('aria-label')?.replace('会议归档 ', '') ?? ''`);
    assert.match(meetingArchiveId, /^[0-9a-f]{32}$/);
    const originalMeeting=journalMeetingDraftMode?await page.evaluate(`document.querySelector('details[aria-label="会议归档 ${meetingArchiveId}"]')?.textContent ?? ''`):null;
    if(journalMeetingDraftMode){
      await waitFor(`!document.querySelector('[aria-label="本人会议摘要"]') && !document.querySelector('[aria-label="会议记录预览"]')`);
      assert.equal(await page.evaluate(`document.querySelector('input[aria-label="会议计划名称"]')?.value`),'');
    }
    const lifecycleEvidence=meetingLifecycleMode?await runMeetingLifecycleProbe({page,waitFor,fill,click,choose,planId:meetingPlanId,archiveId:meetingArchiveId,reviewId:meetingReviewId,returnId:meetingReturnId}):null;
    const closeMeetingApp = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`], {windowsHide:true, encoding:'utf8', timeout:15000});
    assert.equal(closeMeetingApp.status, 0, closeMeetingApp.error?.message ?? closeMeetingApp.stderr);
    await Promise.race([new Promise(resolve => child.once('exit', resolve)), new Promise((_, reject) => setTimeout(() => reject(new Error('native meeting window did not close')), 7000))]);
    page.close(); page = undefined;
    const meetingReopenPort = await freeLocalPort();
    child = spawn(exe, [], {cwd:dirname(exe), stdio:'ignore', env:{...process.env, APPDATA:join(root,'Roaming'), LOCALAPPDATA:join(root,'Local'), NANFENG_FOUNDATION_PROBE_ROOT:root, WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${meetingReopenPort}`}});
    page = await connectPage((await waitForPage(meetingReopenPort, child)).webSocketDebuggerUrl);
    await openSettingsAfterMount();
    await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
    assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
    assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
    await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
    await openJournalAfterLogin();
    await waitFor(`!!document.querySelector('details[aria-label="月季投资会议"]')`);
    await page.evaluate(`document.querySelector('details[aria-label="月季投资会议"]')?.setAttribute('open', '')`);
    assert.equal(await click('读取会议日历'), true);
    await waitFor(`!!document.querySelector('select[aria-label="查看会议日历"] option[value="${meetingPlanId}"]')`);
    assert.equal(await choose('select[aria-label="查看会议日历"]', meetingPlanId), true);
    await waitFor(`!!document.querySelector('details[aria-label="会议归档 ${meetingArchiveId}"]')`);
    const reopenedMeeting = await page.evaluate(`document.querySelector('details[aria-label="会议归档 ${meetingArchiveId}"]')?.textContent ?? ''`);
    assert.match(reopenedMeeting, new RegExp(meetingReviewId));
    assert.match(reopenedMeeting, new RegExp(meetingReturnId));
    assert.match(reopenedMeeting, /Missing August source-backed prices and cash history/);
    if(journalMeetingDraftMode){
      assert.equal(reopenedMeeting,originalMeeting,'normal meeting archive must retain the exact matching-period sources and body');
      assert.equal(await page.evaluate(`document.querySelector('input[aria-label="会议计划名称"]')?.value`),'');
      if(lifecycleEvidence){await verifyMeetingLifecycleReopened({page,waitFor,choose,evidence:lifecycleEvidence});return}
      console.log('G04 normal matching-period meeting draft lifecycle:',JSON.stringify({meetingPlanId,meetingReturnId,meetingReviewId,meetingArchiveId,record_chars:reopenedMeeting.length,clean_exit:true,exact_reopened:true,source_quality:'explicitly incomplete'}));return;
    }
    return;
    }
    await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
    await waitFor(`!!document.querySelector('select[aria-label="对账账户"]')`);
    assert.equal(await choose('select[aria-label="对账账户"]', account), true);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="文件导入与对账"] button')].find(x => x.textContent.includes('核对来源现金') && !x.disabled)?.click()`);
    await waitFor(`document.querySelector('[aria-label="文件导入与对账"]')?.innerText.includes('现金对账：')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="文件导入与对账"]')?.innerText ?? ''`), /现金对账：matched · 799 USD/);
    await page.evaluate(`document.querySelector('button[aria-label="首页"]')?.click()`);
    await waitFor(`document.querySelector('[aria-label="首页真实组合汇总"]')?.innerText.includes('账本范围估算总值：Unknown USD')`);
    await waitFor(`document.querySelector('[aria-label="首页真实待办"]')?.innerText.includes('0 项待处理')`);
    assert.doesNotMatch(await page.evaluate(`document.querySelector('[aria-label="首页真实待办"]')?.innerText ?? ''`), /来源未核对/,
      'all five real due sources should be readable for a new local identity');
    assert.match(await page.evaluate(`document.querySelector('[aria-label="首页真实组合汇总"]')?.innerText ?? ''`),
      /Synthetic source account · USD[\s\S]*现金（按交收时点推算） 799 USD[\s\S]*持仓估值 Unknown USD/);
    await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
    await waitFor(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText.includes('现金（按交收时点推算） 799')`);
    const portfolio = await page.evaluate(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText ?? ''`);
    assert.match(portfolio, /Synthetic source account · USD[\s\S]*现金（按交收时点推算） 799 · 成交口径持仓估算 Unknown/);
    assert.match(portfolio, /账本范围估算总值：Unknown USD/, 'missing price must not become a fabricated complete total');
    assert.equal(await page.evaluate(`!!document.querySelector('button[aria-label="核对Synthetic source account行情证据"]')`), true);
    await page.evaluate(`document.querySelector('button[aria-label="核对Synthetic source account行情证据"]')?.click()`);
    await waitFor(`document.querySelector('select[aria-label="终端账户"]')?.value === ${JSON.stringify(account)} && !!document.querySelector('[aria-label="统一账户与市场视图"]')`);
    assert.equal(await choose('select[aria-label="行情证券"]', listing), true);
    assert.match(await page.evaluate(`document.querySelector('select[aria-label="行情证券"] option:checked')?.textContent ?? ''`), /America\/New_York/);
    const marketNow = Date.now();
    const zoneParts = Intl.DateTimeFormat('en-US', {timeZone:'America/New_York', timeZoneName:'shortOffset', year:'numeric', month:'2-digit', day:'2-digit'}).formatToParts(new Date(marketNow));
    const zonePart = type => zoneParts.find(part => part.type === type).value;
    const marketDate = `${zonePart('year')}-${zonePart('month')}-${zonePart('day')}`;
    const offsetMatch = /^GMT([+-])(\d{1,2})(?::(\d{2}))?$/.exec(zonePart('timeZoneName'));
    assert.ok(offsetMatch, 'the synthetic listing timezone needs an explicit observed offset');
    const marketOffset = (offsetMatch[1] === '+' ? 1 : -1) * (Number(offsetMatch[2]) * 60 + Number(offsetMatch[3] ?? 0));
    const archiveMarket = async (kind, raw) => {
      await page.evaluate(`document.querySelector('[aria-label="统一账户与市场视图"] details')?.setAttribute('open', '')`);
      if (kind === 'session') await page.evaluate(`(() => { const input = [...document.querySelectorAll('[aria-label="统一账户与市场视图"] select')].find(x => x.closest('label')?.textContent.includes('覆盖程度')); input.value='complete'; input.dispatchEvent(new Event('change',{bubbles:true})); })()`);
      assert.equal(await fill('input[aria-label="行情来源名称"]', 'isolated-local-quote'), true);
      assert.equal(await page.evaluate(`(() => { const input = document.querySelector('input[aria-label="本地行情JSON"]'); const transfer = new DataTransfer(); transfer.items.add(new File([${JSON.stringify(JSON.stringify(raw))}], '${kind}.json', {type:'application/json'})); input.files = transfer.files; input.dispatchEvent(new Event('change', {bubbles:true})); return input.files.length === 1; })()`), true);
      await waitFor(`document.querySelector('input[aria-label="行情市场日期"]')?.value === ${JSON.stringify(marketDate)} && document.querySelector('input[aria-label="终端UTC偏移"]')?.value === ${JSON.stringify(String(marketOffset))} && document.querySelector('input[aria-label="行情覆盖起始"]')?.value === ${JSON.stringify(String(marketNow))} && document.querySelector('select[aria-label="文件类型"]')?.value === ${JSON.stringify(kind)}`);
      await page.evaluate(`document.querySelector('[aria-label="统一账户与市场视图"] input[type="checkbox"]:not(:checked)')?.click()`);
      await waitFor(`!![...document.querySelectorAll('[aria-label="统一账户与市场视图"] button')].find(x => x.textContent.includes('归档行情文件') && !x.disabled)`);
      const previousReceipt = await page.evaluate(`document.querySelector('[aria-label="统一账户与市场视图"] > p[role="status"]')?.innerText ?? ''`);
      assert.equal(await click('归档行情文件并保留原始证据'), true);
      await waitFor(`(() => { const receipt = document.querySelector('[aria-label="统一账户与市场视图"] > p[role="status"]')?.innerText ?? ''; return receipt.includes('已归档') && receipt !== ${JSON.stringify(previousReceipt)}; })()`);
      const receipt = await page.evaluate(`document.querySelector('[aria-label="统一账户与市场视图"] > p[role="status"]')?.innerText ?? ''`);
      assert.match(receipt, /可读取状态；金融账本未写入/);
    };
    await archiveMarket('quote', {kind:'quote', effective_ms:marketNow, price:'120', status:'derived_estimate', interval:'tick'});
    await archiveMarket('session', {kind:'session', effective_ms:marketNow, status:'trading'});
    await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
    await waitFor(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText.includes('现金（按交收时点推算） 799')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText ?? ''`), /账本范围估算总值：1039 USD/);
    await waitFor(`document.querySelector('[aria-label="组合范围映射"]')?.open && !!document.querySelector('[aria-label="范围现金 ${account}"]')`);
    assert.equal(await fill('input[aria-label="组合范围名称"]', 'Synthetic securities scope'), true);
    await page.evaluate(`document.querySelector('[aria-label="范围现金 ${account}"]')?.click()`);
    assert.equal(await fill('input[aria-label="组合范围核对理由"]', 'Synthetic account-only scope'), true);
    await waitFor(`!![...document.querySelectorAll('[aria-label="组合范围映射"] button')].find(x => x.textContent.includes('预览所选组合范围') && !x.disabled)`);
    assert.equal(await click('预览所选组合范围'), true);
    await waitFor(`!!document.querySelector('[aria-label="组合范围确认预览"]')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="组合范围确认预览"]')?.innerText ?? ''`), /Synthetic securities scope[\s\S]*现金账户/);
    await page.evaluate(`document.querySelector('[aria-label="组合范围确认预览"] input[type=checkbox]')?.click()`);
    assert.equal(await click('确认保存组合范围'), true);
    await waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"]')?.value && !![...document.querySelectorAll('[aria-label="范围收益分析"] button')].find(x => x.textContent.includes('读取范围收益来源') && !x.disabled)`);
    const savedScope = await page.evaluate(`document.querySelector('select[aria-label="已确认组合范围"]')?.value`);
    assert.equal(await page.evaluate(`document.querySelector('input[aria-label="收益期初 UTC 日期时间"]')?.type`), 'datetime-local');
    assert.equal(await fill('input[aria-label="收益期初 UTC 日期时间"]', '2026-09-01T00:00'), true);
    assert.equal(await click('读取范围收益来源'), true);
    await waitFor(`document.querySelector('[aria-label="范围收益分析"]')?.innerText.includes('需审阅')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="范围收益分析"]')?.innerText ?? ''`), /期初 1000，期末 1039 USD/,
      'the account-only scope must use the sourced AAPL estimate without inventing an official value');
    const close = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`], {windowsHide:true, encoding:'utf8', timeout:5000});
    assert.equal(close.status, 0, close.stderr);
    await Promise.race([new Promise(resolve => child.once('exit', resolve)), new Promise((_, reject) => setTimeout(() => reject(new Error('native window did not close')), 7000))]);
    page.close(); page = undefined;
    const reopenPort = await freeLocalPort();
    child = spawn(exe, [], {cwd:dirname(exe), stdio:'ignore', env:{...process.env, APPDATA:join(root,'Roaming'), LOCALAPPDATA:join(root,'Local'), NANFENG_FOUNDATION_PROBE_ROOT:root,
      ...(process.env.NANFENG_NATIVE_G15_FILE_RECEIPT_PROBE === '1' ? {NANFENG_NATIVE_G15_FILE_RECEIPT_FAULT:'1'} : {}),
      WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
    page = await connectPage((await waitForPage(reopenPort, child)).webSocketDebuggerUrl);
    await waitFor(`!!document.querySelector('button[aria-label="设置"]')`);
    await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
    await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
    assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
    assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
    await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
    await waitFor(`!!document.querySelector('.investment-workspace')`);
    await waitFor(`document.querySelector('[aria-label="首页真实组合汇总"]')?.innerText.includes('现金（按交收时点推算） 799 USD')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="首页真实组合汇总"]')?.innerText ?? ''`),
      /账本范围估算总值：1039 USD[\s\S]*Synthetic source account · USD[\s\S]*现金（按交收时点推算） 799 USD[\s\S]*持仓估值 240 USD/,
      'the reopened home must retain the later confirmed quotation and the same account cash');
    await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
    await waitFor(`document.querySelector('[aria-label="当前账本"]')?.innerText.includes('AAPL')`);
    const after = await page.evaluate(`document.querySelector('[aria-label="当前账本"]')?.innerText ?? ''`);
    assert.match(after, /AAPL\s+2\s+0/);
    await waitFor(`!![...document.querySelectorAll('select[aria-label="已保存来源"] option')].find(x => x.textContent.includes('synthetic-source.csv'))`);
    const savedFile = await page.evaluate(`[...document.querySelectorAll('select[aria-label="已保存来源"] option')].find(x => x.textContent.includes('synthetic-source.csv'))?.value`);
    assert.equal(await choose('select[aria-label="已保存来源"]', savedFile), true);
    // Selecting an archived source already reads its exact receipt asynchronously.
    await waitFor(`document.querySelector('[aria-label="文件导入与对账"]')?.innerText.includes('文件已确认：导入 1 条')`);
    await waitFor(`!!document.querySelector('[aria-label="本来源历史现金对账"]')`);
    await page.evaluate(`document.querySelector('[aria-label="本来源历史现金对账"]').open = true`);
    const recoveredCashHistory = await page.evaluate(`document.querySelector('[aria-label="本来源历史现金对账"]')?.innerText ?? ''`);
    assert.match(recoveredCashHistory, /历史[\s\S]*重新核对[\s\S]*matched · 799 USD/);
    assert.doesNotMatch(await page.evaluate(`document.querySelector('[aria-label="文件导入与对账"]')?.innerText ?? ''`), /现金对账：matched/, 'the reopened history must not impersonate a fresh current check');
    await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
    await waitFor(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText.includes('现金（按交收时点推算） 799')`);
    const reopenedPortfolio = await page.evaluate(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText ?? ''`);
    assert.match(reopenedPortfolio, /Synthetic source account · USD[\s\S]*现金（按交收时点推算） 799 · 成交口径持仓估算 240/);
    assert.match(reopenedPortfolio, /账本范围估算总值：1039 USD/);
    await waitFor(`document.querySelector('select[aria-label="已确认组合范围"]')?.value === ${JSON.stringify(savedScope)}`);
    assert.equal(await page.evaluate(`!![...document.querySelectorAll('[aria-label="范围收益分析"] button')].find(x => x.textContent.includes('读取范围收益来源') && !x.disabled)`), true,
      'the account-only scoped return path must survive native restart');
    if (process.env.NANFENG_NATIVE_SOURCE_SETTINGS_PROBE === '1' || process.env.NANFENG_NATIVE_G15_FILE_RECEIPT_PROBE === '1') {
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      await waitFor(`document.querySelector('[aria-label="数据源与账户状态"]')?.innerText.includes('已加载来源 1 份')`);
      const sources = await page.evaluate(`document.querySelector('[aria-label="数据源与账户状态"]')?.innerText ?? ''`);
      assert.match(sources, /synthetic-source\.csv[\s\S]*仅归档状态已知/);
      assert.match(sources, /实时券商连接尚未接通/);
      if (process.env.NANFENG_NATIVE_G15_FILE_RECEIPT_PROBE === '1') {
        writeFileSync(join(root, 'g15-file-receipt-fault.once'), 'omit the next file receipt field');
        assert.equal(await click('核对确认回执'), true);
        await waitFor(`document.querySelector('[aria-label="数据源与账户状态"]')?.innerText.includes('确认状态读取失败；可重试')`);
        const uncertain = await page.evaluate(`document.querySelector('[aria-label="数据源与账户状态"]')?.innerText ?? ''`);
        assert.doesNotMatch(uncertain, /仅归档 · 尚无确认回执|已确认 · 导入/);
        assert.equal(existsSync(join(root, 'g15-file-receipt-fault.once')), false, 'the isolated fault marker must be consumed once');
        assert.equal(await click('核对确认回执'), true);
        await waitFor(`document.querySelector('[aria-label="数据源与账户状态"]')?.innerText.includes('已确认 · 导入 1 条')`);
        const closeAfterFault = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
          `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],
          {windowsHide:true, encoding:'utf8', timeout:5000});
        assert.equal(closeAfterFault.status, 0, closeAfterFault.stderr);
        await Promise.race([new Promise(resolve => child.once('exit', resolve)),
          new Promise((_, reject) => setTimeout(() => reject(new Error('native source settings window did not close')), 7000))]);
        page.close(); page = undefined;
        const afterFaultPort = await freeLocalPort();
        child = spawn(exe, [], {cwd:dirname(exe), stdio:'ignore', env:{...process.env,
          APPDATA:join(root,'Roaming'), LOCALAPPDATA:join(root,'Local'), NANFENG_FOUNDATION_PROBE_ROOT:root,
          WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${afterFaultPort}`}});
        page = await connectPage((await waitForPage(afterFaultPort, child)).webSocketDebuggerUrl);
        await waitFor(`!!document.querySelector('button[aria-label="设置"]')`);
        await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
        await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
        assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
        assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
        await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
        await waitFor(`!!document.querySelector('.investment-workspace')`);
        let settingsReady = false;
        for (let attempt = 0; attempt < 3 && !settingsReady; attempt++) {
          await waitFor(`!!document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="设置"]')`);
          await page.evaluate(`document.querySelector('.investment-workspace:not(.is-guest) button[aria-label="设置"]')?.click()`);
          for (let settle = 0; settle < 20; settle++) {
            settingsReady = await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.getAttribute('aria-current') === 'page' && document.querySelector('[aria-label="数据源与账户状态"]')?.innerText.includes('已加载来源 1 份')`);
            if (settingsReady) break;
            await new Promise(resolve => setTimeout(resolve, 100));
          }
        }
        assert.equal(settingsReady, true, 'reopened signed-in settings must show the exact source directory');
      }
      assert.equal(await click('核对确认回执'), true);
      await waitFor(`document.querySelector('[aria-label="数据源与账户状态"]')?.innerText.includes('已确认 · 导入 1 条')`);
      assert.equal(await click('打开此来源并核对'), true);
      await waitFor(`document.querySelector('button[aria-label="投资终端"]')?.getAttribute('aria-current') === 'page'`);
      assert.equal(await page.evaluate(`document.querySelector('select[aria-label="已保存来源"]')?.value`), savedFile);
      return;
    }
    if (process.env.NANFENG_NATIVE_BACKUP_PROBE === '1' || process.env.NANFENG_NATIVE_BACKUP_MATERIALS_PROBE === '1') {
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      await waitFor(`!!document.querySelector('[aria-label="当前身份加密备份"]')`);
      assert.equal(await click('创建加密备份'), true);
      await waitFor(`document.querySelector('[aria-label="当前身份加密备份"] [role="status"]')?.textContent.includes('已生成加密备份包及恢复材料')`);
      const packagePath = await page.evaluate(`document.querySelector('[aria-label="当前身份加密备份"] .vault-location')?.textContent ?? ''`);
      assert.ok(resolve(packagePath).startsWith(resolve(root) + '\\'), 'synthetic backup must remain inside its isolated test root');
      const material = await page.evaluate(`document.querySelector('input[aria-label="恢复材料"]')?.value ?? ''`);
      assert.ok(material.length > 20 && existsSync(packagePath), 'a usable backup needs both package and recovery material');
      if (process.env.NANFENG_NATIVE_BACKUP_MATERIALS_PROBE === '1') {
        await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
        await waitFor(`document.querySelector('button[aria-label="组合"]')?.getAttribute('aria-current') === 'page'`);
        await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
        await waitFor(`!!document.querySelector('[aria-label="当前身份加密备份"]')`);
        assert.equal(await page.evaluate(`!!document.querySelector('input[aria-label="恢复材料"]')`), false,
          'leaving settings must drop the previously revealed material from the panel');
        await waitFor(`document.querySelector('button[aria-label="锁定当前资料库"]')?.disabled === false`);
        assert.equal(await click('查找待取恢复材料'), true);
        await waitFor(`!!document.querySelector('[aria-label="待取恢复材料备份"]')`);
        const foundPath = await page.evaluate(`document.querySelector('[aria-label="待取恢复材料备份"] .vault-location')?.textContent ?? ''`);
        assert.equal(foundPath, packagePath, 'lookup must identify the original encrypted package');
        assert.equal(await click('取出这份备份的恢复材料'), true);
        await waitFor(`!!document.querySelector('input[aria-label="恢复材料"]')?.value`);
        assert.equal(await page.evaluate(`document.querySelector('input[aria-label="恢复材料"]')?.value ?? ''`), material,
          'the original in-memory recovery material must be returned');
      }
      const encodedPackage = readFileSync(packagePath).toString('base64');
      assert.equal(await page.evaluate(`(() => { const input = document.querySelector('input[aria-label="选择已有加密备份"]');
        const bytes = Uint8Array.from(atob(${JSON.stringify(encodedPackage)}), x => x.charCodeAt(0));
        const transfer = new DataTransfer(); transfer.items.add(new File([bytes], ${JSON.stringify(basename(packagePath))}, {type:'application/octet-stream'}));
        input.files = transfer.files; input.dispatchEvent(new Event('change', {bubbles:true})); return input.files.length === 1; })()`), true);
      assert.equal(await fill('input[aria-label="单独保管的恢复码"]', material), true);
      await waitFor(`!![...document.querySelectorAll('[aria-label="从已有备份恢复并审阅"] button, .ledger-shell button')].find(x => x.textContent.trim() === '验证备份并预览' && !x.disabled)`);
      assert.equal(await click('验证备份并预览'), true);
      await waitFor(`!!document.querySelector('[aria-label="恢复确认预览"]')`);
      const preview = await page.evaluate(`document.querySelector('[aria-label="恢复确认预览"]')?.innerText ?? ''`);
      assert.match(preview, /Synthetic source account[\s\S]*1 条交易/);
      await page.evaluate(`document.querySelector('[aria-label="恢复确认预览"] input[type="checkbox"]')?.click()`);
      assert.equal(await click('确认恢复并打开只读工作区'), true);
      await waitFor(`document.querySelector('[aria-label="本地资料库状态"]')?.innerText.includes('已打开 · 只读恢复工作区')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="本地资料库状态"]')?.innerText ?? ''`), /Synthetic|已打开 · 只读恢复工作区/);
      await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
      await waitFor(`!![...document.querySelectorAll('select[aria-label="当前账户"] option')].find(x => x.textContent.includes('Synthetic source account'))`);
      const recoveredAccount = await page.evaluate(`[...document.querySelectorAll('select[aria-label="当前账户"] option')].find(x => x.textContent.includes('Synthetic source account'))?.value`);
      assert.equal(await choose('select[aria-label="当前账户"]', recoveredAccount), true);
      await waitFor(`document.querySelector('[aria-label="当前账本"]')?.innerText.includes('AAPL')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="当前账本"]')?.innerText ?? ''`), /AAPL\s+2/);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      assert.equal(await click('返回当前账本'), true);
      await waitFor(`document.querySelector('[aria-label="本地资料库状态"]')?.innerText.includes('已打开 · 可写')`);
      await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
      await waitFor(`!![...document.querySelectorAll('select[aria-label="当前账户"] option')].find(x => x.textContent.includes('Synthetic source account'))`);
      const restoredCurrentAccount = await page.evaluate(`[...document.querySelectorAll('select[aria-label="当前账户"] option')].find(x => x.textContent.includes('Synthetic source account'))?.value`);
      assert.equal(await choose('select[aria-label="当前账户"]', restoredCurrentAccount), true);
      await waitFor(`document.querySelector('[aria-label="当前账本"]')?.innerText.includes('AAPL')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="当前账本"]')?.innerText ?? ''`), /AAPL\s+2/);
      return;
    }
    await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
    assert.equal(await click('新建账户'), true);
    await waitFor(`!!document.querySelector('select[aria-label="账户原币"]')`);
    assert.equal(await fillLedger('账户名称', 'Synthetic HKD cash'), true);
    assert.equal(await choose('select[aria-label="账户原币"]', 'HKD'), true);
    assert.equal(await fillLedger('明确期初现金', '100'), true);
    assert.equal(await fillLedger('期初时点', '2026-09-01T00:00'), true);
    assert.equal(await fillLedger('来源依据', 'Isolated cross-currency cash fixture'), true);
    await page.evaluate(`document.querySelector('.ledger-form')?.closest('form')?.requestSubmit()`);
    await waitFor(`!!document.querySelector('.ledger-preview')`);
    await page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]')?.click()`);
    await page.evaluate(`[...document.querySelectorAll('.ledger-preview button')].find(x => x.textContent.includes('确认写入') && !x.disabled)?.click()`);
    await waitFor(`document.querySelector('select[aria-label="当前账户"]')?.innerText.includes('Synthetic HKD cash · HKD')`);
    await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
    await waitFor(`document.querySelector('select[aria-label="已确认组合范围"]')?.value === ${JSON.stringify(savedScope)}`);
    assert.equal(await choose('select[aria-label="已确认组合范围"]', ''), true);
    await waitFor(`document.querySelector('select[aria-label="已确认组合范围"]')?.value === '' && document.querySelector('[aria-label="当前跨币汇总"]')?.innerText.includes('Synthetic HKD cash · HKD')`);
    const noFx = await page.evaluate(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText ?? ''`);
    assert.match(noFx, /账本范围估算总值：Unknown USD/);
    assert.match(noFx, /Synthetic HKD cash · HKD[\s\S]*现金（按交收时点推算） 100/);
    const fxNow = Date.now();
    const fxRaw = JSON.stringify({base:'HKD',quote:'USD',rate:'0.125',effective_ms:fxNow,source:'isolated declared FX file',status:'official',timezone:'Etc/UTC',offset:0,market_date:new Date(fxNow).toISOString().slice(0,10),session:'trading'});
    assert.equal(await page.evaluate(`(() => { const input=document.querySelector('input[aria-label="本地FX文件"]'); const transfer=new DataTransfer(); transfer.items.add(new File([${JSON.stringify(fxRaw)}],'isolated-fx.json',{type:'application/json'})); input.files=transfer.files; input.dispatchEvent(new Event('change',{bubbles:true})); return input.files.length===1; })()`), true);
    assert.equal(await fill('input[aria-label="FX归档理由"]', 'Synthetic direct HKD to USD proof'), true);
    await page.evaluate(`[...document.querySelectorAll('label')].find(x => x.textContent.includes('确认具有本地存储和展示该FX文件的权限'))?.querySelector('input')?.click()`);
    await waitFor(`!![...document.querySelectorAll('button')].find(x => x.textContent.includes('明确归档FX原始证据') && !x.disabled)`);
    assert.equal(await click('明确归档FX原始证据'), true);
    await waitFor(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText.includes('账本范围估算总值：1051.5 USD')`);
    const withFx = await page.evaluate(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText ?? ''`);
    assert.match(withFx, /Synthetic HKD cash · HKD[\s\S]*现金换算：12\.5 USD/);
    assert.match(withFx, /来源观测 [0-9a-f]{32} · 上下文 [0-9a-f]{32}/);
    const fxSource = await page.evaluate(`document.querySelector('[aria-label="本次换算的FX原始来源"]')?.textContent ?? ''`);
    assert.match(fxSource, /HKD→USD · 汇率 0\.125 · isolated declared FX file/);
    assert.match(fxSource, /原始文件 SHA-256 [0-9a-f]{64} · 本地授权 已声明 · 归档理由 Synthetic direct HKD to USD proof/);
    assert.match(fxSource, /不代表外部机构已核验/);
    const fxClose = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`], {windowsHide:true, encoding:'utf8', timeout:5000});
    assert.equal(fxClose.status, 0, fxClose.stderr);
    await Promise.race([new Promise(resolve => child.once('exit', resolve)), new Promise((_, reject) => setTimeout(() => reject(new Error('cross-currency native window did not close')), 7000))]);
    page.close(); page = undefined;
    const fxReopenPort = await freeLocalPort();
    child = spawn(exe, [], {cwd:dirname(exe), stdio:'ignore', env:{...process.env, APPDATA:join(root,'Roaming'), LOCALAPPDATA:join(root,'Local'), NANFENG_FOUNDATION_PROBE_ROOT:root, WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${fxReopenPort}`}});
    page = await connectPage((await waitForPage(fxReopenPort, child)).webSocketDebuggerUrl);
    await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
    await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
    assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
    assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
    await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
    await waitFor(`!!document.querySelector('.investment-workspace')`);
    await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
    await waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"]')`);
    assert.equal(await choose('select[aria-label="已确认组合范围"]', ''), true);
    await waitFor(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText.includes('账本范围估算总值：1051.5 USD')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText ?? ''`), /Synthetic HKD cash · HKD[\s\S]*来源观测 [0-9a-f]{32} · 上下文 [0-9a-f]{32}/);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="本次换算的FX原始来源"]')?.textContent ?? ''`), /原始文件 SHA-256 [0-9a-f]{64} · 本地授权 已声明/);
    await page.evaluate(`document.querySelector('button[aria-label="基金中心"]')?.click()`);
    await waitFor(`!!document.querySelector('[aria-label="基金平台资料与只读对账"] select[aria-label="本地基金账户"]')`);
    assert.equal(await fill('input[aria-label="基金账户本地别名"]', 'Synthetic fund account'), true);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="基金平台资料与只读对账"] label')].find(x => x.textContent.includes('启用本地文件导入及本人手工抄录权限'))?.querySelector('input')?.click()`);
    assert.equal(await fill('input[aria-label="基金配置理由"]', 'Isolated fund statement transcription'), true);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="基金平台资料与只读对账"] label')].find(x => x.textContent.includes('明确追加本地配置版本'))?.querySelector('input')?.click()`);
    assert.equal(await click('确认保存基金平台配置'), true);
    await waitFor(`document.querySelector('select[aria-label="本地基金账户"]')?.value !== 'new' && !document.querySelector('[aria-label="手工抄录基金对账单"]')?.textContent.includes('当前账户未启用手工抄录')`);
    await page.evaluate(`document.querySelector('[aria-label="手工抄录基金对账单"] summary')?.click()`);
    const fundDay = new Date(Date.now()-86_400_000).toISOString().slice(0,10);
    for (const [label,value] of [['抄录基金标识','SYN001'],['抄录基金份额','10'],['抄录基金净值','2'],['抄录份额截止',fundDay],['抄录净值日期',fundDay],['抄录披露日期',fundDay],['抄录原件来源','Isolated statement page 2']]) {
      assert.equal(await fill(`input[aria-label="${label}"]`, value), true);
    }
    assert.equal(await choose('select[aria-label="抄录净值状态"]','confirmed'), true);
    await page.evaluate(`document.querySelectorAll('[aria-label="手工抄录基金对账单"] input[type="checkbox"]').forEach(x=>x.click())`);
    assert.equal(await click('归档并预览手工抄录'), true);
    await waitFor(`!!document.querySelector('[aria-label="基金声明确认预览"]')`);
    const fundPreview = await page.evaluate(`document.querySelector('[aria-label="基金声明确认预览"]')?.textContent ?? ''`);
    assert.match(fundPreview, /本人抄录，原对账单未归档/);
    assert.match(fundPreview, /SYN001 · CNY/);
    await page.evaluate(`document.querySelector('[aria-label="基金声明确认预览"] input[type="checkbox"]')?.click()`);
    assert.equal(await click('明确确认基金声明'), true);
    await waitFor(`document.querySelector('[aria-label="基金平台资料与只读对账"]')?.textContent.includes('声明已确认并保存当时对账收据')`);
    assert.equal(await click('读取基金平台与资料历史'), true);
    await waitFor(`document.querySelector('[aria-label="基金资料 "]') || [...document.querySelectorAll('[aria-label^="基金资料 "]')].some(x=>x.textContent.includes('已确认'))`);
    assert.match(await page.evaluate(`[...document.querySelectorAll('[aria-label^="基金资料 "]')].map(x=>x.textContent).join(' ')`), /本人抄录，原对账单未归档/);
    await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
    await waitFor(`!!document.querySelector('[aria-label="组合范围映射"]')`);
    await page.evaluate(`document.querySelector('[aria-label="组合范围映射"]')?.setAttribute('open', '')`);
    assert.equal(await click('读取全部可选账户与持仓'), true);
    await waitFor(`!!document.querySelector('input[aria-label^="范围基金 "]:not(:disabled)')`);
    const fundGroup = await page.evaluate(`document.querySelector('input[aria-label^="范围基金 "]:not(:disabled)')?.getAttribute('aria-label')`);
    assert.ok(fundGroup);
    await page.evaluate(`document.querySelector(${JSON.stringify(`input[aria-label="${fundGroup}"]`)})?.click()`);
    assert.equal(await fill('input[aria-label="组合范围名称"]', 'Synthetic fund scope'), true);
    assert.equal(await fill('input[aria-label="组合范围核对理由"]', 'Isolated manual statement, no opening position'), true);
    assert.equal(await click('预览所选组合范围'), true);
    await waitFor(`!!document.querySelector('[aria-label="组合范围确认预览"]')`);
    await page.evaluate(`document.querySelector('[aria-label="组合范围确认预览"] input[type=checkbox]')?.click()`);
    assert.equal(await click('确认保存组合范围'), true);
    await waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"]')?.value`);
    const fundScope = await page.evaluate(`document.querySelector('select[aria-label="已确认组合范围"]')?.value`);
    assert.equal(await click('读取跨币汇总'), true);
    await waitFor(`document.querySelector('[aria-label="当前跨币汇总"]')?.textContent.includes('SYN001')`);
    const fundRows = await page.evaluate(`document.querySelector('[aria-label="组合基金分项"]')?.textContent ?? ''`);
    assert.match(fundRows, /Synthetic fund account · SYN001/);
    assert.match(fundRows, /确认份额 Unknown/);
    assert.match(fundRows, /缺少独立确认的交易或期初持仓/);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="当前跨币汇总"]')?.textContent ?? ''`), /账本范围估算总值：Unknown/);
    await page.evaluate(`document.querySelector('button[aria-label="基金中心"]')?.click()`);
    await waitFor(`!!document.querySelector('[aria-label="基金期初持仓登记"]')`);
    await page.evaluate(`document.querySelector('[aria-label="基金期初持仓登记"]')?.setAttribute('open', '')`);
    assert.equal(await click('读取可登记的基金声明与期初历史'), true);
    await waitFor(`!![...document.querySelectorAll('select[aria-label="基金期初来源"] option')].find(x=>x.textContent.includes('SYN001'))`);
    const openingSource = await page.evaluate(`[...document.querySelectorAll('select[aria-label="基金期初来源"] option')].find(x=>x.textContent.includes('SYN001'))?.value`);
    assert.equal(await choose('select[aria-label="基金期初来源"]', openingSource), true);
    assert.equal(await fill('input[aria-label="基金期初账面成本"]', '18'), true);
    assert.equal(await fill('input[aria-label="基金期初成本依据"]', 'Isolated statement book cost 18'), true);
    assert.equal(await click('预览基金期初持仓'), true);
    await waitFor(`!!document.querySelector('[aria-label="基金期初候选预览"]')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="基金期初候选预览"]')?.textContent ?? ''`), /份额 10 · 账面成本 18 CNY/);
    await page.evaluate(`document.querySelector('[aria-label="基金期初候选预览"] input[type=checkbox]')?.click()`);
    assert.equal(await click('保存期初候选并继续核对'), true);
    await waitFor(`!!document.querySelector('[aria-label="待核对基金期初"]')`);
    assert.equal(await click('生成并预览本人期初核对'), true);
    await waitFor(`!!document.querySelector('[aria-label="基金期初确认预览"]')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="基金期初确认预览"]')?.textContent ?? ''`), /10 份 · 成本 18/);
    await page.evaluate(`document.querySelector('[aria-label="基金期初确认预览"] input[type=checkbox]')?.click()`);
    assert.equal(await click('明确保存期初持仓'), true);
    await waitFor(`document.querySelector('[aria-label="基金期初持仓登记"]')?.textContent.includes('本人期初持仓已确认并保存')`);
    await waitFor(`!![...document.querySelectorAll('button')].find(x=>x.textContent.trim()==='预览期初成本更正'&&!x.disabled)`);
    assert.equal(await fill('input[aria-label="基金期初账面成本"]', '16'), true);
    assert.equal(await fill('input[aria-label="基金期初成本依据"]', 'Corrected isolated statement book cost 16'), true);
    assert.equal(await click('预览期初成本更正'), true);
    await waitFor(`document.querySelector('[aria-label="基金期初候选预览"]')?.textContent.includes('更正已确认候选')`);
    await page.evaluate(`document.querySelector('[aria-label="基金期初候选预览"] input[type=checkbox]')?.click()`);
    assert.equal(await click('保存期初候选并继续核对'), true);
    await waitFor(`!!document.querySelector('[aria-label="待核对基金期初"]')`);
    assert.equal(await click('生成并预览本人期初核对'), true);
    await waitFor(`document.querySelector('[aria-label="基金期初确认预览"]')?.textContent.includes('10 份 · 成本 16')`);
    await page.evaluate(`document.querySelector('[aria-label="基金期初确认预览"] input[type=checkbox]')?.click()`);
    assert.equal(await click('明确保存期初持仓'), true);
    await waitFor(`document.querySelector('[aria-label="基金期初持仓登记"]')?.textContent.includes('本人期初持仓已确认并保存')`);
    await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
    await waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"]')`);
    assert.equal(await choose('select[aria-label="已确认组合范围"]', fundScope), true);
    await waitFor(`!document.querySelector('input[aria-label="报告币"]')?.disabled`);
    assert.equal(await fill('input[aria-label="报告币"]', 'CNY'), true);
    await waitFor(`!![...document.querySelectorAll('button')].find(x=>x.textContent.trim()==='读取跨币汇总'&&!x.disabled)`);
    assert.equal(await click('读取跨币汇总'), true);
    await waitFor(`document.querySelector('[aria-label="当前跨币汇总"]')?.textContent.includes('账本范围估算总值：20 CNY')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="组合基金分项"]')?.textContent ?? ''`), /确认份额 10 × 有效净值 2 = 20 CNY/);
    const fundClose = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`], {windowsHide:true, encoding:'utf8', timeout:5000});
    assert.equal(fundClose.status, 0, fundClose.stderr);
    await Promise.race([new Promise(resolve => child.once('exit', resolve)), new Promise((_, reject) => setTimeout(() => reject(new Error('fund scope native window did not close')), 7000))]);
    page.close(); page = undefined;
    const fundReopenPort = await freeLocalPort();
    child = spawn(exe, [], {cwd:dirname(exe), stdio:'ignore', env:{...process.env, APPDATA:join(root,'Roaming'), LOCALAPPDATA:join(root,'Local'), NANFENG_FOUNDATION_PROBE_ROOT:root, WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${fundReopenPort}`}});
    page = await connectPage((await waitForPage(fundReopenPort, child)).webSocketDebuggerUrl);
    await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
    await waitFor(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
    assert.equal(await fill('input[placeholder="name@example.com"]', 'compact-e2e@example.test'), true);
    assert.equal(await fill('input[placeholder="输入密码"]', 'SyntheticCompactPass-2026!'), true);
    await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
    await waitFor(`!!document.querySelector('.investment-workspace')`);
    await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
    await waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"]')`);
    assert.equal(await choose('select[aria-label="已确认组合范围"]', fundScope), true);
    await waitFor(`!document.querySelector('input[aria-label="报告币"]')?.disabled`);
    assert.equal(await fill('input[aria-label="报告币"]', 'CNY'), true);
    await waitFor(`!![...document.querySelectorAll('button')].find(x=>x.textContent.trim()==='读取跨币汇总'&&!x.disabled)`);
    assert.equal(await click('读取跨币汇总'), true);
    await waitFor(`document.querySelector('[aria-label="当前跨币汇总"]')?.textContent.includes('账本范围估算总值：20 CNY')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="组合基金分项"]')?.textContent ?? ''`), /确认份额 10 × 有效净值 2 = 20 CNY/);
  } finally {
    if (priorIdentityPort === undefined) delete process.env.NANFENG_IDENTITY_PROBE_PORT;
    else process.env.NANFENG_IDENTITY_PROBE_PORT = priorIdentityPort;
    if (priorMeetingDrop === undefined) delete process.env.NANFENG_NATIVE_DROP_MEETING_ARCHIVE_RECEIPT;
    else process.env.NANFENG_NATIVE_DROP_MEETING_ARCHIVE_RECEIPT = priorMeetingDrop;
    if (priorG17MeetingDrop === undefined) delete process.env.NANFENG_NATIVE_G17_MEETING_ALERT_RECEIPT_FAULT;
    else process.env.NANFENG_NATIVE_G17_MEETING_ALERT_RECEIPT_FAULT = priorG17MeetingDrop;
    page?.close();
    if (child && child.exitCode === null && child.signalCode === null) {
      const closed = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
        `$p=Get-Process -Id ${child.pid} -ErrorAction SilentlyContinue; if($p){$null=$p.CloseMainWindow()}`],
        { windowsHide: true, encoding: 'utf8', timeout: 5000 });
      if (closed.status !== 0) console.warn(`Synthetic compact app close failed: ${closed.stderr.trim()}`);
      await Promise.race([new Promise(resolve => child.once('exit', resolve)), new Promise(resolve => setTimeout(resolve, 5000))]);
      if (child.exitCode === null && child.signalCode === null) child.kill();
    }
    removeSyntheticKeys(syntheticVaultKeyIds(root));
    try { rmSync(root, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 }); }
    catch { console.warn(`Synthetic compact UI root retained because Windows denied cleanup: ${root}`); }
  }
});

test('native UI reopens synthetic research evidence, trade, deposit and scoped return', async t => {
  if (process.env.NANFENG_NATIVE_UI_SHELL_PROBE === '1') return t.skip('separate UI shell probe');
  if (process.env.NANFENG_NATIVE_PLAN_DUE_REVIEW_PROBE === '1') return t.skip('separate G12 due plan review probe');
  if (process.env.NANFENG_NATIVE_G17_MEETING_ALERT_PROBE === '1') return t.skip('separate G17 meeting alert probe');
  if (process.platform !== 'win32') return t.skip('Windows native UI contract');
  if (!process.env.NANFENG_NATIVE_EXE) return t.skip('set NANFENG_NATIVE_EXE to the built application');
  if (process.env.NANFENG_NATIVE_FOUNDATION_PROBE_BUILD !== '1') return t.skip('requires an explicitly isolated foundation-probe build; ordinary release ignores the synthetic root');
  await assert.rejects(
    fetch('http://127.0.0.1:17365/health', { signal: AbortSignal.timeout(500) }),
    'native UI test requires its own identity service; close any existing instance first',
  );
  const exe = resolve(process.env.NANFENG_NATIVE_EXE);
  assert.ok(existsSync(exe));
  const port = await freeLocalPort();
  const root = mkdtempSync(join(tmpdir(), 'nanfeng-native-identity-ui-'));
  mkdirSync(join(root, 'Roaming')); mkdirSync(join(root, 'Local'));
  const serviceRoot = join(root, 'identity-service-v1');
  const packageRoot = join(dirname(exe), 'identity-service');
  const invitation = spawnSync(join(packageRoot, 'node.exe'),
    [join(packageRoot, 'src', 'invite.mjs'), 'native-e2e@example.test', 'native_e2e'],
    { cwd: packageRoot, windowsHide: true, encoding: 'utf8', timeout: 10000,
      env: { ...process.env, NANFENG_IDENTITY_SERVICE_ROOT: serviceRoot } });
  assert.equal(invitation.status, 0, 'synthetic local invitation should be created before opening the app');
  const inviteFile = readdirSync(serviceRoot).find(name => /^invite-[0-9a-f]+\.txt$/.test(name));
  assert.ok(inviteFile);
  const invite = readFileSync(join(serviceRoot, inviteFile), 'utf8').trim();
  const password = 'SyntheticE2ePass-2026!';
  let child = spawn(exe, [], {
    cwd: dirname(exe), stdio: 'ignore',
    env: { ...process.env, APPDATA: join(root, 'Roaming'), LOCALAPPDATA: join(root, 'Local'),
      NANFENG_FOUNDATION_PROBE_ROOT: root, WEBVIEW2_USER_DATA_FOLDER: join(root, 'WebView2'),
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` },
  });
  let page;
  try {
    page = await connectPage((await waitForPage(port, child)).webSocketDebuggerUrl);
    await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
    let text = '';
    for (let attempt = 0; attempt < 60; attempt++) {
      text = await page.evaluate('document.body?.innerText ?? ""');
      if (text.includes('本机身份服务已就绪')) break;
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    assert.match(text, /本机身份服务已就绪/);
    assert.match(text, /验证身份/);
    for (let attempt = 0; attempt < 60; attempt++) {
      if (await page.evaluate('!document.querySelector(".identity-auth-main fieldset")?.disabled')) break;
      await new Promise(resolve => setTimeout(resolve, 50));
    }
    const inviteButton = await page.evaluate(`(() => { const button = [...document.querySelectorAll('button')].find(x => x.textContent.includes('我有邀请')); if (!button) return null; const state = { disabled: button.disabled, fieldsetDisabled: button.closest('fieldset')?.disabled }; button.click(); return state; })()`);
    assert.deepEqual(inviteButton, { disabled: false, fieldsetDisabled: false });
    const fill = async (selector, value) => page.evaluate(`(() => {
      const input = document.querySelector(${JSON.stringify(selector)});
      if (!input) return false;
      const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
      setter.call(input, ${JSON.stringify(value)});
      input.dispatchEvent(new Event('input', { bubbles: true }));
      return true;
    })()`);
    const waitInput = async selector => {
      for (let attempt = 0; attempt < 20; attempt++) {
        if (await page.evaluate(`!!document.querySelector(${JSON.stringify(selector)})`)) return;
        await new Promise(resolve => setTimeout(resolve, 50));
      }
      const form = await page.evaluate('document.querySelector(".identity-auth-main")?.innerText ?? "missing identity form"');
      throw new Error(`native identity input did not appear: ${selector}; panel: ${form}`);
    };
    await waitInput('input[placeholder="输入一次性邀请码"]');
    assert.equal(await fill('input[placeholder="输入一次性邀请码"]', invite), true);
    assert.equal(await fill('input[placeholder="12–128 位密码"]', password), true);
    assert.equal(await page.evaluate('document.querySelector(".identity-auth-main form")?.checkValidity()'),true);
    assert.equal(await page.evaluate(`(() => { document.querySelector('.identity-auth-main form').requestSubmit(); return true; })()`), true);
    for (let attempt = 0; attempt < 60; attempt++) {
      text = await page.evaluate('document.body?.innerText ?? ""');
      if (text.includes('邀请已激活，请用邮箱或用户名登录。')) break;
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    assert.ok(text.includes('邀请已激活，请用邮箱或用户名登录。'), JSON.stringify(await page.evaluate(`({status:document.querySelector('[role="status"]')?.textContent,error:document.querySelector('[role="alert"]')?.textContent,inviteLength:document.querySelector('input[placeholder="输入一次性邀请码"]')?.value.length,passwordLength:document.querySelector('input[placeholder="12–128 位密码"]')?.value.length})`)));
    assert.equal(await page.evaluate(`(() => { const button = [...document.querySelectorAll('button')].find(x => x.textContent.includes('返回登录')); button?.click(); return !!button; })()`), true);
    await waitInput('input[placeholder="name@example.com"]');
    assert.equal(await fill('input[placeholder="name@example.com"]', 'native-e2e@example.test'), true);
    assert.equal(await fill('input[placeholder="输入密码"]', password), true);
    await page.evaluate(`document.querySelector('.identity-auth-main form').requestSubmit()`);
    for (let attempt = 0; attempt < 100; attempt++) {
      if (await page.evaluate('!!document.querySelector(".investment-workspace")')) break;
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    assert.equal(await page.evaluate('!!document.querySelector(".investment-workspace")'), true,
      'synthetic invitation should allow normal native login and enter the real workspace');
    resizeNativeWindow(child.pid, 600, 500);
    for (let attempt = 0; attempt < 20; attempt++) {
      if (await page.evaluate('window.innerWidth <= 620')) break;
      await new Promise(resolve => setTimeout(resolve, 50));
    }
    const compact = await page.evaluate(`(() => {
      const sidebar = document.querySelector('.investment-sidebar');
      const nav = document.querySelector('select[aria-label="切换功能模块"]');
      const alert = document.querySelector('button[aria-label="打开提醒中心"]');
      const visible = element => { const rect = element.getBoundingClientRect(); const style = getComputedStyle(element); return style.display !== 'none' && rect.width >= 30 && rect.left >= 0 && rect.right <= innerWidth + 1; };
      const alertRect = alert.getBoundingClientRect();
      return { width: innerWidth, bodyWidth: document.body.scrollWidth, navCount: nav.options.length,
        navReachable: visible(nav), sidebarHidden: getComputedStyle(sidebar).display === 'none',
        alertVisible: visible(alert) && alertRect.top >= 0 && alertRect.bottom <= innerHeight + 1 };
    })()`);
    assert.ok(compact.width <= 620, `native compact viewport not reached: ${JSON.stringify(compact)}`);
    assert.ok(compact.bodyWidth <= compact.width + 1, `page-level horizontal overflow: ${JSON.stringify(compact)}`);
    assert.ok(compact.navCount === 11 && compact.navReachable && compact.sidebarHidden && compact.alertVisible,
      `minimum native window loses a navigation or alert control: ${JSON.stringify(compact)}`);
    resizeNativeWindow(child.pid, 960, 760);
    const clickLedger = async label => page.evaluate(`(() => { const button = [...document.querySelectorAll('.ledger-shell button')].find(x => x.textContent.trim() === ${JSON.stringify(label)}); if (!button || button.disabled) return false; button.click(); return true; })()`);
    const waitPage = async expression => {
      for (let attempt = 0; attempt < 100; attempt++) {
        if (await page.evaluate(expression)) return;
        await new Promise(resolve => setTimeout(resolve, 100));
      }
      const visible = await page.evaluate(`(() => { const deposit = document.querySelector('[aria-label="定期存款"]'), decision = document.querySelector('[aria-label="类型化投资决定"]'); return JSON.stringify({deposit:deposit?.innerText?.slice(0, 700),selects:[...(deposit?.querySelectorAll('select')??[])].map(s=>({options:s.options.length,value:s.value})),decision:decision?.innerText?.slice(-1200),decisionPreviewDisabled:[...(decision?.querySelectorAll('button')??[])].find(b=>b.textContent==='预览类型化决定')?.disabled,ledger:document.querySelector('.ledger-shell')?.innerText?.slice(0, 200)}); })()`);
      throw new Error(`native finance page did not reach expected state: ${visible}`);
    };
    await waitPage('!![...document.querySelectorAll(".ledger-shell button")].find(x => x.textContent.includes("首次使用：明确创建身份账本") && !x.disabled)');
    assert.equal(await clickLedger('首次使用：明确创建身份账本'), true);
    await waitPage('document.querySelector(".ledger-shell")?.innerText.includes("当前资料库 · 0 个账户")');
    assert.equal(await clickLedger('建立账户并导入来源'), true);
    await waitPage('!!document.querySelector(".ledger-form")');
    const fillLedger = async (label, value) => page.evaluate(`(() => {
      const row = [...document.querySelectorAll('.ledger-form label')].find(x => x.textContent.trim().startsWith(${JSON.stringify(label)}));
      const input = row?.querySelector('input'); if (!input) return false;
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(input, ${JSON.stringify(value)});
      input.dispatchEvent(new Event('input', { bubbles: true })); return true;
    })()`);
    assert.equal(await fillLedger('账户名称', 'Synthetic USD account'), true);
    assert.equal(await fillLedger('明确期初现金', '1000'), true);
    assert.equal(await fillLedger('期初时点', '2026-09-01T00:00'), true);
    assert.equal(await fillLedger('来源依据', 'Synthetic native UI acceptance fixture'), true);
    await page.evaluate('document.querySelector(".ledger-form")?.closest("form")?.requestSubmit()');
    await waitPage('!!document.querySelector(".ledger-preview")');
    assert.equal(await page.evaluate('document.querySelector(".ledger-preview")?.innerText.includes("Synthetic USD account")'), true);
    await page.evaluate('document.querySelector(".ledger-preview input[type=checkbox]")?.click()');
    await waitPage('!![...document.querySelectorAll(".ledger-preview button")].find(x => x.textContent.includes("确认写入") && !x.disabled)');
    await page.evaluate('[...document.querySelectorAll(".ledger-preview button")].find(x => x.textContent.includes("确认写入"))?.click()');
    await waitPage('document.querySelector(".ledger-shell")?.innerText.includes("Synthetic USD account · 当前账本")');
    await page.evaluate(`document.querySelector('button[aria-label="市场观察台"]')?.click()`);
    await waitPage(`document.querySelectorAll('[aria-label="市场工具登记"] .market-tool-card').length === 6`);
    assert.equal(await page.evaluate(`document.querySelectorAll('[aria-label="市场工具登记"] [aria-label^="在系统浏览器打开外部工具"]').length`), 6);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="市场工具登记"]')?.innerText ?? ''`), /未验证 · 从未检查/);
    await waitPage(`document.querySelector('[aria-label="市场线索候选"]')?.innerText.includes('当前身份还没有市场线索')`);
    await page.evaluate(`document.querySelector('[aria-label="市场线索候选"] details')?.setAttribute('open','')`);
    const fillInsight = async (selector,value) => page.evaluate(`(() => { const input=document.querySelector(${JSON.stringify(selector)}); if(!input)return false; const type=input.tagName==='TEXTAREA'?HTMLTextAreaElement:HTMLInputElement; Object.getOwnPropertyDescriptor(type.prototype,'value').set.call(input,${JSON.stringify(value)}); input.dispatchEvent(new Event('input',{bubbles:true})); return true; })()`);
    assert.equal(await fillInsight('[aria-label="市场线索候选"] input[required][maxlength="160"]','Synthetic earnings signal'), true);
    assert.equal(await fillInsight('[aria-label="市场线索候选"] input[type="url"]','https://example.test/investor-relations'), true);
    assert.equal(await fillInsight('[aria-label="市场线索候选"] textarea[required]','Revenue growth may slow; manually verify the source'), true);
    await page.evaluate(`document.querySelector('[aria-label="市场线索候选"] form')?.requestSubmit()`);
    await waitPage(`document.querySelector('[aria-label="市场线索候选"]')?.innerText.includes('线索已保存为“观察中”候选')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="市场线索候选"]')?.innerText ?? ''`), /Synthetic earnings signal/);
    await page.evaluate(`[...document.querySelectorAll('.market-insight-card button')].find(x=>x.textContent==='人工修订状态')?.click()`);
    await waitPage(`!!document.querySelector('.market-insight-review textarea')`);
    assert.equal(await fillInsight('.market-insight-review textarea','Check original filing and a contrary source before research'), true);
    await page.evaluate(`document.querySelector('.market-insight-review')?.requestSubmit()`);
    await waitPage(`document.querySelector('[aria-label="市场线索候选"]')?.innerText.includes('人工状态修订已保存')`);
    assert.match(await page.evaluate(`document.querySelector('.market-insight-card')?.innerText ?? ''`), /验证中/);
    await page.evaluate(`[...document.querySelectorAll('.market-insight-card button')].find(x=>x.textContent==='到公司研究核对原文')?.click()`);
    await waitPage(`document.querySelector('[aria-label="市场线索研究交接"]')?.innerText.includes('Synthetic earnings signal')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="市场线索研究交接"]')?.innerText ?? ''`), /不是原文、证据或正式 Thesis/);
    assert.equal(await page.evaluate(`(() => {const s=document.querySelector('select[aria-label="研究证券"]');const option=[...s.options].find(o=>o.value);if(!option)return false;Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(s,option.value);s.dispatchEvent(new Event('change',{bubbles:true}));return true})()`), true);
    await waitPage(`!![...document.querySelectorAll('button')].find(x=>x.textContent==='新建研究'&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='新建研究')?.click()`);
    await waitPage(`!!document.querySelector('details[aria-label="本人原报告录入"]')`);
    await page.evaluate(`(() => {const details=[...document.querySelectorAll('details')].find(x=>x.querySelector(':scope > summary')?.textContent.includes('本地原文／证据／人工候选输入'));if(details)details.open=true;const original=document.querySelector('details[aria-label="本人原报告录入"]');if(original)original.open=true})()`);
    await page.evaluate(`[...document.querySelectorAll('details[aria-label="本人原报告录入"] button')].find(x=>x.textContent.includes('采用线索来源'))?.click()`);
    assert.equal(await page.evaluate(`document.querySelector('input[aria-label="原报告来源"]')?.value`),'https://example.test/investor-relations');
    assert.equal(await fillInsight('input[aria-label="原报告UTC发布时间"]','2026-09-01T00:00'), true);
    assert.equal(await fillInsight('textarea[aria-label="原报告正文"]','Synthetic filing: revenue grew 10%; operating costs grew 15%.'), true);
    await page.evaluate(`[...document.querySelectorAll('details[aria-label="本人原报告录入"] button')].find(x=>x.textContent.includes('生成原报告待核对内容'))?.click()`);
    await waitPage(`document.querySelector('textarea[aria-label="研究事实 JSON"]')?.value.includes('investor-relations')`);
    await page.evaluate(`[...document.querySelectorAll('label')].find(x=>x.textContent.includes('确认有本地存储展示权限'))?.querySelector('input')?.click()`);
    await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='保存研究事实'&&!x.disabled)?.click()`);
    await waitPage(`document.querySelector('[aria-label="本地研究证据链"]')?.innerText.includes('研究事实已保存并重新读取')`);
    await waitPage(`!![...document.querySelectorAll('[aria-label="线索与原文持久关联"] button')].find(x=>x.textContent==='确认关联此原文'&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="线索与原文持久关联"] button')].find(x=>x.textContent==='确认关联此原文')?.click()`);
    await waitPage(`document.querySelector('[aria-label="线索与原文持久关联"]')?.innerText.includes('已关联，可追溯')`);
    await page.evaluate(`document.querySelector('details[aria-label="本人证据录入"]')?.setAttribute('open','')`);
    await waitPage(`!!document.querySelector('select[aria-label="证据原报告"] option:not([value=""])')`);
    const originalId = await page.evaluate(`document.querySelector('select[aria-label="证据原报告"] option:not([value=""])')?.value`);
    assert.ok(originalId);
    await page.evaluate(`(() => {const s=document.querySelector('select[aria-label="证据原报告"]');Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(s,${JSON.stringify(originalId)});s.dispatchEvent(new Event('change',{bubbles:true}))})()`);
    await waitPage(`document.querySelector('textarea[aria-label="证据只读原文"]')?.value.includes('Synthetic filing: revenue grew')`);
    assert.equal(await page.evaluate(`(() => {const t=document.querySelector('textarea[aria-label="证据只读原文"]');const start=t.value.indexOf('revenue grew 10%');if(start<0)return false;t.focus();t.setSelectionRange(start,start+'revenue grew 10%'.length);t.dispatchEvent(new Event('select',{bubbles:true}));return true})()`),true);
    await waitPage(`document.querySelector('[aria-label="证据选区预览"]')?.textContent==='revenue grew 10%'`);
    assert.equal(await fillInsight('input[aria-label="证据定位说明"]','Revenue sentence in synthetic filing'),true);
    assert.equal(await fillInsight('input[aria-label="证据标题"]','Synthetic revenue excerpt'),true);
    assert.equal(await fillInsight('input[aria-label="证据作者"]','Synthetic author'),true);
    await page.evaluate(`[...document.querySelectorAll('details[aria-label="本人证据录入"] button')].find(x=>x.textContent.includes('生成证据待核对内容'))?.click()`);
    await waitPage(`document.querySelector('textarea[aria-label="研究事实 JSON"]')?.value.includes('"kind": "evidence"')`);
    await page.evaluate(`[...document.querySelectorAll('label')].find(x=>x.textContent.includes('确认有本地存储展示权限'))?.querySelector('input')?.click()`);
    await waitPage(`!![...document.querySelectorAll('button')].find(x=>x.textContent==='保存研究事实'&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='保存研究事实'&&!x.disabled)?.click()`);
    await waitPage(`!![...document.querySelectorAll('select[aria-label="被纠错证据"] option:not([value=""])')].find(x=>x.textContent.includes('Synthetic revenue excerpt'))`);
    const revenueEvidenceId = await page.evaluate(`[...document.querySelectorAll('select[aria-label="被纠错证据"] option:not([value=""])')].find(x=>x.textContent.includes('Synthetic revenue excerpt'))?.value`);
    assert.ok(revenueEvidenceId);
    assert.equal(await page.evaluate(`(() => {const t=document.querySelector('textarea[aria-label="证据只读原文"]');const start=t.value.indexOf('operating costs grew 15%');if(start<0)return false;t.focus();t.setSelectionRange(start,start+'operating costs grew 15%'.length);document.dispatchEvent(new Event('selectionchange',{bubbles:true}));return true})()`),true);
    await waitPage(`document.querySelector('[aria-label="证据选区预览"]')?.textContent==='operating costs grew 15%'`);
    assert.equal(await fillInsight('input[aria-label="证据标题"]','Synthetic cost pressure excerpt'),true);
    await page.evaluate(`[...document.querySelectorAll('details[aria-label="本人证据录入"] button')].find(x=>x.textContent.includes('生成证据待核对内容'))?.click()`);
    await waitPage(`document.querySelector('textarea[aria-label="研究事实 JSON"]')?.value.includes('Synthetic cost pressure excerpt')`);
    await page.evaluate(`[...document.querySelectorAll('label')].find(x=>x.textContent.includes('确认有本地存储展示权限'))?.querySelector('input')?.click()`);
    await waitPage(`!![...document.querySelectorAll('button')].find(x=>x.textContent==='保存研究事实'&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='保存研究事实'&&!x.disabled)?.click()`);
    await waitPage(`!![...document.querySelectorAll('select[aria-label="被纠错证据"] option:not([value=""])')].find(x=>x.textContent.includes('Synthetic cost pressure excerpt'))`);
    const costEvidenceId = await page.evaluate(`[...document.querySelectorAll('select[aria-label="被纠错证据"] option:not([value=""])')].find(x=>x.textContent.includes('Synthetic cost pressure excerpt'))?.value`);
    assert.ok(costEvidenceId);
    await page.evaluate(`document.querySelector('details[aria-label="本人研究候选录入"]')?.setAttribute('open','')`);
    assert.equal(await fillInsight('input[aria-label="候选研究标题"]','Synthetic human thesis'),true);
    assert.equal(await fillInsight('textarea[aria-label="候选研究正文"]','Revenue growth requires checking cost pressure against the original report.'),true);
    assert.equal(await fillInsight('input[aria-label="候选研究时间范围"]','Synthetic one year'),true);
    for(const [label,value] of [
      ['候选价值驱动','Revenue growth'],['候选关键假设','Source figures remain comparable'],
      ['候选风险','Costs may rise faster'],['候选失效条件','Margin continues to fall'],
      ['候选催化剂','Next synthetic filing'],['候选监控指标','Revenue and operating costs'],
    ])assert.equal(await fillInsight(`textarea[aria-label="${label}"]`,value),true);
    await waitPage(`!!document.querySelector('select[aria-label^="候选证据立场 "] option[value="support"]')`);
    for(const [id,stance] of [[revenueEvidenceId,'support'],[costEvidenceId,'counter']]){
      assert.equal(await page.evaluate(`(() => {const s=document.querySelector(${JSON.stringify(`select[aria-label="候选证据立场 ${id}"]`)});if(!s)return false;Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(s,${JSON.stringify(stance)});s.dispatchEvent(new Event('change',{bubbles:true}));return true})()`),true);
    }
    await waitPage(`!![...document.querySelectorAll('details[aria-label="本人研究候选录入"] button')].find(x=>x.textContent.includes('生成研究候选待核对内容')&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('details[aria-label="本人研究候选录入"] button')].find(x=>x.textContent.includes('生成研究候选待核对内容')&&!x.disabled)?.click()`);
    await waitPage(`document.querySelector('textarea[aria-label="研究事实 JSON"]')?.value.includes('"kind": "candidate"')`);
    await page.evaluate(`[...document.querySelectorAll('label')].find(x=>x.textContent.includes('确认有本地存储展示权限'))?.querySelector('input')?.click()`);
    await waitPage(`!![...document.querySelectorAll('button')].find(x=>x.textContent==='保存研究事实'&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='保存研究事实'&&!x.disabled)?.click()`);
    await waitPage(`!![...document.querySelectorAll('[aria-label="本地研究证据链"] button')].find(x=>x.textContent==='预览人工发布')`);
    assert.equal(await fillInsight('input[aria-label="研究理由"]','Synthetic evidence and thesis reviewed by the local user'),true);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="本地研究证据链"] button')].find(x=>x.textContent==='预览人工发布'&&!x.disabled)?.click()`);
    await waitPage(`!!document.querySelector('[aria-label="研究发布预览"]')`);
    await page.evaluate(`document.querySelector('input[aria-label="确认人工研究发布"]')?.click()`);
    await waitPage(`!![...document.querySelectorAll('[aria-label="研究发布预览"] button')].find(x=>x.textContent==='确认发布研究版本'&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="研究发布预览"] button')].find(x=>x.textContent==='确认发布研究版本'&&!x.disabled)?.click()`);
    await waitPage(`document.querySelector('[aria-label="本地研究证据链"]')?.innerText.includes('正式研究版本已发布并重新读取')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="本地研究证据链"]')?.innerText ?? ''`), /正式版本 1/);
    await page.evaluate(`document.querySelector('[aria-label="研究证据来源摘要"]')?.closest('details')?.setAttribute('open','')`);
    await waitPage(`document.querySelector('[aria-label="研究证据来源摘要"]')?.innerText.includes('支持 1 条 · 反证 1 条')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="研究证据来源摘要"]')?.innerText ?? ''`), /登记原报告来源 1 组/);
    await page.evaluate(`document.querySelector('details[aria-label="本人证据录入"]')?.setAttribute('open','')`);
    assert.equal(await page.evaluate(`(() => {const s=document.querySelector('select[aria-label="被纠错证据"]');Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(s,${JSON.stringify(revenueEvidenceId)});s.dispatchEvent(new Event('change',{bubbles:true}));return s.value===${JSON.stringify(revenueEvidenceId)}})()`),true);
    await waitPage(`document.querySelector('details[aria-label="本人证据录入"]')?.innerText.includes('旧记录与已发布研究保持不变')`);
    assert.equal(await page.evaluate(`(() => {const t=document.querySelector('textarea[aria-label="证据只读原文"]');const start=t?.value.indexOf('revenue grew 10%')??-1;if(start<0)return false;t.focus();t.setSelectionRange(start,start+'revenue grew 10%'.length);document.dispatchEvent(new Event('selectionchange',{bubbles:true}));return true})()`),true);
    await waitPage(`document.querySelector('[aria-label="证据选区预览"]')?.textContent==='revenue grew 10%'`);
    assert.equal(await fillInsight('input[aria-label="证据标题"]','Synthetic corrected revenue excerpt'),true);
    await page.evaluate(`[...document.querySelectorAll('details[aria-label="本人证据录入"] button')].find(x=>x.textContent.includes('生成证据待核对内容'))?.click()`);
    await waitPage(`document.querySelector('textarea[aria-label="研究事实 JSON"]')?.value.includes('Synthetic corrected revenue excerpt')`);
    assert.equal(await page.evaluate(`JSON.parse(document.querySelector('textarea[aria-label="研究事实 JSON"]').value).fact.supersedes`),revenueEvidenceId);
    await page.evaluate(`[...document.querySelectorAll('label')].find(x=>x.textContent.includes('确认有本地存储展示权限'))?.querySelector('input')?.click()`);
    await waitPage(`!![...document.querySelectorAll('button')].find(x=>x.textContent==='保存研究事实'&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='保存研究事实'&&!x.disabled)?.click()`);
    await waitPage(`document.querySelector('[aria-label="本地研究证据链"]')?.innerText.includes('正式版本 1 · 待重评证据 1')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="研究证据来源摘要"]')?.innerText ?? ''`), /支持 1 条 · 反证 1 条 · 中性 0 条/);
    const correctedEvidenceId = await page.evaluate(`[...document.querySelectorAll('select[aria-label="被纠错证据"] option:not([value=""])')].find(x=>x.textContent.includes('Synthetic corrected revenue excerpt'))?.value`);
    assert.ok(correctedEvidenceId);
    await page.evaluate(`document.querySelector('details[aria-label="本人研究候选录入"]')?.setAttribute('open','')`);
    await waitPage(`document.querySelector('details[aria-label="本人研究候选录入"]')?.innerText.includes('衔接正式版本 1')`);
    assert.equal(await fillInsight('input[aria-label="候选研究标题"]','Synthetic revised human thesis'),true);
    assert.equal(await fillInsight('textarea[aria-label="候选研究正文"]','Revised revenue evidence remains supportive while cost pressure remains contrary.'),true);
    for(const [id,stance] of [[revenueEvidenceId,''],[correctedEvidenceId,'support']]){
      assert.equal(await page.evaluate(`(() => {const s=document.querySelector(${JSON.stringify(`select[aria-label="候选证据立场 ${id}"]`)});if(!s)return false;Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(s,${JSON.stringify(stance)});s.dispatchEvent(new Event('change',{bubbles:true}));return true})()`),true);
    }
    await page.evaluate(`[...document.querySelectorAll('details[aria-label="本人研究候选录入"] button')].find(x=>x.textContent.includes('生成研究候选待核对内容')&&!x.disabled)?.click()`);
    await waitPage(`document.querySelector('textarea[aria-label="研究事实 JSON"]')?.value.includes('Synthetic revised human thesis')`);
    await page.evaluate(`[...document.querySelectorAll('label')].find(x=>x.textContent.includes('确认有本地存储展示权限'))?.querySelector('input')?.click()`);
    await waitPage(`!![...document.querySelectorAll('button')].find(x=>x.textContent==='保存研究事实'&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='保存研究事实'&&!x.disabled)?.click()`);
    await waitPage(`!![...document.querySelectorAll('[aria-label="本地研究证据链"] button')].find(x=>x.textContent==='预览人工发布'&&!x.disabled)`);
    assert.equal(await fillInsight('input[aria-label="研究理由"]','Re-evaluate corrected evidence without changing the first publication'),true);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="本地研究证据链"] button')].find(x=>x.textContent==='预览人工发布'&&!x.disabled)?.click()`);
    await waitPage(`!!document.querySelector('[aria-label="研究发布预览"]')`);
    await page.evaluate(`document.querySelector('input[aria-label="确认人工研究发布"]')?.click()`);
    await waitPage(`!![...document.querySelectorAll('[aria-label="研究发布预览"] button')].find(x=>x.textContent==='确认发布研究版本'&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="研究发布预览"] button')].find(x=>x.textContent==='确认发布研究版本'&&!x.disabled)?.click()`);
    await waitPage(`document.querySelector('[aria-label="本地研究证据链"]')?.innerText.includes('正式版本 2 · 待重评证据 0')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="本地研究证据链"]')?.textContent ?? ''`), /正式版本 1 · Synthetic human thesis/);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="本地研究证据链"]')?.textContent ?? ''`), /正式版本 2 · Synthetic revised human thesis/);
    const frozenVersions = await page.evaluate(`(() => [...document.querySelectorAll('[aria-label="本地研究证据链"] details')].filter(d=>/^正式版本 [12] ·/.test(d.querySelector(':scope > summary')?.textContent??'')).map(d=>JSON.parse(d.querySelector(':scope > pre').textContent)))()`);
    assert.deepEqual(frozenVersions.map(version=>version.version).sort(),[1,2]);
    const firstVersion = frozenVersions.find(version=>version.version===1);
    const secondVersion = frozenVersions.find(version=>version.version===2);
    assert.deepEqual(firstVersion.frozen_candidate.evidence.map(link=>link.anchor.evidence_id).sort(),[revenueEvidenceId,costEvidenceId].sort());
    assert.deepEqual(secondVersion.frozen_candidate.evidence.map(link=>link.anchor.evidence_id).sort(),[correctedEvidenceId,costEvidenceId].sort());
    await page.evaluate(`document.querySelector('button[aria-label="市场观察台"]')?.click()`);
    await waitPage(`document.querySelector('[aria-label="线索原文关联"]')?.innerText.includes('Synthetic earnings signal')`);
    await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
    await waitPage('!!document.querySelector(".ledger-form")');
    const choose = async (selector, value) => page.evaluate(`(() => {
      const select = document.querySelector(${JSON.stringify(selector)}); if (!select) return false;
      Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set.call(select, ${JSON.stringify(value)});
      select.dispatchEvent(new Event('change', { bubbles: true })); return true;
    })()`);
    assert.equal(await choose('select[aria-label="报表成交日期格式"]', 'rfc3339'), true);
    const fixture = 'Trades,Header,Reference,Symbol,Exchange,Currency,Side,Quantity,Price,Fee,Tax,TradeUTC,SettlementUTC,Description\nTrades,Data,T1,AAPL,XNAS,USD,buy,2,100,1,0,2026-09-01T16:00:00Z,2026-09-02T20:00:00Z,synthetic\n';
    assert.equal(await page.evaluate(`(() => {
      const input = document.querySelector('input[aria-label="选择 CSV 文件"]');
      if (!input || input.disabled) return false;
      const transfer = new DataTransfer(); transfer.items.add(new File([${JSON.stringify(fixture)}], 'synthetic.csv', { type: 'text/csv' }));
      input.files = transfer.files; input.dispatchEvent(new Event('change', { bubbles: true })); return true;
    })()`), true);
    await waitPage(`document.querySelector('[aria-label="文件导入与对账"]')?.innerText.includes("synthetic.csv")`);
    assert.equal(await clickLedger('建立该证券映射'), true);
    await waitPage(`!!document.querySelector('[aria-label="文件导入与对账"] fieldset')`);
    const fillMapping = async (selector, value) => page.evaluate(`(() => {
      const input = document.querySelector(${JSON.stringify(selector)}); if (!input) return false;
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(input, ${JSON.stringify(value)});
      input.dispatchEvent(new Event('input', { bubbles: true })); return true;
    })()`);
    assert.equal(await fillMapping('input[aria-label="市场代码 MIC"]', 'XNAS'), true);
    assert.equal(await choose('select[aria-label="资产类型"]', 'stock'), true);
    assert.equal(await choose('select[aria-label="交易时区"]', 'America/New_York'), true);
    assert.equal(await fillMapping('[aria-label="文件导入与对账"] fieldset input[type=datetime-local]', '2026-01-01T00:00'), true);
    await waitPage(`!![...document.querySelectorAll('[aria-label="文件导入与对账"] button')].find(x => x.textContent.includes("确认建立证券映射") && !x.disabled)`);
    assert.equal(await clickLedger('确认建立证券映射'), true);
    await waitPage(`!!document.querySelector('select[aria-label="证券映射 AAPL"] option:not([value=""])')`);
    const accountValue = await page.evaluate(`document.querySelector('select[aria-label="账户映射 AAPL"] option:not([value=""])')?.value`);
    const listingValue = await page.evaluate(`document.querySelector('select[aria-label="证券映射 AAPL"] option:not([value=""])')?.value`);
    assert.ok(accountValue && listingValue);
    assert.equal(await choose('select[aria-label="账户映射 AAPL"]', accountValue), true);
    assert.equal(await choose('select[aria-label="证券映射 AAPL"]', listingValue), true);
    await waitPage(`!![...document.querySelectorAll('[aria-label="文件导入与对账"] button')].find(x => x.textContent.includes("生成整文件预览") && !x.disabled)`);
    assert.equal(await clickLedger('生成整文件预览'), true);
    await waitPage(`!!document.querySelector('[aria-label="文件确认预览"]')`);
    assert.equal(await fillMapping('input[aria-label="文件审阅理由"]', 'Synthetic source reviewed'), true);
    await page.evaluate(`document.querySelector('[aria-label="文件确认预览"] input[type=checkbox]')?.click()`);
    await waitPage(`!![...document.querySelectorAll('[aria-label="文件确认预览"] button')].find(x => x.textContent.includes("确认整文件写入") && !x.disabled)`);
    assert.equal(await clickLedger('确认整文件写入'), true);
    await waitPage(`document.querySelector('[aria-label="文件导入与对账"]')?.innerText.includes("文件已确认：导入 1 条")`);
    await waitPage(`document.querySelector('[aria-label="当前账本"]')?.innerText.includes("AAPL")`);
    assert.equal(await clickLedger('新建账户'), true);
    await waitPage(`!!document.querySelector('.ledger-form')`);
    assert.equal(await fillLedger('账户名称', 'Synthetic deposit account'), true);
    assert.equal(await fillLedger('明确期初现金', '1000'), true);
    assert.equal(await fillLedger('期初时点', '2026-09-01T00:00'), true);
    assert.equal(await fillLedger('来源依据', 'Synthetic isolated deposit account'), true);
    await page.evaluate('document.querySelector(".ledger-form")?.closest("form")?.requestSubmit()');
    await waitPage('!!document.querySelector(".ledger-preview")');
    await page.evaluate('document.querySelector(".ledger-preview input[type=checkbox]")?.click()');
    await waitPage('!![...document.querySelectorAll(".ledger-preview button")].find(x=>x.textContent.includes("确认写入")&&!x.disabled)');
    await page.evaluate('[...document.querySelectorAll(".ledger-preview button")].find(x=>x.textContent.includes("确认写入")&&!x.disabled)?.click()');
    await waitPage(`document.querySelector('select[aria-label="当前账户"] option:checked')?.textContent.includes('Synthetic deposit account')`);
    const recordSyntheticCash = async (amount, date, evidence) => {
      assert.equal(await fillLedger('现金变化', amount), true);
      assert.equal(await fillLedger('事件时点', date), true);
      assert.equal(await fillLedger('来源依据', evidence), true);
      await page.evaluate('document.querySelector(".ledger-form")?.closest("form")?.requestSubmit()');
      await waitPage('!!document.querySelector(".ledger-preview")');
      await page.evaluate('document.querySelector(".ledger-preview input[type=checkbox]")?.click()');
      await waitPage('!![...document.querySelectorAll(".ledger-preview button")].find(x => x.textContent.includes("确认写入") && !x.disabled)');
      await page.evaluate('[...document.querySelectorAll(".ledger-preview button")].find(x => x.textContent.includes("确认写入"))?.click()');
      await waitPage('!document.querySelector(".ledger-preview")');
    };
    await recordSyntheticCash('-100', '2026-09-03T10:00', 'Synthetic term deposit funding');
    await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
    await waitPage(`!!document.querySelector('[aria-label="定期存款"]')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="定期存款"]')?.innerText ?? ''`), /当前账户尚无定期存款/);
    await waitPage(`!!document.querySelector('[aria-label="定期存款"] select option:not([value=""])')`);
    await page.evaluate(`document.querySelector('[aria-label="定期存款"] details')?.setAttribute('open', '')`);
    const fundingRoot = await page.evaluate(`document.querySelector('[aria-label="定期存款"] select option:not([value=""])')?.value`);
    assert.ok(fundingRoot);
    assert.equal(await choose('[aria-label="定期存款"] select', fundingRoot), true);
    assert.equal(await fillMapping('[aria-label="定期存款"] input[type=datetime-local]', '2026-09-10T10:00'), true);
    assert.equal(await fillMapping('[aria-label="定期存款"] input:not([type])', 'Synthetic term deposit contract'), true);
    await page.evaluate(`document.querySelector('[aria-label="定期存款"] input[type=checkbox]')?.click()`);
    await waitPage(`!![...document.querySelectorAll('[aria-label="定期存款"] button')].find(x => x.textContent.includes('确认登记') && !x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="定期存款"] button')].find(x => x.textContent.includes('确认登记'))?.click()`);
    await waitPage(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('已到期·待核对到账')`);
    await waitPage(`document.querySelector('details[aria-label="身份多币种汇总"]')?.innerText.includes('定期存款未收回本金 100')`);
    await page.evaluate(`document.querySelector('[aria-label="修订合同到期日"]')?.setAttribute('open', '')`);
    const correctionDeposit = await page.evaluate(`document.querySelector('[aria-label="修订合同到期日"] select option:not([value=""])')?.value`);
    assert.ok(correctionDeposit);
    assert.equal(await choose('[aria-label="修订合同到期日"] select', correctionDeposit), true);
    assert.equal(await fillMapping('[aria-label="修订合同到期日"] input[type=datetime-local]', '2026-09-12T10:00'), true);
    assert.equal(await fillMapping('[aria-label="修订合同到期日"] input[type=text]', 'Synthetic amended bank contract'), true);
    await page.evaluate(`document.querySelector('[aria-label="修订合同到期日"] input[type=checkbox]')?.click()`);
    await waitPage(`!![...document.querySelectorAll('[aria-label="修订合同到期日"] button')].find(x => x.textContent.includes('确认修订') && !x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="修订合同到期日"] button')].find(x => x.textContent.includes('确认修订'))?.click()`);
    await waitPage(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('合同到期日修订历史 · 1 次')`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="定期存款"] .ledger-metric details')].find(x=>x.querySelector('summary')?.textContent.includes('合同到期日修订历史'))?.setAttribute('open','')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="定期存款"]')?.innerText ?? ''`), /原到期日.*2026-09-10.*当前到期日.*2026-09-12/s);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="定期存款"]')?.innerText ?? ''`), /Synthetic amended bank contract/);
    if (process.env.NANFENG_NATIVE_TERM_FUNDING_PROBE === '1') {
      await page.evaluate(`document.querySelector('[aria-label="更正定存开户本金与人工现金"]')?.setAttribute('open', '')`);
      const fundingDeposit = await page.evaluate(`document.querySelector('[aria-label="待更正定存"] option:not([value=""])')?.value`);
      assert.ok(fundingDeposit);
      assert.equal(await choose('[aria-label="待更正定存"]', fundingDeposit), true);
      assert.equal(await fillMapping('input[aria-label="更正后本金"]', '120'), true);
      assert.equal(await fillMapping('input[aria-label="更正后 UTC 开户时间"]', '2026-09-04T10:00'), true);
      assert.equal(await fillMapping('input[aria-label="开户纠错依据"]', 'Synthetic corrected bank principal and cash'), true);
      await waitPage(`!![...document.querySelectorAll('[aria-label="更正定存开户本金与人工现金"] button')].find(x=>x.textContent.includes('预览开户与现金更正')&&!x.disabled)`);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="更正定存开户本金与人工现金"] button')].find(x=>x.textContent.includes('预览开户与现金更正'))?.click()`);
      await waitPage(`!!document.querySelector('[aria-label="开户与现金更正预览"]')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="开户与现金更正预览"]')?.innerText ?? ''`), /原本金 100 → 新本金 120 USD/);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="开户与现金更正预览"]')?.innerText ?? ''`), /账户现金 900 → 880 USD/);
      await page.evaluate(`document.querySelector('input[aria-label="本人确认开户现金更正"]')?.click()`);
      await waitPage(`!![...document.querySelectorAll('[aria-label="开户与现金更正预览"] button')].find(x=>x.textContent.includes('确认开户与现金更正')&&!x.disabled)`);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="开户与现金更正预览"] button')].find(x=>x.textContent.includes('确认开户与现金更正'))?.click()`);
      await waitPage(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('开户本金与现金更正历史 · 1 次')`);
      const close = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
        `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],
        { windowsHide: true, encoding: 'utf8', timeout: 15000 });
      assert.equal(close.status, 0, close.stderr);
      await Promise.race([new Promise(resolve => child.once('exit', resolve)),
        new Promise((_, reject) => setTimeout(() => reject(new Error('native funding window did not close')), 12000))]);
      page.close(); page = undefined;
      const reopenPort = await freeLocalPort();
      child = spawn(exe, [], { cwd: dirname(exe), stdio: 'ignore', env: {
        ...process.env, APPDATA: join(root, 'Roaming'), LOCALAPPDATA: join(root, 'Local'),
        NANFENG_FOUNDATION_PROBE_ROOT: root, WEBVIEW2_USER_DATA_FOLDER: join(root, 'WebView2'),
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${reopenPort}`,
      }});
      page = await connectPage((await waitForPage(reopenPort, child)).webSocketDebuggerUrl);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      await waitPage(`!!document.querySelector('input[placeholder="name@example.com"]')`);
      await waitPage('!document.querySelector(".identity-auth-main fieldset")?.disabled');
      assert.equal(await fill('input[placeholder="name@example.com"]', 'native-e2e@example.test'), true);
      assert.equal(await fill('input[placeholder="输入密码"]', password), true);
      await page.evaluate(`document.querySelector('.identity-auth-main form').requestSubmit()`);
      await waitPage('!!document.querySelector(".investment-workspace")');
      await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
      await waitPage(`!![...document.querySelectorAll('select[aria-label="当前账户"] option')].find(x=>x.textContent.includes('Synthetic deposit account'))`);
      const depositAccount = await page.evaluate(`[...document.querySelectorAll('select[aria-label="当前账户"] option')].find(x=>x.textContent.includes('Synthetic deposit account'))?.value`);
      assert.equal(await choose('select[aria-label="当前账户"]', depositAccount), true);
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitPage(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('开户本金与现金更正历史 · 1 次')`);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="定期存款"] .ledger-metric details')].find(x=>x.querySelector('summary')?.textContent.includes('开户本金与现金更正历史'))?.setAttribute('open','')`);
      const reopenedDeposit = await page.evaluate(`document.querySelector('[aria-label="定期存款"]')?.innerText ?? ''`);
      assert.match(reopenedDeposit, /开户本金 120 USD/);
      assert.match(reopenedDeposit, /Synthetic corrected bank principal and cash/);
      assert.match(await page.evaluate(`document.querySelector('details[aria-label="身份多币种汇总"]')?.innerText ?? ''`), /定期存款未收回本金 120/);
      return;
    }
    await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
    await waitPage(`!!document.querySelector('.ledger-form')`);
    await recordSyntheticCash('102', '2026-09-15T10:00', 'Synthetic term deposit receipt');
    await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
    await waitPage(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('已到期·待核对到账')`);
    await page.evaluate(`document.querySelector('[aria-label="核对到期或提前支取"]')?.setAttribute('open', '')`);
    await waitPage(`!!document.querySelector('[aria-label="核对到期或提前支取"]')?.querySelectorAll('select')[2]?.querySelector('option:not([value=""])')`);
    const depositId = await page.evaluate(`document.querySelector('[aria-label="核对到期或提前支取"]')?.querySelector('select option:not([value=""])')?.value`);
    assert.ok(depositId);
    assert.equal(await choose('[aria-label="核对到期或提前支取"] select', depositId), true);
    const receiptRoot = await page.evaluate(`document.querySelector('[aria-label="核对到期或提前支取"]')?.querySelectorAll('select')[2]?.querySelector('option:not([value=""])')?.value`);
    assert.ok(receiptRoot);
    assert.equal(await choose('[aria-label="核对到期或提前支取"] fieldset > label:nth-of-type(3) select', receiptRoot), true);
    assert.equal(await fillMapping('[aria-label="核对到期或提前支取"] .comparison-grid input[inputmode=decimal]:first-child', '3'), true);
    assert.equal(await fillMapping('[aria-label="核对到期或提前支取"] .comparison-grid label:nth-child(2) input', '1'), true);
    assert.equal(await fillMapping('[aria-label="核对到期或提前支取"] fieldset > label:nth-of-type(4) input', 'Synthetic maturity statement'), true);
    await page.evaluate(`document.querySelector('[aria-label="核对到期或提前支取"]')?.querySelector('input[type=checkbox]')?.click()`);
    await waitPage(`!![...document.querySelectorAll('[aria-label="定期存款"] button')].find(x => x.textContent.includes('确认结清') && !x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="定期存款"] button')].find(x => x.textContent.includes('确认结清'))?.click()`);
    await waitPage(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('到期结清')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="定期存款"]')?.innerText ?? ''`), /净利息 2 USD/);
    await waitPage(`!!document.querySelector('details[aria-label="身份多币种汇总"]')?.innerText.includes('本次查询') && !document.querySelector('details[aria-label="身份多币种汇总"]')?.innerText.includes('定期存款未收回本金 100')`);
    assert.match(await page.evaluate(`document.querySelector('details[aria-label="身份多币种汇总"]')?.innerText ?? ''`), /账本范围估算总值：Unknown USD/);
    if (process.env.NANFENG_NATIVE_SETTLED_CASH_PROBE === '1') {
      await page.evaluate(`document.querySelector('[aria-label="更正已结清定存两端人工现金"]')?.setAttribute('open', '')`);
      assert.equal(await choose('[aria-label="待更正已结清定存"]', depositId), true);
      assert.equal(await fillMapping('input[aria-label="已结清更正后本金"]', '120'), true);
      assert.equal(await fillMapping('input[aria-label="已结清更正后开户时间"]', '2026-09-04T10:00'), true);
      assert.equal(await fillMapping('input[aria-label="已结清更正后结清时间"]', '2026-09-16T10:00'), true);
      assert.equal(await fillMapping('input[aria-label="已结清纠错原始凭证"]', 'Synthetic corrected original bank contract and receipt'), true);
      await waitPage(`!![...document.querySelectorAll('[aria-label="更正已结清定存两端人工现金"] button')].find(x=>x.textContent.includes('预览两端现金与定存更正')&&!x.disabled)`);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="更正已结清定存两端人工现金"] button')].find(x=>x.textContent.includes('预览两端现金与定存更正'))?.click()`);
      await waitPage(`!!document.querySelector('[aria-label="已结清两端纠错预览"]')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="已结清两端纠错预览"]')?.innerText ?? ''`), /结清到账 102 → 122 USD/);
      await page.evaluate(`document.querySelector('input[aria-label="本人确认两端现金更正"]')?.click()`);
      await waitPage(`!![...document.querySelectorAll('[aria-label="已结清两端纠错预览"] button')].find(x=>x.textContent.includes('确认两端现金与定存更正')&&!x.disabled)`);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="已结清两端纠错预览"] button')].find(x=>x.textContent.includes('确认两端现金与定存更正'))?.click()`);
      await waitPage(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('已结清两端现金纠错历史 · 1 次')`);
      const close = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
        `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],
        { windowsHide: true, encoding: 'utf8', timeout: 15000 });
      assert.equal(close.status, 0, close.stderr);
      await Promise.race([new Promise(resolve => child.once('exit', resolve)),
        new Promise((_, reject) => setTimeout(() => reject(new Error('native settled correction window did not close')), 12000))]);
      page.close(); page = undefined;
      const reopenPort = await freeLocalPort();
      child = spawn(exe, [], { cwd: dirname(exe), stdio: 'ignore', env: {
        ...process.env, APPDATA: join(root, 'Roaming'), LOCALAPPDATA: join(root, 'Local'),
        NANFENG_FOUNDATION_PROBE_ROOT: root, WEBVIEW2_USER_DATA_FOLDER: join(root, 'WebView2'),
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${reopenPort}`,
      }});
      page = await connectPage((await waitForPage(reopenPort, child)).webSocketDebuggerUrl);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      await waitPage(`!!document.querySelector('input[placeholder="name@example.com"]')`);
      await waitPage('!document.querySelector(".identity-auth-main fieldset")?.disabled');
      assert.equal(await fill('input[placeholder="name@example.com"]', 'native-e2e@example.test'), true);
      assert.equal(await fill('input[placeholder="输入密码"]', password), true);
      await page.evaluate(`document.querySelector('.identity-auth-main form').requestSubmit()`);
      await waitPage('!!document.querySelector(".investment-workspace")');
      await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
      await waitPage(`!![...document.querySelectorAll('select[aria-label="当前账户"] option')].find(x=>x.textContent.includes('Synthetic deposit account'))`);
      const depositAccount = await page.evaluate(`[...document.querySelectorAll('select[aria-label="当前账户"] option')].find(x=>x.textContent.includes('Synthetic deposit account'))?.value`);
      assert.equal(await choose('select[aria-label="当前账户"]', depositAccount), true);
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitPage(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('已结清两端现金纠错历史 · 1 次')`);
      const reopened = await page.evaluate(`document.querySelector('[aria-label="定期存款"]')?.innerText ?? ''`);
      assert.match(reopened, /开户本金 120 USD/);
      assert.match(reopened, /实际到账 122/);
      return;
    }
    if (process.env.NANFENG_NATIVE_DEPOSIT_REVISION_PROBE === '1') {
      await page.evaluate(`document.querySelector('[aria-label="修订结清金额分配"]')?.setAttribute('open', '')`);
      const allocationDeposit = await page.evaluate(`document.querySelector('[aria-label="修订结清金额分配"] select option:not([value=""])')?.value`);
      assert.equal(allocationDeposit, depositId);
      assert.equal(await choose('[aria-label="修订结清金额分配"] select', allocationDeposit), true);
      await waitPage(`document.querySelector('[aria-label="修订结清金额分配"]')?.innerText.includes('实际到账 102 USD')`);
      assert.equal(await fillMapping('input[aria-label="修订实际利息"]', '4'), true);
      assert.equal(await fillMapping('input[aria-label="修订税额"]', '2'), true);
      assert.equal(await fillMapping('input[aria-label="修订凭证依据"]', 'Synthetic corrected gross interest and tax'), true);
      await page.evaluate(`document.querySelector('[aria-label="修订结清金额分配"] input[type=checkbox]')?.click()`);
      await waitPage(`!![...document.querySelectorAll('[aria-label="修订结清金额分配"] button')].find(x=>x.textContent.includes('确认结清分配修订')&&!x.disabled)`);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="修订结清金额分配"] button')].find(x=>x.textContent.includes('确认结清分配修订'))?.click()`);
      await waitPage(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('结清金额分配修订历史 · 1 次')`);
      assert.match(await page.evaluate(`document.querySelector('[aria-label="定期存款"]')?.innerText ?? ''`), /实际利息 4 · 税额 2 · 扣费 0 · 净利息 2 USD/);
      const close = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
        `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],
        { windowsHide: true, encoding: 'utf8', timeout: 15000 });
      assert.equal(close.status, 0, close.stderr);
      await Promise.race([new Promise(resolve => child.once('exit', resolve)),
        new Promise((_, reject) => setTimeout(() => reject(new Error('native deposit window did not close')), 12000))]);
      page.close(); page = undefined;
      const reopenPort = await freeLocalPort();
      child = spawn(exe, [], { cwd: dirname(exe), stdio: 'ignore', env: {
        ...process.env, APPDATA: join(root, 'Roaming'), LOCALAPPDATA: join(root, 'Local'),
        NANFENG_FOUNDATION_PROBE_ROOT: root, WEBVIEW2_USER_DATA_FOLDER: join(root, 'WebView2'),
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${reopenPort}`,
      }});
      page = await connectPage((await waitForPage(reopenPort, child)).webSocketDebuggerUrl);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      await waitPage(`!!document.querySelector('input[placeholder="name@example.com"]')`);
      await waitPage('!document.querySelector(".identity-auth-main fieldset")?.disabled');
      assert.equal(await fill('input[placeholder="name@example.com"]', 'native-e2e@example.test'), true);
      assert.equal(await fill('input[placeholder="输入密码"]', password), true);
      await page.evaluate(`document.querySelector('.identity-auth-main form').requestSubmit()`);
      await waitPage('!!document.querySelector(".investment-workspace")');
      await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
      await waitPage(`!![...document.querySelectorAll('select[aria-label="当前账户"] option')].find(x=>x.textContent.includes('Synthetic deposit account'))`);
      const depositAccount = await page.evaluate(`[...document.querySelectorAll('select[aria-label="当前账户"] option')].find(x=>x.textContent.includes('Synthetic deposit account'))?.value`);
      assert.ok(depositAccount);
      assert.equal(await choose('select[aria-label="当前账户"]', depositAccount), true);
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitPage(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('合同到期日修订历史 · 1 次')`);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="定期存款"] .ledger-metric details')].find(x=>x.querySelector('summary')?.textContent.includes('合同到期日修订历史'))?.setAttribute('open','')`);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="定期存款"] .ledger-metric details')].find(x=>x.querySelector('summary')?.textContent.includes('结清金额分配修订历史'))?.setAttribute('open','')`);
      const depositAfterReopen = await page.evaluate(`document.querySelector('[aria-label="定期存款"]')?.innerText ?? ''`);
      assert.match(depositAfterReopen, /到期结清/);
      assert.match(depositAfterReopen, /原到期日.*2026-09-10.*当前到期日.*2026-09-12/s);
      assert.match(depositAfterReopen, /Synthetic amended bank contract/);
      assert.match(depositAfterReopen, /原利息 3.*原税额 1.*当前利息 4.*税额 2/s);
      assert.match(depositAfterReopen, /Synthetic corrected gross interest and tax/);
      assert.match(depositAfterReopen, /实际到账 102 USD/);
      assert.equal(await page.evaluate(`!!document.querySelector('[aria-label="修订合同到期日"]')`), false,
        'settled deposit must not offer another maturity revision');
      return;
    }
    await page.evaluate(`document.querySelector('details[aria-label="组合范围映射"]')?.setAttribute('open', '')`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="组合范围映射"] button')].find(x=>x.textContent.includes('读取全部可选账户与持仓'))?.click()`);
    await waitPage(`!![...document.querySelectorAll('[aria-label="组合范围映射"] label')].find(x=>x.textContent.includes('Synthetic deposit account'))?.querySelector('input[aria-label^="范围现金 "]:not(:disabled)')`);
    assert.equal(await fillMapping('input[aria-label="组合范围名称"]', 'Synthetic deposit scope'), true);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="组合范围映射"] label')].find(x=>x.textContent.includes('Synthetic deposit account'))?.querySelector('input[aria-label^="范围现金 "]')?.click()`);
    await waitPage(`[...document.querySelectorAll('[aria-label="组合范围映射"] label')].find(x=>x.textContent.includes('Synthetic deposit account'))?.querySelector('input[aria-label^="范围现金 "]')?.checked === true`);
    assert.equal(await fillMapping('input[aria-label="组合范围核对理由"]', 'Synthetic account ownership reviewed'), true);
    const scopeForm = await page.evaluate(`(() => {const root=document.querySelector('[aria-label="组合范围映射"]');return {name:root.querySelector('input[aria-label="组合范围名称"]')?.value,cash:[...root.querySelectorAll('input[aria-label^="范围现金 "]')].filter(x=>x.checked).length,reason:root.querySelector('input[aria-label="组合范围核对理由"]')?.value,disabled:[...root.querySelectorAll('button')].find(x=>x.textContent.includes('预览所选组合范围'))?.disabled}})()`);
    assert.deepEqual(scopeForm, {name:'Synthetic deposit scope',cash:1,reason:'Synthetic account ownership reviewed',disabled:false});
    await waitPage(`!![...document.querySelectorAll('[aria-label="组合范围映射"] button')].find(x=>x.textContent.includes('预览所选组合范围')&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="组合范围映射"] button')].find(x=>x.textContent.includes('预览所选组合范围')&&!x.disabled)?.click()`);
    await waitPage(`!!document.querySelector('[aria-label="组合范围确认预览"]')`);
    await page.evaluate(`document.querySelector('[aria-label="组合范围确认预览"] input[type=checkbox]')?.click()`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="组合范围确认预览"] button')].find(x=>x.textContent.includes('确认保存组合范围')&&!x.disabled)?.click()`);
    await waitPage(`!!document.querySelector('select[aria-label="已确认组合范围"]')?.value`);
    await page.evaluate(`document.querySelector('details[aria-label="范围收益分析"]')?.setAttribute('open', '')`);
    assert.equal(await fillMapping('input[aria-label="收益期初 UTC 日期时间"]', '2026-09-02T00:00'), true);
    await waitPage(`!![...document.querySelectorAll('[aria-label="范围收益分析"] button')].find(x=>x.textContent.includes('读取范围收益来源')&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] button')].find(x=>x.textContent.includes('读取范围收益来源')&&!x.disabled)?.click()`);
    await waitPage(`document.querySelectorAll('[aria-label="范围收益分析"] fieldset').length >= 2`);
    const allFlows = await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] fieldset')].map(x=>x.innerText)`);
    const depositFlows = allFlows.filter(x=>x.includes('定期存款'));
    assert.equal(depositFlows.length, 2, `native UI should expose both confirmed deposit cash roots for review: ${JSON.stringify(allFlows)}`);
    assert.ok(depositFlows.some(x=>x.includes('开户扣款') && x.includes('内部流')));
    assert.ok(depositFlows.some(x=>x.includes('结清回款') && x.includes('内部流')));
    for (let index = 1; index <= 2; index++) {
      assert.equal(await choose(`select[aria-label="现金流类别 ${index}"]`, 'settlement'), true);
      assert.equal(await fillMapping(`input[aria-label="现金流依据 ${index}"]`, `Synthetic deposit cash root ${index} reviewed`), true);
    }
    assert.equal(await fillMapping('input[aria-label="收益审阅说明"]', 'Synthetic cash-only deposit scope and cash roots reviewed'), true);
    await page.evaluate(`document.querySelector('input[aria-label="确认收益口径"]')?.click()`);
    await waitPage(`!![...document.querySelectorAll('[aria-label="范围收益分析"] button')].find(x=>x.textContent.includes('预览范围收益')&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] button')].find(x=>x.textContent.includes('预览范围收益')&&!x.disabled)?.click()`);
    await waitPage(`!!document.querySelector('[aria-label="预览范围收益"]')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="预览范围收益"]')?.innerText ?? ''`), /区间金额盈亏：2 USD/);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="预览范围收益"]')?.innerText ?? ''`), /外部净入金 0/);
    await page.evaluate(`document.querySelector('input[aria-label="确认冻结收益"]')?.click()`);
    await waitPage(`!![...document.querySelectorAll('[aria-label="范围收益分析"] button')].find(x=>x.textContent.includes('冻结范围收益')&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] button')].find(x=>x.textContent.includes('冻结范围收益')&&!x.disabled)?.click()`);
    await waitPage(`document.querySelector('[aria-label="范围收益分析"]')?.innerText.includes('收益冻结 ')`);
    if (process.env.NANFENG_NATIVE_TERM_INTEREST_PROBE === '1') {
      const frozenId = await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].find(x=>x.textContent.trim().startsWith('收益冻结 '))?.textContent.trim().replace('收益冻结 ','')`);
      assert.match(frozenId, /^[0-9a-f]{32}$/);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] details')].find(x=>x.querySelector('summary')?.textContent.trim()==='收益冻结 ${frozenId}')?.setAttribute('open','')`);
      assert.equal(await clickLedger('读取已结清定存净利息'), true);
      await waitPage(`document.querySelector('[aria-label="冻结的已结清定存净利息"]')?.textContent.includes('已证明定存净利息小计：2 USD')`);
      const close = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
        `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],
        {windowsHide:true,encoding:'utf8',timeout:15000});
      assert.equal(close.status, 0, close.stderr);
      await Promise.race([new Promise(resolve=>child.once('exit',resolve)),
        new Promise((_,reject)=>setTimeout(()=>reject(new Error('term interest window did not close')),12000))]);
      page.close(); page=undefined;
      const reopenPort=await freeLocalPort();
      child=spawn(exe,[],{cwd:dirname(exe),stdio:'ignore',env:{...process.env,APPDATA:join(root,'Roaming'),LOCALAPPDATA:join(root,'Local'),NANFENG_FOUNDATION_PROBE_ROOT:root,WEBVIEW2_USER_DATA_FOLDER:join(root,'WebView2'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${reopenPort}`}});
      page=await connectPage((await waitForPage(reopenPort,child)).webSocketDebuggerUrl);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      await waitPage(`!!document.querySelector('input[placeholder="name@example.com"]') && !document.querySelector('.identity-auth-main fieldset')?.disabled`);
      assert.equal(await fill('input[placeholder="name@example.com"]','native-e2e@example.test'),true);
      assert.equal(await fill('input[placeholder="输入密码"]',password),true);
      await page.evaluate(`document.querySelector('.identity-auth-main form').requestSubmit()`);
      await waitPage(`!!document.querySelector('.investment-workspace')`);
      await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
      await waitPage(`!!document.querySelector('select[aria-label="已确认组合范围"] option:not([value=""])')`);
      const exactHistory=`[...document.querySelectorAll('[aria-label="范围收益分析"] summary')].some(x=>x.textContent.trim()==='收益冻结 ${frozenId}')`;
      for(let attempt=0; attempt<3 && !await page.evaluate(exactHistory); attempt++) {
        await waitPage(`!![...document.querySelectorAll('[aria-label="范围收益分析"] button')].find(x=>x.textContent.trim()==='读取收益冻结历史'&&!x.disabled)`);
        assert.equal(await clickLedger('读取收益冻结历史'),true);
        await new Promise(resolve=>setTimeout(resolve,1000));
      }
      await waitPage(exactHistory);
      await page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] details')].find(x=>x.querySelector('summary')?.textContent.trim()==='收益冻结 ${frozenId}')?.setAttribute('open','')`);
      assert.equal(await clickLedger('读取已结清定存净利息'),true);
      await waitPage(`document.querySelector('[aria-label="冻结的已结清定存净利息"]')?.textContent.includes('已证明定存净利息小计：2 USD')`);
      return;
    }
    await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
    await waitPage(`document.querySelector('[aria-label="数据源与账户状态"]')?.innerText.includes("synthetic.csv")`);
    await waitPage(`document.querySelector('[aria-label="数据源与账户状态"]')?.innerText.includes("南方")`);
    const sourcesBeforeReceipt = await page.evaluate(`document.querySelector('[aria-label="数据源与账户状态"]')?.innerText ?? ''`);
    assert.match(sourcesBeforeReceipt, /本地账户\s*2\s*个/);
    assert.match(sourcesBeforeReceipt, /已加载来源\s*1\s*份 · 当前目录已读完/);
    assert.match(sourcesBeforeReceipt, /南方.*未连接.*未验证/);
    assert.match(sourcesBeforeReceipt, /仅归档状态已知 · 待核对确认回执/);
    assert.equal(await page.evaluate(`(() => { const button=[...document.querySelectorAll('[aria-label="数据源与账户状态"] button')].find(x=>x.textContent.trim()==='核对确认回执'&&!x.disabled); button?.click(); return !!button; })()`),true);
    await waitPage(`document.querySelector('[aria-label="数据源与账户状态"]')?.innerText.includes("已确认 · 导入 1 条")`);
    await page.evaluate(`document.querySelector('input[aria-label="确认隐藏会丢弃未保存草稿"]')?.click()`);
    assert.equal(await page.evaluate(`(() => { const button = [...document.querySelectorAll('[aria-label="隐私与显示"] button')].find(x => x.textContent.includes('隐藏财务内容')); if (!button || button.disabled) return false; button.click(); return true; })()`), true);
    await waitPage(`document.querySelector('[aria-label="隐私与显示"]')?.innerText.includes("已保存：财务视图")`);
    await page.evaluate(`document.querySelector('button[aria-label="投资终端"]')?.click()`);
    await waitPage(`!!document.querySelector('.workspace-privacy-curtain')`);
    assert.equal(await page.evaluate(`!!document.querySelector('.ledger-shell')`), false, 'hidden finance must not remain in the WebView DOM');
    const close = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
      `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],
      { windowsHide: true, encoding: 'utf8', timeout: 5000 });
    assert.equal(close.status, 0, close.stderr);
    await Promise.race([
      new Promise(resolve => child.once('exit', resolve)),
      new Promise((_, reject) => setTimeout(() => reject(new Error('native window did not close')), 7000)),
    ]);
    page.close(); page = undefined;
    const reopenPort = await freeLocalPort();
    child = spawn(exe, [], {
      cwd: dirname(exe), stdio: 'ignore',
      env: { ...process.env, APPDATA: join(root, 'Roaming'), LOCALAPPDATA: join(root, 'Local'),
        NANFENG_FOUNDATION_PROBE_ROOT: root, WEBVIEW2_USER_DATA_FOLDER: join(root, 'WebView2'),
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${reopenPort}` },
    });
    page = await connectPage((await waitForPage(reopenPort, child)).webSocketDebuggerUrl);
    await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      await waitPage(`!!document.querySelector('input[placeholder="name@example.com"]')`);
    await waitPage('!document.querySelector(".identity-auth-main fieldset")?.disabled');
    assert.equal(await fill('input[placeholder="name@example.com"]', 'native-e2e@example.test'), true);
    assert.equal(await fill('input[placeholder="输入密码"]', password), true);
    await page.evaluate(`document.querySelector('.identity-auth-main form').requestSubmit()`);
    await waitPage('!!document.querySelector(".investment-workspace")');
    await waitPage(`!!document.querySelector('.workspace-privacy-curtain')`);
    assert.equal(await page.evaluate(`!!document.querySelector('.ledger-shell')`), false, 'privacy preference must survive app restart');
    await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
    await waitPage(`!![...document.querySelectorAll('[aria-label="隐私与显示"] button')].find(x => x.textContent.includes('显示财务内容') && !x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="隐私与显示"] button')].find(x => x.textContent.includes('显示财务内容'))?.click()`);
    await waitPage(`document.querySelector('[aria-label="隐私与显示"]')?.innerText.includes("已保存：当前身份")`);
    await page.evaluate(`document.querySelector('button[aria-label="首页"]')?.click()`);
    await waitPage(`document.querySelector('[aria-label="首页真实组合汇总"]')?.innerText.includes('账本范围估算总值：1002 USD')`);
    const stockAccount = await page.evaluate(`[...document.querySelectorAll('select[aria-label="当前账户"] option')].find(x=>x.textContent.includes('Synthetic USD account'))?.value`);
    assert.ok(stockAccount);
    assert.equal(await choose('select[aria-label="当前账户"]', stockAccount), true);
    await waitPage(`document.querySelector('[aria-label="当前账本"]')?.innerText.includes("AAPL")`);
    const position = await page.evaluate(`[...document.querySelectorAll('[aria-label="当前账本"] tbody tr')].find(row => row.textContent.includes('AAPL'))?.innerText ?? ''`);
    assert.match(position, /AAPL\s+2\s+0/);
    await page.evaluate(`document.querySelector('button[aria-label="市场观察台"]')?.click()`);
    await waitPage(`document.querySelector('[aria-label="市场线索候选"]')?.innerText.includes('Synthetic earnings signal')`);
    assert.match(await page.evaluate(`document.querySelector('.market-insight-card')?.innerText ?? ''`), /验证中/);
    await page.evaluate(`document.querySelector('.market-insight-card details:last-of-type')?.setAttribute('open','')`);
    assert.match(await page.evaluate(`document.querySelector('.market-insight-card')?.innerText ?? ''`), /Check original filing and a contrary source before research/);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="线索原文关联"]')?.innerText ?? ''`), /Synthetic earnings signal.*原报告/s);
    await page.evaluate(`document.querySelector('button[aria-label="公司研究"]')?.click()`);
    await waitPage(`!!document.querySelector('select[aria-label="研究证券"]')`);
    await page.evaluate(`(() => {const s=document.querySelector('select[aria-label="研究证券"]');const option=[...s.options].find(o=>o.value);Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(s,option.value);s.dispatchEvent(new Event('change',{bubbles:true}))})()`);
    await waitPage(`!![...document.querySelectorAll('select[aria-label="已有研究"] option')].find(x=>x.textContent.includes('Synthetic revised human thesis'))`);
    await waitPage(`!![...document.querySelectorAll('select[aria-label="按证据来源筛选研究"] option')].find(x=>x.textContent.includes('https://example.test/investor-relations'))`);
    const researchSource = await page.evaluate(`[...document.querySelectorAll('select[aria-label="按证据来源筛选研究"] option')].find(x=>x.textContent.includes('https://example.test/investor-relations'))?.value`);
    assert.equal(researchSource,'url:https://example.test/investor-relations');
    assert.equal(await choose('select[aria-label="按证据来源筛选研究"]',researchSource),true);
    assert.match(await page.evaluate(`document.querySelector('select[aria-label="已有研究"]')?.innerText ?? ''`),/Synthetic revised human thesis/);
    assert.equal(await fillInsight('input[aria-label="筛选已有研究"]','no-match'),true);
    await waitPage(`document.querySelector('[aria-label="本地研究证据链"]')?.innerText.includes('没有匹配的研究')`);
    assert.equal(await fillInsight('input[aria-label="筛选已有研究"]',''),true);
    await waitPage(`!![...document.querySelectorAll('select[aria-label="已有研究"] option')].find(x=>x.textContent.includes('Synthetic revised human thesis'))`);
    const savedStudy = await page.evaluate(`[...document.querySelectorAll('select[aria-label="已有研究"] option')].find(x=>x.textContent.includes('Synthetic revised human thesis'))?.value`);
    assert.ok(savedStudy);
    assert.equal(await choose('select[aria-label="已有研究"]', savedStudy),true);
    await waitPage(`document.querySelector('[aria-label="本地研究证据链"]')?.innerText.includes('正式版本 2 · 待重评证据 0')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="本地研究证据链"]')?.textContent ?? ''`), /Synthetic revenue excerpt/);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="本地研究证据链"]')?.textContent ?? ''`), /Synthetic cost pressure excerpt/);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="本地研究证据链"]')?.textContent ?? ''`), /Synthetic corrected revenue excerpt/);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="本地研究证据链"]')?.textContent ?? ''`), /Synthetic human thesis/);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="本地研究证据链"]')?.textContent ?? ''`), /正式版本 1 · Synthetic human thesis/);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="本地研究证据链"]')?.textContent ?? ''`), /正式版本 2 · Synthetic revised human thesis/);
    await page.evaluate(`document.querySelector('[aria-label="研究证据来源摘要"]')?.closest('details')?.setAttribute('open','')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="研究证据来源摘要"]')?.innerText ?? ''`), /支持 1 条 · 反证 1 条 · 中性 0 条/);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="研究证据来源摘要"]')?.innerText ?? ''`), /登记原报告来源 1 组/);
    await page.evaluate(`(() => {const details=[...document.querySelectorAll('details')].find(x=>x.querySelector(':scope > summary')?.textContent.includes('原报告、证据及候选原始事实'));if(details){details.open=true;const original=details.querySelector('details');if(original)original.open=true}})()`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="本地研究证据链"]')?.innerText ?? ''`), /investor-relations/);
    assert.equal(await page.evaluate(`(() => {const d=[...document.querySelectorAll('[aria-label="本地研究证据链"] details')].find(x=>x.querySelector(':scope > summary')?.textContent===${JSON.stringify(`evidence · ${correctedEvidenceId}`)});if(!d)return false;d.open=true;const preview=d.querySelector(${JSON.stringify(`details[aria-label="研究正文 ${correctedEvidenceId}"]`)});if(!preview)return false;preview.open=true;return true})()`),true);
    await waitPage(`document.querySelector(${JSON.stringify(`[aria-label="研究正文内容 ${correctedEvidenceId}"] mark`)})?.textContent==='revenue grew 10%'`);
    assert.ok((await page.evaluate(`document.querySelector(${JSON.stringify(`[aria-label="研究正文内容 ${correctedEvidenceId}"]`)})?.innerText ?? ''`)).includes(`纠错关联：${revenueEvidenceId}`));
    const publishedResearch = await page.evaluate(`(() => {const d=[...document.querySelectorAll('[aria-label="本地研究证据链"] details')].find(x=>x.querySelector(':scope > summary')?.textContent.startsWith('正式版本 2 · Synthetic revised human thesis'));if(!d)return null;return JSON.parse(d.querySelector(':scope > pre').textContent).id})()`);
    assert.ok(publishedResearch);
    assert.equal(await page.evaluate(`(() => {const d=[...document.querySelectorAll('[aria-label="本地研究证据链"] details')].find(x=>x.querySelector(':scope > summary')?.textContent.startsWith('正式版本 2 · Synthetic revised human thesis'));const button=[...d?.querySelectorAll('button')??[]].find(x=>x.textContent.includes('引用此正式版本写入投资日志'));if(!button)return false;button.click();return true})()`),true);
    await waitPage(`document.querySelector('[aria-label="正式研究进入投资日志"]')?.innerText.includes(${JSON.stringify(publishedResearch)})`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="正式研究进入投资日志"] button')].find(x=>x.textContent.includes('引用此正式研究建立决定草稿'))?.click()`);
    await waitPage(`document.querySelector('[aria-label="类型化投资决定"]')?.innerText.includes('已核对并引用指定正式研究版本')`);
    assert.equal(await page.evaluate(`document.querySelector(${JSON.stringify(`input[aria-label="决定引用研究 ${publishedResearch}"]`)})?.checked`),true);
    const decisionAccount = await page.evaluate(`[...document.querySelectorAll('select[aria-label="决定账户"] option')].find(x=>x.textContent.includes('Synthetic USD account'))?.value`);
    assert.ok(decisionAccount);
    assert.equal(await choose('select[aria-label="决定账户"]',decisionAccount),true);
    await waitPage(`!!document.querySelector('select[aria-label="决定上市线"] option:not([value=""])')`);
    const decisionListing = await page.evaluate(`document.querySelector('select[aria-label="决定上市线"] option:not([value=""])')?.value`);
    assert.ok(decisionListing);
    assert.equal(await choose('select[aria-label="决定上市线"]',decisionListing),true);
    assert.equal(await choose('select[aria-label="投资动作"]','watch'),true);
    for(const [label,value] of [
      ['决定标题','Synthetic research watch decision'],['计划量值缺失或不适用说明','Observe only; no trade quantity or price planned'],
      ['决定理由','Revised thesis requires a new filing'],['核心假设','Revenue and cost source remains comparable'],
      ['最大风险','Cost growth exceeds revenue growth'],['逻辑失效条件','Next filing contradicts revenue growth'],
      ['替代方案','Keep the existing position unchanged'],['机会成本','Delay a new purchase'],
      ['未来验证指标','Revenue and operating cost lines'],['本版决定记录原因','Initial decision based on frozen research v2'],
    ])assert.equal(await fillInsight(`textarea[aria-label="${label}"]`,value),true);
    assert.equal(await fillInsight('input[aria-label="快照UTC时差小时"]','0'),true);
    await waitPage(`!![...document.querySelectorAll('[aria-label="类型化投资决定"] button')].find(x=>x.textContent==='预览类型化决定'&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="类型化投资决定"] button')].find(x=>x.textContent==='预览类型化决定'&&!x.disabled)?.click()`);
    await waitPage(`document.querySelector('[aria-label="类型化决定预览"]')?.innerText.includes(${JSON.stringify(publishedResearch)})`);
    await page.evaluate(`document.querySelector('input[aria-label="确认类型化决定"]')?.click()`);
    await waitPage(`!![...document.querySelectorAll('[aria-label="类型化决定预览"] button')].find(x=>x.textContent==='确认保存投资决定'&&!x.disabled)`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="类型化决定预览"] button')].find(x=>x.textContent==='确认保存投资决定'&&!x.disabled)?.click()`);
    await waitPage(`document.querySelector('[aria-label="类型化投资决定"]')?.innerText.includes('已保存人工决定并重读精确版本')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="类型化决定历史"]')?.textContent ?? ''`),/Synthetic research watch decision/);
    const savedDecisionId = await page.evaluate(`document.querySelector('[aria-label="类型化决定历史"] details[aria-label^="决定版本 "]')?.getAttribute('aria-label')?.slice('决定版本 '.length)`);
    assert.ok(savedDecisionId);
    const tradeInstrument = await page.evaluate(`[...document.querySelectorAll('select[aria-label="决定证券"] option')].find(x=>x.textContent==='AAPL')?.value`);
    assert.ok(tradeInstrument);
    assert.equal(await choose('select[aria-label="决定账户"]',decisionAccount),true);
    assert.equal(await choose('select[aria-label="决定证券"]',tradeInstrument),true);
    await waitPage(`!![...document.querySelectorAll('select[aria-label="决定上市线"] option:not([value=""])')].find(x=>x.textContent.includes('USD'))`);
    const tradeListing = await page.evaluate(`[...document.querySelectorAll('select[aria-label="决定上市线"] option:not([value=""])')].find(x=>x.textContent.includes('USD'))?.value`);
    assert.equal(await choose('select[aria-label="决定上市线"]',tradeListing),true);
    for(const [label,value] of [
      ['计划价格','100'],['计划数量','2'],['计划成交金额（不含费税）','200'],
      ['决定标题','Synthetic AAPL buy decision'],['计划量值缺失或不适用说明','目标仓位比例不适用：事后导入成交，缺少决定时点组合市值'],['决定理由','Retrospective record for imported synthetic trade'],
      ['核心假设','Source CSV identifies the confirmed trade'],['最大风险','Original decision timing is not proven'],
      ['逻辑失效条件','Imported trade evidence is corrected'],['替代方案','Keep cash uninvested'],
      ['机会成本','Cash was unavailable after purchase'],['未来验证指标','Recheck exact trade and source'],
      ['本版决定记录原因','Explicit retrospective human record'],
    ])assert.equal(await fillInsight(`${['计划价格','计划数量','计划成交金额（不含费税）'].includes(label)?'input':'textarea'}[aria-label="${label}"]`,value),true);
    assert.equal(await fillInsight('input[aria-label="快照UTC时差小时"]','0'),true);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="类型化投资决定"] button')].find(x=>x.textContent==='预览类型化决定'&&!x.disabled)?.click()`);
    await waitPage(`document.querySelector('[aria-label="类型化决定预览"]')?.innerText.includes('Synthetic AAPL buy decision')`);
    await page.evaluate(`document.querySelector('input[aria-label="确认类型化决定"]')?.click()`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="类型化决定预览"] button')].find(x=>x.textContent==='确认保存投资决定'&&!x.disabled)?.click()`);
    await waitPage(`document.querySelector('[aria-label="类型化决定历史"]')?.innerText.includes('Synthetic AAPL buy decision')`);
    const tradeDecisionId = await page.evaluate(`[...document.querySelectorAll('[aria-label="类型化决定历史"] details[aria-label^="决定版本 "]')].find(x=>x.textContent.includes('Synthetic AAPL buy decision'))?.getAttribute('aria-label')?.slice('决定版本 '.length)`);
    assert.ok(tradeDecisionId);
    assert.equal(await page.evaluate(`(() => {const d=document.querySelector(${JSON.stringify(`[aria-label="决定版本 ${tradeDecisionId}"]`)});const b=[...d.querySelectorAll('button')].find(x=>x.textContent==='读取可关联规范成交');if(!b)return false;b.click();return true})()`),true);
    await waitPage(`!!document.querySelector('input[aria-label^="选择规范成交 "]')`);
    const linkedTradeId = await page.evaluate(`document.querySelector('input[aria-label^="选择规范成交 "]')?.getAttribute('aria-label')?.slice('选择规范成交 '.length)`);
    assert.ok(linkedTradeId);
    await page.evaluate(`document.querySelector(${JSON.stringify(`input[aria-label="选择规范成交 ${linkedTradeId}"]`)})?.click()`);
    await page.evaluate(`document.querySelector('input[aria-label="确认事后成交关联"]')?.click()`);
    assert.equal(await fillInsight('textarea[aria-label="规范成交关联理由"]','Explicit retrospective association to exact imported CSV trade'),true);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="类型化投资决定"] button')].find(x=>x.textContent==='预览规范成交关联'&&!x.disabled)?.click()`);
    await waitPage(`document.querySelector('[aria-label="规范成交关联预览"]')?.innerText.includes(${JSON.stringify(linkedTradeId)})`);
    await page.evaluate(`document.querySelector('input[aria-label="确认规范成交关联"]')?.click()`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="规范成交关联预览"] button')].find(x=>x.textContent==='确认保存成交关联'&&!x.disabled)?.click()`);
    await waitPage(`document.querySelector(${JSON.stringify(`[aria-label="决定版本 ${tradeDecisionId}"]`)})?.textContent.includes('当前有效关联数量 2')`);
    const closeDecisionWindow = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
      `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],
      { windowsHide: true, encoding: 'utf8', timeout: 5000 });
    assert.equal(closeDecisionWindow.status,0,closeDecisionWindow.stderr);
    await Promise.race([
      new Promise(resolve => child.once('exit', resolve)),
      new Promise((_, reject) => setTimeout(() => reject(new Error('decision native window did not close')), 7000)),
    ]);
    page.close(); page = undefined;
    const decisionPort = await freeLocalPort();
    child = spawn(exe, [], {
      cwd: dirname(exe), stdio: 'ignore',
      env: { ...process.env, APPDATA: join(root, 'Roaming'), LOCALAPPDATA: join(root, 'Local'),
        NANFENG_FOUNDATION_PROBE_ROOT: root, WEBVIEW2_USER_DATA_FOLDER: join(root, 'WebView2'),
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${decisionPort}` },
    });
    page = await connectPage((await waitForPage(decisionPort, child)).webSocketDebuggerUrl);
    await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
      await waitPage(`!!document.querySelector('input[placeholder="name@example.com"]')`);
    await waitPage('!document.querySelector(".identity-auth-main fieldset")?.disabled');
    assert.equal(await fill('input[placeholder="name@example.com"]','native-e2e@example.test'),true);
    assert.equal(await fill('input[placeholder="输入密码"]',password),true);
    await page.evaluate(`document.querySelector('.identity-auth-main form').requestSubmit()`);
    await waitPage('!!document.querySelector(".investment-workspace")');
    await page.evaluate(`document.querySelector('button[aria-label="投资日志与会议"]')?.click()`);
    await waitPage(`!!document.querySelector('[aria-label="类型化投资决定"]')`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="类型化投资决定"] button')].find(x=>x.textContent==='读取决定与执行关联')?.click()`);
    await waitPage(`document.querySelector(${JSON.stringify(`[aria-label="决定版本 ${savedDecisionId}"]`)})?.textContent.includes('Synthetic research watch decision')`);
    assert.ok((await page.evaluate(`document.querySelector(${JSON.stringify(`[aria-label="决定版本 ${savedDecisionId}"]`)})?.textContent ?? ''`)).includes(publishedResearch));
    const reopenedTradeDecision = await page.evaluate(`document.querySelector(${JSON.stringify(`[aria-label="决定版本 ${tradeDecisionId}"]`)})?.textContent ?? ''`);
    assert.match(reopenedTradeDecision,/当前有效关联数量 2/);
    assert.ok(reopenedTradeDecision.includes(linkedTradeId));
    await page.evaluate(`(() => {const d=document.querySelector(${JSON.stringify(`[aria-label="决定版本 ${savedDecisionId}"]`)});d.open=true;const source=d.querySelector('[aria-label="决定冻结研究证据"] details');if(source)source.open=true})()`);
    assert.equal(await page.evaluate(`(() => {const button=[...document.querySelectorAll(${JSON.stringify(`[aria-label="决定版本 ${savedDecisionId}"] button`)})].find(x=>x.textContent==='在公司研究打开此正式版本');if(!button)return false;button.click();return true})()`),true);
    await waitPage(`document.querySelector('[aria-label="冻结研究版本交接"]')?.innerText.includes(${JSON.stringify(publishedResearch)})`);
    await page.evaluate(`[...document.querySelectorAll('[aria-label="冻结研究版本交接"] button')].find(x=>x.textContent==='读取此冻结研究版本')?.click()`);
    await waitPage(`document.querySelector('[aria-label="本地研究证据链"]')?.innerText.includes('正式版本 2 · 待重评证据 0')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="本地研究证据链"]')?.textContent ?? ''`),/Synthetic revised human thesis/);
    await page.evaluate(`document.querySelector('button[aria-label="组合"]')?.click()`);
    const depositAccount = await page.evaluate(`[...document.querySelectorAll('select[aria-label="当前账户"] option')].find(x=>x.textContent.includes('Synthetic deposit account'))?.value`);
    assert.ok(depositAccount);
    assert.equal(await choose('select[aria-label="当前账户"]', depositAccount), true);
    await waitPage(`document.querySelector('[aria-label="定期存款"]')?.innerText.includes('到期结清')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="定期存款"]')?.innerText ?? ''`), /净利息 2 USD/);
    await page.evaluate(`document.querySelector('[aria-label="范围收益分析"]')?.setAttribute('open','')`);
    assert.equal(await page.evaluate(`(() => {const button=[...document.querySelectorAll('[aria-label="范围收益分析"] button')].find(x=>x.textContent.trim()==='读取收益冻结历史'&&!x.disabled);button?.click();return !!button})()`),true);
    await waitPage(`document.querySelector('[aria-label="范围收益分析"]')?.innerText.includes('收益冻结 ')`);
    await page.evaluate(`document.querySelector('[aria-label="范围收益分析"] details')?.setAttribute('open', '')`);
    assert.match(await page.evaluate(`document.querySelector('[aria-label="冻结范围收益"]')?.innerText ?? ''`), /区间金额盈亏：2 USD/);
    const closeReopened = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
      `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],
      { windowsHide: true, encoding: 'utf8', timeout: 5000 });
    assert.equal(closeReopened.status, 0, closeReopened.stderr);
    await Promise.race([
      new Promise(resolve => child.once('exit', resolve)),
      new Promise((_, reject) => setTimeout(() => reject(new Error('reopened native window did not close')), 7000)),
    ]);
  } finally {
    page?.close();
    if (child.exitCode === null && child.signalCode === null) {
      const exited = new Promise(resolve => child.once('exit', resolve));
      child.kill();
      await Promise.race([exited, new Promise(resolve => setTimeout(resolve, 5000))]);
    }
    // The root can remain locked by WebView2 on Windows. Its synthetic keys must
    // still be released, or repeated runs eventually exhaust Credential Manager.
    const syntheticIds = syntheticVaultKeyIds(root);
    console.warn(`Native UI test cleanup discovered ${syntheticIds.length} synthetic vault keys`);
    removeSyntheticKeys(syntheticIds);
    try { rmSync(root, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 }); }
    catch { console.warn(`Synthetic UI test root retained because Windows denied cleanup: ${root}`); }
  }
});
