import {Children,cloneElement,isValidElement,useState,type ReactNode} from 'react';
import type {FileSummary} from './FileFlow';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import './activity-statement-sources.css';

function SourceTable({label,headers,children}:{label:string;headers:string[];children:ReactNode}){
 const rows=Children.map(children,row=>isValidElement<{children?:ReactNode}>(row)?cloneElement(row,{},Children.map(row.props.children,(cell,index)=>isValidElement<{'data-label'?:string}>(cell)?cloneElement(cell,{'data-label':headers[index]??''}):cell)):row);
 return <div className="activity-source-scroll" role="region" aria-label={label} tabIndex={0}><table><thead><tr>{headers.map(title=><th key={title} scope="col">{title}</th>)}</tr></thead><tbody>{rows}</tbody></table></div>;
}
function SourceState({rows,unreadable}:{rows:unknown[]|undefined;unreadable?:number}){
 return <>{rows==null?<p role="status">归档未提供此类原文记录，不能视为没有记录。</p>:rows.length===0?<p role="status">归档未列出可识别的此类记录。</p>:<p>已列原文记录 {rows.length} 行</p>}{unreadable==null?<p className="activity-source-quality">归档未提供未识别行数，不能据已列记录判断完整。</p>:unreadable>0?<p role="alert">另有 {unreadable} 行字段无法可靠识别，未列入下表；请核对原文。</p>:null}</>;
}
/** Immutable archive projection only; keeps all raw rows and never calculates or writes holdings/cash. */
export function ActivityStatementSources({file}:{file:FileSummary}){
 const [tab,setTab]=useState('分节');
 const v5=file.parser==='ibkr-activity-statement-csv-v5',cash=v5||file.parser==='ibkr-activity-statement-csv-v4';
 const items=['分节','持仓',...(cash?['结算现金']:[]),...(v5?['存取款']:[])],doc=file.document;
 return <section className="activity-statement-sources" aria-label="活动报表原文">
  <h4>报表原文</h4><p>按原文记录核对；不代表当前账本持仓或现金余额。</p>
  <WorkspaceSectionTabs secondary label="报表原文分类" items={items} value={tab} onChange={setTab}/>
  <section className="activity-source-panel" aria-label="活动报表分节清单" hidden={tab!=='分节'}>
   <h4>活动报表分节 · 仅来源清单</h4><p>以下是原文记录类型计数，不是可导入成交、已确认持仓或现金余额。交易段 Data 行中标作 Order 的是聚合订单，不是逐笔执行。原字节已留在当前身份加密库。{v5?'聚合交易不能作为逐笔成交确认；存取款明细须独立预览确认，持仓和期末现金仍只读。':'本版本没有现金写入路径，不能确认入账。'}</p>
   {doc.activity_sections==null?<p role="status">归档未提供分节清单。</p>:doc.activity_sections.length===0?<p role="status">原文没有已识别的分节。</p>:null}
   <SourceTable label="原文分节记录" headers={['分节','首行','表头','明细','订单记录','其中聚合订单','小计','合计','其他']}>
    {doc.activity_sections?.map(section=><tr key={section.name}><td>{section.name}</td><td>{section.first_line}</td><td>{section.header_rows}</td><td>{section.data_rows}</td><td>{section.order_rows}</td><td>{section.order_aggregate_rows??'未提供'}</td><td>{section.subtotal_rows}</td><td>{section.total_rows}</td><td>{section.other_rows}</td></tr>)}
   </SourceTable>
  </section>
  <div aria-label="活动报表原文快照">
   <section className="activity-source-panel" aria-label="报表原文持仓" hidden={tab!=='持仓'}>
    <h4>报表原文未平仓持仓</h4><p>这是报表自身的未平仓行，不是当前账本持仓，也未经过账户映射、期间/币种/重复来源核对。不能据此更新资产或收益。</p>
    <SourceState rows={doc.activity_positions} unreadable={doc.activity_position_unreadable_rows}/>
    <SourceTable label="原文持仓记录" headers={['原文行','资产分类','币种','代码','报表数量']}>
     {doc.activity_positions?.map(row=><tr key={row.line}><td>来源行 {row.line}</td><td>{row.asset_class}</td><td>{row.currency}</td><td>{row.symbol}</td><td>{row.quantity}</td></tr>)}
    </SourceTable>
   </section>
   {cash&&<section className="activity-source-panel" aria-label="报表原文现金" hidden={tab!=='结算现金'}>
    <h4>报表原文期末已结算现金</h4><p>只显示报表声明的分币种“期末已结算现金”；基础货币总结、未结算期末现金及现金流汇总不混入。下方核对功能仅在本人明确账户和截止依据后进行只读数值比较；本表本身不代表账本相符，不能据此写账。</p>
    <SourceState rows={doc.activity_settled_cash} unreadable={doc.activity_settled_cash_unreadable_rows}/>
    <SourceTable label="原文已结算现金记录" headers={['原文行','原币','总数','证券','期货']}>
     {doc.activity_settled_cash?.map(row=><tr key={row.line}><td>来源行 {row.line}</td><td>{row.currency}</td><td>{row.total}</td><td>{row.securities}</td><td>{row.futures}</td></tr>)}
    </SourceTable>
   </section>}
  </div>
  {v5&&<section className="activity-source-panel" aria-label="活动报表存取款来源候选" hidden={tab!=='存取款'}>
   <h4>存取款原文候选 · 未确认</h4><p>仅列报表中有明确结算日期的原币明细。日期没有精确 UTC 时刻，来源账户、跨文件重复和资金性质尚未核对；本列表只读。下方须逐行预览并经本人确认后才可能追加现金事件。</p>
   {(doc.activity_cash_flow_summary_rows??0)>0&&<p>{doc.activity_cash_flow_summary_rows} 行汇总（原文行 {doc.activity_cash_flow_summary_lines?.join('、')??'待核对'}）不作为现金事件。</p>}
   <SourceState rows={doc.activity_cash_flows} unreadable={doc.activity_cash_flow_unreadable_rows}/>
   {(doc.activity_cash_flow_unreadable_rows??0)>0&&<p>未识别原文行 {doc.activity_cash_flow_unreadable_lines?.join('、')??'待核对'}</p>}
   <SourceTable label="原文存取款记录" headers={['原文行','结算日期','币种','原文金额','说明']}>
    {doc.activity_cash_flows?.map(row=><tr key={row.line}><td>来源行 {row.line}</td><td>{row.settlement_date}</td><td>{row.currency}</td><td>{row.amount}</td><td className="activity-source-description">{row.description}</td></tr>)}
   </SourceTable>
  </section>}
 </section>;
}
