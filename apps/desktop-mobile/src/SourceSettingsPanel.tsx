import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import { useEffect, useRef, useState } from 'react';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import { fundPlatformNames, type FundView } from './FundPanel';
import type { CashCheck, FileSummary } from './FileFlow';
import {hasExplicitFileReceiptState} from './FileFlow';
import type { Account, LedgerResponse } from './Ledger';
import './source-settings.css';

type ReceiptStatus = { state: 'loading' | 'confirmed' | 'archived' | 'error'; imported?: number; skipped?: number;
  checks?: CashCheck[]; checksError?: boolean };

/** One read-only view of the current identity vault; a saved file is never a live connection. */
export function SourceSettingsPanel({ active, unlocked, accounts, files, request, onOpenAccounts, onOpenFile, onOpenFunds }: {
  active: boolean;
  unlocked: boolean;
  accounts: Account[];
  files: FileSummary[];
  request: (operation: Record<string, unknown>) => Promise<LedgerResponse>;
  onOpenAccounts?: () => void;
  onOpenFile?: (fileId: string) => void;
  onOpenFunds?: () => void;
}) {
  const requestRef = useRef(request);
  requestRef.current = request;
  const [funds, setFunds] = useState<FundView['platforms'] | null>(null);
  const [fundState, setFundState] = useState<'idle' | 'loading' | 'ready' | 'error'>('idle');
  const fundRead = useRef(0);
  const [receipts, setReceipts] = useState<Record<string, ReceiptStatus>>({});
  const receiptGeneration = useRef(0);
  const receiptReads = useRef<Record<string, number>>({});
  const [olderFiles, setOlderFiles] = useState<FileSummary[]>([]);
  const [hasMoreFiles, setHasMoreFiles] = useState(files.length === 20);
  const [olderState, setOlderState] = useState<'idle' | 'loading' | 'error'>('idle');
  const olderRead = useRef(0);
  const firstPageKey = files.map(file => `${file.id}:${file.raw_sha256}:${file.parser}`).join('|');
  const loadedFiles = [...files, ...olderFiles.filter(file => !files.some(recent => recent.id === file.id))];
  const loadedFilesRef = useRef(loadedFiles);
  loadedFilesRef.current = loadedFiles;
  useEffect(() => {
    receiptGeneration.current++;
    receiptReads.current = {};
    olderRead.current++;
    setOlderFiles([]);
    setHasMoreFiles(files.length === 20);
    setOlderState('idle');
    setReceipts({});
    return () => { olderRead.current++; receiptGeneration.current++; };
  }, [firstPageKey]);

  async function loadOlderFiles() {
    if (olderState === 'loading' || !hasMoreFiles) return;
    const read = ++olderRead.current;
    setOlderState('loading');
    try {
      const result = await requestRef.current({ action: 'file_sources', offset: loadedFiles.length });
      if (read !== olderRead.current) return;
      const page = result.file_page;
      if (!Array.isArray(page) || page.length > 20 || page.some(file => !file.id || loadedFiles.some(existing => existing.id === file.id))
        || new Set(page.map(file => file.id)).size !== page.length) throw new Error('来源分页回执与当前目录不一致');
      setOlderFiles(current => [...current, ...page]);
      setHasMoreFiles(page.length === 20);
      setOlderState('idle');
    } catch {
      if (read === olderRead.current) setOlderState('error');
    }
  }

  async function loadFunds() {
    const read = ++fundRead.current;
    setFundState('loading');
    try {
      const result = await requestRef.current({ action: 'fund_view' });
      if (read !== fundRead.current) return;
      if (!result.fund_view) throw new Error('未取得基金平台状态回执');
      setFunds(result.fund_view.platforms);
      setFundState('ready');
    } catch {
      if (read === fundRead.current) { setFunds(null); setFundState('error'); }
    }
  }
  useEffect(() => {
    if (!active || !unlocked) return;
    void loadFunds();
    return () => { fundRead.current++; };
  }, [active, unlocked]);

  async function checkReceipt(file: FileSummary) {
    const generation = receiptGeneration.current;
    const read = (receiptReads.current[file.id] ?? 0) + 1;
    receiptReads.current[file.id] = read;
    const current = () => generation === receiptGeneration.current && receiptReads.current[file.id] === read
      && loadedFilesRef.current.some(item => item.id === file.id && item.raw_sha256 === file.raw_sha256 && item.parser === file.parser);
    setReceipts(current => ({ ...current, [file.id]: { state: 'loading' } }));
    try {
      const result = await requestRef.current({ action: 'file_receipt', file_id: file.id });
      if (!current()) return;
      if (!hasExplicitFileReceiptState(result)) throw new Error('未取得完整确认回执状态');
      const receipt = result.file_receipt;
      if (receipt && receipt.file_id !== file.id) throw new Error('确认回执与来源不匹配');
      let checks: CashCheck[] = [];
      let checksError = false;
      if (receipt) {
        try {
          const reports = (await requestRef.current({ action: 'cash_reports' })).cash_reports;
          if (!current()) return;
          if (!Array.isArray(reports)) throw new Error('未取得来源现金核对记录');
          checks = reports.filter(report => report.file_id === file.id && report.raw_sha256 === file.raw_sha256);
        } catch { checksError = true; }
      }
      if (!current()) return;
      setReceipts(previous => ({ ...previous, [file.id]: receipt ? {
        state: 'confirmed',
        imported: receipt.commits.reduce((n, commit) => n + commit.imported.length, 0),
        skipped: receipt.commits.reduce((n, commit) => n + commit.skipped.length, 0),
        checks, checksError,
      } : { state: 'archived' } }));
    } catch {
      if (current()) setReceipts(previous => ({ ...previous, [file.id]: { state: 'error' } }));
    }
  }

  return <section className="settings-card source-settings workspace-form-layout" aria-label="数据源与账户状态">
    <WorkspaceContentHeading icon="file" title="数据源与账户"/>
    {!unlocked ? <p>当前身份财务库未打开；先解锁，才能读取账户和来源状态。</p> : <>
      <WorkspaceRecordFields rows={[["本地账户",`${accounts.length} 个`],["已加载来源",`${loadedFiles.length} 份${hasMoreFiles ? ' · 可能还有更早来源' : ' · 当前目录已读完'}`]]}/>
      <details className="source-settings-explanation"><summary>归档与确认口径</summary><p className="hint">归档、确认导入与外部连接是不同状态。已归档文件不会自动变成持仓；实时券商连接尚未接通，不收集交易密码。</p>
      <p className="hint">此处核对整文件导入回执；现金明细的独立确认不在此状态中，请打开原来源核对。</p></details>
      {accounts.length > 0 && <p className="hint">账户：{accounts.map(item => `${item.label} · ${item.currency}`).join('；')}</p>}
      <details open><summary>本机文件来源 · 已加载 {loadedFiles.length} 份</summary>
        {!loadedFiles.length && <p>暂无来源文件。可在资产中导入文件，先审阅再确认。</p>}
        {loadedFiles.map(file => {
          const receipt = receipts[file.id];
          return <div className="source-settings-row" key={file.id}>
            <div className="source-settings-file"><strong>{file.name}</strong><small>{file.groups.length} 个来源分组</small><span className="source-receipt-state" role="status">{receipt?.state === 'confirmed' ? `已确认 · 导入 ${receipt.imported} 条 · 跳过 ${receipt.skipped} 条` : receipt?.state === 'archived' ? '已归档 · 未查得整文件确认回执' : receipt?.state === 'error' ? '确认状态读取失败；可重试' : receipt?.state === 'loading' ? '正在读取确认回执…' : '已归档 · 整文件确认回执待核对'}</span>
            </div>
            <WorkspaceFormActions>
            {onOpenFile && <button type="button" aria-label={`打开来源 ${file.name}`} onClick={() => onOpenFile(file.id)}>打开此来源并核对</button>}
            <button type="button" disabled={receipt?.state === 'loading'} onClick={() => void checkReceipt(file)}>核对确认回执</button>
            </WorkspaceFormActions>
            <details className="source-settings-record"><summary>来源标识与历史核对</summary>
              <WorkspaceRecordFields rows={[["来源格式",file.parser],["来源标识",file.id],["原件指纹",file.raw_sha256]]}/>
              {receipt?.state === 'confirmed' ? (receipt.checksError ? <p role="alert">历史现金核对读取失败；可重新核对回执</p> : receipt.checks?.length ? <div><p>以下是历史核对结果，不代表当前余额；账户、来源或账本变更后需重新核对。</p>{receipt.checks.map((check, index) => <p key={`${check.account}:${index}`}>历史现金核对 · {accounts.find(item => item.id === check.account)?.label ?? check.account} · {check.currency} · {check.status.derived ?? '不可确定'} · {check.status.status === 'matched' ? '相符' : check.status.status === 'difference' ? `差额 ${check.status.difference}` : `未知：${check.status.reason}`} · 截止 {new Date(check.cutoff_ms).toLocaleString()} · {check.source}</p>)}</div> : <p>尚无历史现金核对记录；可到投资终端按来源核对。</p>) : <p>请先核对确认回执，再查看历史现金核对记录。</p>}
            </details>
          </div>;
        })}
        {hasMoreFiles && <WorkspaceFormActions><button type="button" disabled={olderState === 'loading'} onClick={() => void loadOlderFiles()}>读取更早来源</button></WorkspaceFormActions>}
        {olderState === 'loading' && <p role="status">正在读取更早来源…</p>}
        {olderState === 'error' && <p role="alert">更早来源读取失败或目录已变化；可重试读取，不把当前已加载数量当作总数。</p>}
      </details>
      {onOpenAccounts && <WorkspaceFormActions><button type="button" onClick={onOpenAccounts}>管理账户与文件</button></WorkspaceFormActions>}
      <div className="source-settings-funds"><h3>基金平台 · 本地配置与外部能力</h3>
        {fundState === 'loading' && <p role="status">正在读取五平台本地状态…</p>}
        {fundState === 'error' && <><p role="alert">基金状态读取失败，不能视为未配置。</p><WorkspaceFormActions><button type="button" onClick={() => void loadFunds()}>重试读取基金状态</button></WorkspaceFormActions></>}
        {fundState === 'ready' && funds?.map(item => <p key={item.platform}>{fundPlatformNames[item.platform] ?? item.platform} · {item.configured ? '已配置' : '未配置'} · {item.enabled ? '本地导入已启用' : '本地导入未启用'} · {item.connected ? '已连接' : '未连接'} · {item.verified ? '已验证' : '未验证'}</p>)}
        {onOpenFunds && <WorkspaceFormActions><button type="button" onClick={onOpenFunds}>前往资产中的基金</button></WorkspaceFormActions>}
      </div>
    </>}
  </section>;
}
