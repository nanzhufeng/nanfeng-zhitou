// MC-02 module names. This registry owns navigation, not financial calculations.
export const workspaceNavigation = [
  { id: 'overview', label: '首页', icon: 'home' },
  { id: 'holdings', label: '投资终端', icon: 'holdings' },
  { id: 'funds', label: '基金', icon: 'holdings' },
  { id: 'portfolio', label: '资产', icon: 'holdings' },
  { id: 'market', label: '市场观察台', icon: 'research' },
  { id: 'research', label: '公司研究', icon: 'research' },
  { id: 'valuation', label: '估值', icon: 'holdings' },
  { id: 'opportunities', label: '机会观察', icon: 'research' },
  { id: 'journal', label: '投资日志与会议', icon: 'decision' },
  { id: 'alerts', label: '提醒中心', icon: 'bell' },
  { id: 'settings', label: '设置', icon: 'settings' },
] as const;

export const workspaceRoutes = [...workspaceNavigation, { id: 'watchlist', label: '自选', icon: 'research' }, {id:'tasks',label:'后台任务',icon:'review'}, {id:'ai-records',label:'AI任务记录',icon:'review'}] as const;
export type WorkspaceView = typeof workspaceRoutes[number]['id'];

export type WorkspaceNavigationPosition = {version:1;view:WorkspaceView};
const homePosition=():WorkspaceNavigationPosition=>({version:1,view:'overview'});
const recoverableView=(value:unknown):value is WorkspaceView=>typeof value==='string'&&workspaceRoutes.some(route=>route.id===value);
const positionKey=(owner:string)=>`nanfeng.workspace-navigation.v1:${owner}`;

// Only registered module IDs belong here. Private scopes, filters, content, grants
// and pending operations remain with their existing encrypted domain owners.
export function readWorkspaceNavigation(owner:string):WorkspaceNavigationPosition {
  try {
    const raw=window.localStorage.getItem(positionKey(owner));
    if(!raw||raw.length>512)return homePosition();
    const value=JSON.parse(raw);
    if(!value||typeof value!=='object'||Array.isArray(value)||Object.keys(value).sort().join(',')!=='version,view'
      ||value.version!==1||!recoverableView(value.view))return homePosition();
    return {version:1,view:value.view};
  } catch {return homePosition();}
}

export function writeWorkspaceNavigation(owner:string,position:WorkspaceNavigationPosition):void {
  if(!recoverableView(position.view))return;
  try {window.localStorage.setItem(positionKey(owner),JSON.stringify({version:1,view:position.view}));}
  catch {/* Storage failure must not prevent normal navigation or grant access. */}
}

// Legacy portfolio/funds IDs retain ledger ownership; the UI exposes one asset workspace.
export const allFunctionGroups:readonly {label:string;ids:readonly WorkspaceView[]}[]=[];
export const researchNavigation = [
  {id:'research',label:'公司研究'}, {id:'valuation',label:'估值'},
  {id:'opportunities',label:'机会观察'}, {id:'journal',label:'日志与会议'},
] as const;
export const mobileNavigation = [
  { id: 'overview', label: '首页', icon: 'home' },
  { id: 'market', label: '市场', icon: 'holdings' },
  { id: 'watchlist', label: '自选', icon: 'star' },
  { id: 'research', label: '研究', icon: 'book' },
  { id: 'portfolio', label: '资产', icon: 'asset' },
] as const;

export function mobileRouteGroup(view: WorkspaceView): string | null {
  if (view === 'holdings' || view === 'funds') return 'portfolio';
  if (view === 'valuation' || view === 'opportunities' || view === 'journal') return 'research';
  if (view === 'alerts' || view === 'tasks' || view === 'ai-records' || view === 'settings') return null;
  return view;
}
