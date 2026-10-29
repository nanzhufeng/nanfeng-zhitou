import type {TerminalView} from './TerminalPanel';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
const kinds:Record<string,string>={ibkr_official_export:'盈透官方文件',ibkr_flex:'盈透只读报表',eastmoney_file:'东方财富文件',eastmoney_quote_estimate:'东方财富行情估算'};
const verification:Record<string,string>={declared:'仅声明，尚未验证',verified:'已验证'};
const coverage:Record<string,string>={statement_period_declared_by_file:'以文件声明的账单期间为准',report_period_declared_by_response:'以响应声明的报表期间为准',source_timestamp_declared_by_evidence:'以来源证据声明的时间为准'};
const formats:Record<string,string>={csv:'CSV 表格',xml:'XML 报表',quote_evidence:'行情证据'};
const fields:Record<string,string>={account_snapshot:'账户快照',cash_balance:'现金余额',position:'持仓',trade:'交易',fee:'费用',tax:'税费',corporate_action:'公司行动',quote:'报价',nav:'基金净值'};
const operations:Record<string,string>={import_file:'导入文件',read_account:'读取账户',read_positions:'读取持仓',read_trades:'读取交易',read_cash:'读取现金',read_quote_evidence:'读取行情证据',place_order:'下单',amend_order:'改单',cancel_order:'撤单',write_account:'写入账户',transfer_funds:'转账',unspecified:'未指定'};
const words=(values:string[],labels:Record<string,string>)=>values.length?values.map(value=>labels[value]??'未识别项目，见原始声明').join('、'):'未声明';
export function TerminalCapabilities({items}:{items:TerminalView['capabilities']}){return <details className="terminal-provenance"><WorkspaceDisclosureSummary>连接与来源能力</WorkspaceDisclosureSummary><p className="terminal-note">以下为本次读取记录，不代表已连接真实券商账户。</p>{items.length?items.map((item,index)=><section className="terminal-capability" key={index} aria-label={`来源能力 ${index+1}`}>
 <WorkspaceRecordFields rows={[["来源类型",kinds[item.kind]??'未识别来源，见原始声明'],["验证状态",verification[item.verification_status]??'验证状态待核对'],["时间覆盖",coverage[item.time_coverage]??(item.time_coverage?'未识别时间范围，见原始声明':'未声明')],["文件格式",words(item.formats,formats)],["可用字段",words(item.fields,fields)],["声明操作",words(item.allowed_operations,operations)]]}/>
 <details className="terminal-provenance"><WorkspaceDisclosureSummary>查看原始能力声明</WorkspaceDisclosureSummary><pre>{JSON.stringify(item,null,2)}</pre></details>
 </section>):<p className="terminal-note">尚无来源能力声明。</p>}</details>}
