import {AccountAvatar} from './AccountAvatar';
import {WorkspacePageHeading} from './WorkspacePageHeading';
import { useEffect, useRef } from 'react';
import { allFunctionGroups, workspaceNavigation, type WorkspaceView } from './workspaceNavigation';
import { WorkspaceIcon } from './WorkspaceIcon';
import { useMobileBack } from './mobileBack';
import './personal-confirmed.css';

export type PersonalDestination = WorkspaceView | 'account' | 'about' | 'feature-review' | 'tasks';

/** The mounted source workspace retains drafts and scroll beneath this full-page route. */
export function PersonalMenu({ page, username, guest, avatar, owner, onPage, onClose, onNavigate }: {
  page: 'personal' | 'all'; username: string; guest: boolean; avatar?:string|null; owner?:string;
  onPage: (page: 'personal' | 'all') => void; onClose: () => void;
  onNavigate: (view: PersonalDestination) => void;
}) {
  const root = useRef<HTMLElement>(null);
  const back = () => page === 'all' ? onPage('personal') : onClose();
  useMobileBack(true, back, 1000);
  useEffect(() => {
    const previous = document.activeElement as HTMLElement | null;
    return () => { if (previous?.isConnected) previous.focus({preventScroll:true}); };
  }, []);
  useEffect(() => { root.current?.querySelector<HTMLButtonElement>('button')?.focus({preventScroll:true}); }, [page]);
  const row = (id: PersonalDestination, label: string, icon: Parameters<typeof WorkspaceIcon>[0]['name']) =>
    <button type="button" key={id} onClick={() => onNavigate(id)}><WorkspaceIcon name={icon}/><span>{label}</span><WorkspaceIcon name="arrow"/></button>;
  return <section ref={root} className="personal-center-page" data-personal-page={page} aria-label={page === 'all' ? '全部功能' : '个人中心'} onKeyDown={event => {
    if (event.key === 'Escape') { event.preventDefault(); back(); }
    if (event.key !== 'Tab') return;
    const buttons = Array.from(root.current?.querySelectorAll<HTMLButtonElement>('button:not(:disabled)') ?? []);
    const first = buttons[0], last = buttons.at(-1);
    if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last?.focus(); }
    else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first?.focus(); }
  }}>
    <WorkspacePageHeading className="personal-center-heading" title={page==='all'?'全部功能':'个人中心'} backLabel={page==='all'?'返回个人中心':'返回上一页'} onBack={back}/>
    {page === 'personal' ? <>
      <button type="button" className="personal-identity-card" onClick={() => onNavigate('account')} aria-label={guest ? '登录与账号管理' : '账号管理'}><span className="profile-dot">{guest ? <WorkspaceIcon name="user"/> : <AccountAvatar name={username} source={avatar} owner={owner??''}/>}</span><span><strong>{guest ? '未登录' : username}</strong><small>{guest ? '登录与账号管理' : '账号管理'}</small></span><WorkspaceIcon name="arrow"/></button>

      <section className="personal-center-group personal-center-rows" aria-label="个人管理">
        {row('settings','设置','settings')}{row('tasks','后台任务','clock')}{row('feature-review','功能审阅','sliders')}{row('about','关于南枫智投','info')}
      </section>
    </> : allFunctionGroups.map(group => <section className="personal-center-group" key={group.label}><h2>{group.label}</h2><div className="all-functions-grid personal-center-rows">{group.ids.map(id => {
      const item=workspaceNavigation.find(item=>item.id===id)!;
      const icons={overview:'home',holdings:'trend',funds:'coins',market:'holdings',research:'building',valuation:'calculator',opportunities:'search'} as const;
      return row(item.id,item.label,icons[id as keyof typeof icons]);
    })}</div></section>)}
  </section>;
}
