import { useEffect, useRef, useState } from 'react';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import './database-health-layout.css';

type Health = { schema: string; checked_ms: number; database: 'verified' | 'failed'; attachments: 'not_checked'; financial_truth: 'not_checked' };
type Props = { scope: string; unlocked: boolean; blocked: boolean; request: (operation: Record<string, unknown>) => Promise<unknown> };
export function DatabaseHealthPanel({ scope, unlocked, blocked, request }: Props) {
  const [health, setHealth] = useState<Health | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const generation = useRef(0);
  const inFlight = useRef(false);
  useEffect(() => {
    generation.current++; setHealth(null); setError(''); setBusy(false); inFlight.current = false;
    return () => { generation.current++; };
  }, [scope, unlocked]);
  async function check() {
    if (!unlocked || blocked || inFlight.current) return;
    const current = generation.current;
    inFlight.current = true; setBusy(true); setHealth(null); setError('');
    try {
      const result = await request({ action: 'database_health' }) as { database_health?: Health };
      if (current !== generation.current) return;
      const h = result?.database_health;
      if (!h || h.schema !== 'nanfeng-database-health-v1' || !Number.isSafeInteger(h.checked_ms) || h.checked_ms <= 0 || h.checked_ms > 8640000000000000
        || !['verified', 'failed'].includes(h.database) || h.attachments !== 'not_checked' || h.financial_truth !== 'not_checked') throw new Error('invalid_health');
      setHealth({ schema: h.schema, checked_ms: h.checked_ms, database: h.database, attachments: h.attachments, financial_truth: h.financial_truth });
    } catch {
      if (current === generation.current) setError('资料库检查未完成，请核对当前身份和资料库状态后重试。');
    } finally {
      if (current === generation.current) { inFlight.current = false; setBusy(false); }
    }
  }
  return <details className="database-health-workspace workspace-form-layout" aria-label="私人资料库完整性检查">
    <summary>检查当前资料库完整性</summary>
    <p>检查当前资料库的加密页和结构，不修改记录。附件、金融数字、来源真实性和备份恢复能力不在本次检查范围内。</p>
    <WorkspaceFormActions><button className="database-health-action" type="button" disabled={!unlocked || blocked || busy} aria-label={busy ? '正在检查资料库…' : '运行资料库完整性检查'} onClick={() => void check()}><span>{busy ? '正在检查资料库…' : '运行资料库完整性检查'}</span><span aria-hidden="true" className="database-health-action-reserve">运行资料库完整性检查</span></button></WorkspaceFormActions>
    {!unlocked && <p>资料库已锁定，请先打开当前身份的已有资料库。</p>}
    {health && <section className="database-health-result" aria-label="资料库检查结果"><p role="status">{health.database === 'verified' ? '当前资料库加密页与结构校验通过。' : '当前资料库完整性未通过；请保留原资料，进入备份恢复审阅，不要继续写入。'} 附件、金融数字和备份恢复能力未检查。</p><WorkspaceRecordFields rows={[["检查时间",new Intl.DateTimeFormat('zh-CN',{timeZone:'UTC',year:'numeric',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',second:'2-digit',hourCycle:'h23'}).format(new Date(health.checked_ms))+' UTC'],["检查范围","资料库加密页与结构"]]}/><details><summary>检查记录明细</summary><WorkspaceRecordFields rows={[["记录版本",health.schema],["原始检查时间",new Date(health.checked_ms).toISOString()]]}/></details></section>}
    {error && <p role="alert">{error}</p>}
    <details className="database-health-scope"><summary>检查范围说明</summary><p>只读检查当前已打开资料库的加密页校验与数据库结构；可能需要等待。不修复或写入记录，不检查附件、金融数字、来源真实性或备份恢复能力。结果仅留在当前页面。</p></details>
  </details>;
}
