import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type ReferenceView = {
  state: "lastKnownReference" | "staleReference" | "clockInvalid" | "sourceRevisionPending";
  ageDays: number;
  recordCount: number;
  observation: {
    sourceUrl: string; sourceId: string; providerDate: string; publishedAt: string | null;
    fetchedAt: string; base: string; rawSha256: string;
    rates: Record<string, { value: string; sourceText: string }>;
  };
};

export function FxProbe({ enabled, busy, setBusy }: { enabled: boolean; busy: boolean; setBusy: (value: boolean) => void }) {
  const [view, setView] = useState<ReferenceView | null>(null);
  const [message, setMessage] = useState("");
  const [error, setError] = useState("");
  async function run(refresh: boolean) {
    setBusy(true); setError(""); setMessage(refresh ? "正在获取 ECB 公开日参考汇率…" : "正在读取本地记录…");
    try {
      const result = await invoke<ReferenceView | null>(refresh ? "fetch_fx_probe" : "read_fx_probe");
      setView(result);
      setMessage(result ? (refresh ? "已校验并保存来源记录。" : "已读取本地最后已知参考值，本次未联网。") : "尚无已保存的参考汇率。");
    } catch (cause) {
      setMessage("");
      let detail = typeof cause === "string" ? cause : "参考汇率操作未完成。";
      try { setView(await invoke<ReferenceView | null>("read_fx_probe")); }
      catch { setView(null); detail += " 本地记录也未能读取，请保留现场重试。"; }
      setError(detail);
    } finally { setBusy(false); }
  }
  const state = view && {
    lastKnownReference: "最后已知日参考值",
    staleReference: "参考数据较旧，待更新",
    clockInvalid: "本机时间早于记录时间，请核对",
    sourceRevisionPending: "同一来源日期出现不同原文，待核对修订",
  }[view.state];
  return <section aria-labelledby="fx-heading">
    <h2 id="fx-heading">公开参考汇率</h2>
    <p>来源：欧洲中央银行（ECB）。仅供信息参考，不作为成交或结算汇率。每次手动抓取至少间隔 60 秒。</p>
    <div className="actions">
      <button disabled={!enabled || busy} onClick={() => run(true)}>获取并保存参考汇率</button>
      <button disabled={!enabled || busy} onClick={() => run(false)}>读取本地参考汇率</button>
    </div>
    {message && <p role="status">{message}</p>}
    {error && <p role="alert" className="error">{error}</p>}
    {view && <>
      <p><strong>{state}</strong> · 已保存 {view.recordCount} 条抓取记录</p>
      <dl>
        <dt>来源日期</dt><dd>{view.observation.providerDate}（未提供精确发布时间）</dd>
        <dt>抓取时间 UTC</dt><dd>{view.observation.fetchedAt}</dd>
        <dt>报价方向</dt><dd>每 1 {view.observation.base} 对应目标币种数量</dd>
        {["USD", "CNY", "HKD"].map(currency => <div className="fx-row" key={currency}><dt>{currency}</dt><dd className="number">{view.observation.rates[currency]?.sourceText ?? "来源未提供"}</dd></div>)}
      </dl>
      <details><summary>来源与完整性证据</summary>
        <p className="location">{view.observation.sourceUrl}</p>
        <p className="location">SHA-256：{view.observation.rawSha256}</p>
        <p className="hint">原始 XML、精确小数与抓取元数据共同保存于加密工程资料库。覆盖 {Object.keys(view.observation.rates).length} 个目标币种。超过 48 小时未抓取或来源日期超过 4 天时保守标旧；尚未结合 TARGET 休市日历。</p>
      </details>
    </>}
    <p className="hint">美股、A 股和基金净值尚未接通；该来源不提供证券行情。</p>
  </section>;
}
