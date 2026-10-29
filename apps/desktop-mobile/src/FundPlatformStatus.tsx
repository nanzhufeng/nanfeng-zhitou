import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import type {FundView} from './FundPanel';

/** Display only. The original view remains the account and configuration authority. */
export function FundPlatformStatus({view,names}:{view:FundView;names:Record<string,string>}){
 return <section className="fund-platform-status" aria-label="基金平台与账户状态">
  <details aria-label="五平台本地配置状态"><summary>历史平台配置 · {view.platforms.length} 个</summary><p>历史逻辑槽的账户归属待核实；本地配置不表示平台已连接或已验证。</p>{view.platforms.map(p=><section key={p.platform}><h4>{names[p.platform]??'其他平台'}</h4><WorkspaceRecordFields rows={[["本地配置",p.configured?'已配置':'未配置'],["本地导入",p.enabled?'已启用':'已停用'],["平台连接","未连接"],["平台验证","未验证"]]}/></section>)}</details>
  <details aria-label="显式基金账户清单"><summary>本地基金账户 · {view.accounts.length} 个</summary>{view.accounts.length===0&&<p>尚未建立本地基金账户。</p>}{view.accounts.map((a,index)=><section key={a.account.id}><h4>{index+1}. {a.account.label}</h4><WorkspaceRecordFields rows={[["平台",names[a.account.platform]??'其他平台'],["本地导入",a.profile.enabled?'已启用':'已停用'],["归属状态","本地声明，外部未验证"]]}/><details><summary>账户与配置标识</summary><WorkspaceRecordFields rows={[["账户",a.account.id],["配置版本",a.profile.id]]}/></details></section>)}</details>
 </section>;
}
