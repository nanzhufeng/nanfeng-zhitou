import {AnalysisDisclosure} from './AnalysisDisclosure';
import type {ActivityInstrument} from './brokerActivity';

const types:Record<string,string>={COMMON:'普通股',ETF:'交易型基金',ADR:'存托凭证'};
export function ActivityInstrumentDetails({value,masked}:{value:ActivityInstrument;masked:boolean}){
 return <details className="analysis-secondary" aria-label="原报合约资料"><AnalysisDisclosure>合约资料</AnalysisDisclosure>
  <dl className="analysis-record-fields"><div><dt>合约编号</dt><dd>{value.conid}</dd></div><div><dt>证券标识</dt><dd>{value.security_id??'—'}</dd></div><div><dt>上市交易所</dt><dd>{value.listing_exchange??'—'}</dd></div><div><dt>证券类型</dt><dd>{types[value.instrument_type??'']??value.instrument_type??'—'}</dd></div><div><dt>标的代码</dt><dd>{value.underlying??'—'}</dd></div><div><dt>合约乘数</dt><dd>{masked?'••••':value.multiplier}</dd></div></dl>
  <details className="analysis-secondary"><AnalysisDisclosure>原件位置与原文</AnalysisDisclosure><p>第 {value.source.page} 页 · 文本行 {value.source.line}–{value.source.end_line}</p>{!masked&&<><p className="analysis-source-fingerprint">{value.source.sha256}</p><pre className="analysis-source-original">{value.source.raw_lines.join('\n')}</pre></>}</details>
 </details>;
}
