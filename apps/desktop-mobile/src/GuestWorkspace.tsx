import {WorkspaceModuleHeading} from './WorkspaceModuleHeading';
import {AssetEntryGate} from './AssetEntryGate';
import type { WorkspaceView } from './workspaceNavigation';
import { MobileHome } from './MobileHome';
import { AssetOverview } from './AssetOverview';
import { MarketToolRegistry } from './MarketToolRegistry';
import {FundAssetWorkspace} from './FundAssetWorkspace';
import {FundSummaryPanel} from './FundSummaryPanel';
import {AssetAccessNotice} from './AssetAccessNotice';
import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import './terminal-layout.css';

type BusinessView = Exclude<WorkspaceView, 'settings' | 'ai-records'>;
type GuestLayout = { title: string; description: string; columns: string[]; secondary: string; secondaryDescription: string };

const layouts: Record<Exclude<BusinessView, 'overview'>, GuestLayout> = {
  watchlist: { title: '证券自选', description: '关注当前身份的证券，列表与首页共用同一份加密关注记录。', columns: ['证券', '市场', '币种', '来源状态'], secondary: '关注变化', secondaryDescription: '解锁后可搜索已有证券并加入自选；行情缺失时明确待读取。' },
  holdings: { title: '账户与持仓', description: '账户原币、证券持仓、成交和行情在此核对。', columns: ['账户', '原币现金', '持仓', '来源状态'], secondary: '来源与对账', secondaryDescription: '文件归档、人工确认和当前账本分别核对。' },
  funds: { title: '平台账户与份额', description: '区分平台配置、已确认份额和净值估算。', columns: ['平台账户', '基金', '已确认份额', '净值状态'], secondary: '申赎与资料确认', secondaryDescription: '申请、平台确认和现金衔接各有独立依据。' },
  portfolio: { title: '账户资产', description: '按账户范围审阅资产、负债及收益来源。', columns: ['范围', '资产', '负债', '数据质量'], secondary: '收益口径', secondaryDescription: '现金流分类和冻结收益须由本人核对。' },
  market: { title: '市场来源与工具', description: '行情与市场信息须显示来源和知识时点。', columns: ['来源', '市场', '时点', '状态'], secondary: '市场观察', secondaryDescription: '未验证连接器不显示为实时行情。' },
  research: { title: '研究档案', description: '从公司、证据和反证进入研究版本。', columns: ['公司', '研究主题', '证据', '版本状态'], secondary: '证据审阅', secondaryDescription: '原件、问题和假设在当前身份内保存。' },
  valuation: { title: '估值版本', description: '输入依据、情景和敏感性随版本保留。', columns: ['公司', '方法', '估值区间', '版本状态'], secondary: '输入与纪律', secondaryDescription: '资料缺失时不生成可用估值。' },
  opportunities: { title: '观察条件', description: '价格、逻辑、仓位和现金条件共同核对。', columns: ['观察对象', '价格条件', '逻辑状态', '仓位与现金'], secondary: '机会记录', secondaryDescription: '观察信号不等于交易指令。' },
  journal: { title: '决策、复盘与会议', description: '人工计划、实际执行和事后复盘分开记录。', columns: ['事项', '关联来源', '当前阶段', '待办'], secondary: '投资会议', secondaryDescription: '会议结论保留原判断和已确认来源。' },
  tasks: {title:'后台任务',description:'查看本地任务状态。',columns:['任务','阶段','时点','状态'],secondary:'任务记录',secondaryDescription:'缺少来源时不推定已执行。'},
  alerts: { title: '待处理事项', description: '只显示当前身份可定位、可复核的任务。', columns: ['事项', '来源', '截止或时点', '处理状态'], secondary: '失败与冲突', secondaryDescription: '读取失败不当作没有待办。' },
};

export function GuestWorkspace({ view, onNavigate,onRequireAccess }: { view: BusinessView; onNavigate?: (view: WorkspaceView) => void;onRequireAccess?:()=>void }) {
  if(view==='holdings'){
    const requireAccess=()=>onRequireAccess?onRequireAccess():onNavigate?.('settings');
    return <div className="guest-workspace terminal-workspace terminal-locked" aria-label="访客模块工作区">
      <WorkspaceModuleHeading title="投资终端"/>
      <section className="terminal-surface" aria-label="账户与持仓"><WorkspaceContentHeading title="账户与持仓" description="账户原币、证券持仓、成交和行情在此核对。"/><AssetAccessNotice onRequireAccess={requireAccess}/></section>
      <section className="terminal-surface" aria-label="来源与对账"><WorkspaceContentHeading title="来源与对账" description="文件归档、人工确认和当前账本分别核对。"/><p className="terminal-note">验证后可读取原持仓与业务记录。</p></section>
    </div>;
  }
  if(view==='portfolio'||view==='funds')return <AssetEntryGate mode="login" onUnlock={()=>undefined} onLogin={()=>onRequireAccess?onRequireAccess():onNavigate?.('settings')} onPrivacy={()=>undefined}/>;

  return <div className="guest-workspace" aria-label="访客模块工作区">
    <p className="guest-workspace-state" role="status">私人资料未解锁。以下为模块结构；账户、记录和数值须在设置中验证身份后读取。</p>
    {view === 'overview' ? <MobileHome onNavigate={onNavigate} /> : <>
      {view === 'market' && <MarketToolRegistry readonly />}
      <section className="guest-workspace-card guest-workspace-primary" aria-label={layouts[view].title}><h2>{layouts[view].title}</h2><p>{layouts[view].description}</p>
        <div className="guest-workspace-table" role="table" aria-label={`${layouts[view].title}列表`}><div role="row" className="guest-workspace-table-head">{layouts[view].columns.map(column => <span role="columnheader" key={column}>{column}</span>)}</div><div role="row" className="guest-workspace-empty"><span role="cell">当前无可读取的私人记录</span></div></div>
      </section>
      <section className="guest-workspace-card guest-workspace-secondary" aria-label={layouts[view].secondary}><h2>{layouts[view].secondary}</h2><p>{layouts[view].secondaryDescription}</p><div className="guest-empty">当前无可核对的资料状态</div></section>
    </>}
  </div>;
}
