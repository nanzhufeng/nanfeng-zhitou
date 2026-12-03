import {useRef} from 'react';
import {useBottomNavigation} from '../src/useBottomNavigation';
import '../src/workspace-navigation-depth.css';
import '../src/bottom-navigation-depth.css';
import '../src/workspace-elevation.css';
import {WorkspaceTopbar} from '../src/WorkspaceTopbar';
import type {BrokerAssetSource} from '../src/AssetSourceContext';
import '../src/styles.css';
import '../src/compact-navigation.css';
import '../src/workspace-product.css';
import '../src/mobile-investment.css';
import '../src/approved-navigation.css';
import '../src/approved-pages.css';
import '../src/confirmed-layout.css';
import '../src/workspace-control-shapes.css';
import type {ReactNode} from 'react';
import {WorkspaceIcon} from '../src/WorkspaceIcon';
import {mobileNavigation} from '../src/workspaceNavigation';
export function PreviewShell({page,children,assetSource}:{page:'overview'|'research'|'market'|'watchlist'|'portfolio'|'funds'|'settings';children:ReactNode;assetSource?:BrokerAssetSource}){
 const root=useRef<HTMLElement>(null),landing=useBottomNavigation(root,page);
 return <main ref={root} className="investment-workspace workspace-product" data-chrome-layout="safe-viewport" data-workspace-depth={landing?"root":"detail"} data-bottom-navigation={landing?"visible":"hidden"} data-page={page} data-layout={page==='settings'?'detail':'workspace'}><section className="investment-main">
  <WorkspaceTopbar label={({overview:'首页',market:'市场',watchlist:'自选',research:'研究',portfolio:'资产',funds:'资产',settings:'设置'})[page]} assetSource={page==='funds'?'funds':page==='portfolio'?assetSource??'ibkr':undefined} onSource={source=>{window.location.href=`/design/assets-${source==='ibkr'?'ibkr':source==='eastmoney'?'eastmoney':'fund'}.html`}} onSearch={()=>{window.location.href='/design/layout-regression.html'}}/>

  {children}
  <nav className="mobile-bottom-nav" aria-label="常用功能导航">{mobileNavigation.map(item=><button type="button" key={item.id} aria-current={(item.id===page||item.id==='portfolio'&&page==='funds')?'page':undefined}><WorkspaceIcon name={item.icon}/><span>{item.label}</span></button>)}</nav>
 </section></main>;
}
