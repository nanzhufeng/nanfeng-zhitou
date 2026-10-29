import type { Snapshot } from './Ledger';

export function TradeProvenanceCard({ snapshot, accountId, tradeId, onOpenSource }: {
  snapshot: Snapshot;
  accountId: string;
  tradeId: string;
  onOpenSource?: (fileId: string, sourceLine: number) => void;
}) {
  if (snapshot.account.id !== accountId) return <section aria-label="原成交来源" role="alert" className="workspace-panel">
    <h2>原成交来源</h2><p>当前账本账户不一致，不能用其他账户的成交或来源代替目标 {tradeId}。</p>
  </section>;
  const trade = snapshot.trades.find(item => item.id === tradeId);
  if (!trade) return <section aria-label="原成交来源" role="alert" className="workspace-panel">
    <h2>原成交来源</h2><p>当前身份账本未读取到精确成交 {tradeId}；原决定中的冻结关联仍保留，不能拿其他成交补位。</p>
  </section>;
  const source = snapshot.trade_sources[tradeId];
  const location = snapshot.trade_source_locations?.[tradeId];
  const symbol = snapshot.securities.find(item => item.instrument === trade.instrument)?.symbol ?? trade.instrument;
  const reversed = snapshot.trades.some(item => item.reverses === trade.id);
  return <section aria-label={`原成交来源 ${trade.id}`} className="workspace-panel">
    <h2>原成交与来源</h2>
    <p>当前身份账本截至 {new Date(snapshot.as_of_ms).toLocaleString('zh-CN')} 的读取结果；这是当前金融事实，不覆盖决定或复盘当时冻结的来源。</p>
    <p><strong>{symbol}</strong> · {trade.side === 'buy' ? '买入' : '卖出'} · 数量 {trade.quantity} · 成交价 {trade.execution_price} {snapshot.account.currency} · 费用 {trade.fee} / 税 {trade.tax} {snapshot.account.currency}</p>
    <p>成交 {new Date(trade.trade_ms).toLocaleString('zh-CN')} · 交收 {new Date(trade.settlement_ms).toLocaleString('zh-CN')} · 精确事件 {trade.id} · 来源版本 {trade.source_version}</p>
    {trade.reverses ? <p>本事件是冲正记录，指向原成交 {trade.reverses}；不是新买卖。</p> :
      <p>{reversed ? '已冲正，原成交保留；当前有效累计不再包含它。' : '未见后续冲正；是否已交收以当前账本时点为准。'}</p>}
    {source?.trim() ? <p>账本核验来源：{source}</p> : <p role="alert">当前账本未返回此成交的来源说明，不能声称已核对原始来源。</p>}
    {location && onOpenSource && <button type="button" onClick={() => onOpenSource(location.file_id, location.source_line)}>查看原始来源第 {location.source_line} 行</button>}
  </section>;
}
