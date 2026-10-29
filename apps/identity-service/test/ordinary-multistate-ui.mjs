import assert from 'node:assert/strict';

// Normal Release only: no probe action, preloaded financial state or new key.
export function createMultistateUi(ctx){
  const bounds=[],navigation=[];
  const accountControls='.ledger-form:has(input[maxlength="40"]) input,.ledger-form:has(input[maxlength="40"]) select';
  const modules=['首页','投资终端','基金中心','组合','市场观察台','公司研究','估值','机会观察','投资日志与会议','提醒中心','设置'];
  const expression=selector=>JSON.stringify(selector);
  const geometry=()=>ctx.ps(`Add-Type -TypeDefinition 'using System;using System.Runtime.InteropServices;public class MultiRect{[StructLayout(LayoutKind.Sequential)]public struct R{public int L,T,Ri,B;}[DllImport("user32.dll")]public static extern bool MoveWindow(IntPtr h,int x,int y,int w,int z,bool repaint);[DllImport("user32.dll")]public static extern bool GetWindowRect(IntPtr h,out R r);[DllImport("user32.dll")]public static extern bool GetClientRect(IntPtr h,out R r);[DllImport("user32.dll")]public static extern uint GetDpiForWindow(IntPtr h);}';$p=Get-Process -Id ${ctx.pid};if(-not [MultiRect]::MoveWindow($p.MainWindowHandle,80,80,600,500,$true)){throw 'resize failed'};$w=New-Object MultiRect+R;$c=New-Object MultiRect+R;[void][MultiRect]::GetWindowRect($p.MainWindowHandle,[ref]$w);[void][MultiRect]::GetClientRect($p.MainWindowHandle,[ref]$c);@{outer=@($w.L,$w.T,$w.Ri,$w.B);client=@($c.L,$c.T,$c.Ri,$c.B);dpi=[MultiRect]::GetDpiForWindow($p.MainWindowHandle);responding=$p.Responding}|ConvertTo-Json -Compress`);
  const route=async(label)=>{
    assert.equal(await ctx.page.evaluate(`(()=>{const s=document.querySelector('select[aria-label="切换功能模块"]');const o=[...s.options].find(o=>o.textContent===${JSON.stringify(label)});if(!o)return false;Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(s,o.value);s.dispatchEvent(new Event('change',{bubbles:true}));return true;})()`),true);
    await ctx.wait(`document.querySelector('select[aria-label="切换功能模块"]')?.selectedOptions[0].textContent===${JSON.stringify(label)}`);
  };
  const reachable=async(selector,index=0,focus=false)=>{
    // Normal module navigation starts protected reads. Focus is asserted only
    // after the owning fieldset has finished that read, never during busy.
    if(focus)await ctx.wait(`(()=>{const e=[...document.querySelectorAll(${expression(selector)})].filter(e=>e.checkVisibility())[${index}];return !!e&&!e.matches(':disabled');})()`);
    const result=await ctx.page.evaluate(`(()=>{const e=[...document.querySelectorAll(${expression(selector)})].filter(e=>e.checkVisibility())[${index}];if(!e)return {missing:true};e.scrollIntoView({block:'center',inline:'nearest',behavior:'instant'});if(${focus})e.focus();const r=e.getBoundingClientRect();const clips=[];for(let p=e.parentElement;p;p=p.parentElement){const c=getComputedStyle(p),b=p.getBoundingClientRect();if(/hidden|clip|auto|scroll/.test(c.overflowX)&&(r.left<b.left-1||r.right>b.right+1))clips.push(p.className||p.tagName);if(/hidden|clip|auto|scroll/.test(c.overflowY)&&(r.top<b.top-1||r.bottom>b.bottom+1))clips.push(p.className||p.tagName);}return {label:e.getAttribute('aria-label')||e.textContent.trim().slice(0,60),rect:[r.left,r.top,r.right,r.bottom],viewport:[innerWidth,innerHeight],bodyWidth:document.body.scrollWidth,clips,disabled:e.matches(':disabled'),focused:document.activeElement===e};})()`);
    assert.equal(result.missing,undefined,`missing ${selector}`);
    const [l,t,r,b]=result.rect,[w,h]=result.viewport;
    assert.ok(r>l&&b>t&&l>=-1&&t>=-1&&r<=w+1&&b<=h+1&&!result.clips.length,`clipped ${selector}: ${JSON.stringify(result)}`);
    assert.ok(result.bodyWidth<=w+1,`page horizontal overflow: ${JSON.stringify(result)}`);
    if(focus)assert.equal(result.focused,true,`focus must reach ${selector}[${index}]: ${JSON.stringify(result)}`);
    bounds.push({selector,index,...result});return result;
  };
  const clickText=async(text)=>{
    await ctx.wait(`!![...document.querySelectorAll('button')].find(e=>e.checkVisibility()&&e.textContent.trim()===${JSON.stringify(text)}&&!e.matches(':disabled'))`);
    await ctx.page.evaluate(`[...document.querySelectorAll('button')].find(e=>e.checkVisibility()&&e.textContent.trim()===${JSON.stringify(text)}).click()`);
  };
  const audit=async(state)=>{
    for(const label of modules){
      await route(label);await reachable('select[aria-label="切换功能模块"]',0,true);
      const terminal=await ctx.page.evaluate(`(()=>{const xs=[...document.querySelectorAll('.investment-workspace h2,.investment-workspace h3,.investment-workspace summary')].filter(e=>e.checkVisibility());return xs.length-1;})()`);
      assert.ok(terminal>=0,`missing ${state} ${label} terminal`);
      const end=await reachable('.investment-workspace h2,.investment-workspace h3,.investment-workspace summary',terminal);
      const privateCount=await ctx.page.evaluate(`document.querySelectorAll('.workspace-ledger').length`);
      if(!state.startsWith('signed-in'))assert.equal(privateCount,0);
      navigation.push({state,label,terminal:end.label,privateCount});
    }
  };
  const guestControls=async(state)=>{
    await route('设置');await ctx.wait(`!!document.querySelector('.identity-details summary')`);
    await reachable('.identity-auth-main input[placeholder="name@example.com"]',0,true);
    // Browser Tab must move focus from email to password, not a hidden panel.
    await ctx.page.key('Tab');assert.equal(await ctx.page.evaluate(`document.activeElement?.getAttribute('placeholder')`),'输入密码');
    await reachable('.identity-auth-main input[placeholder="输入密码"]');
    await reachable('.identity-details summary',0,true);await ctx.page.key('Enter');
    await ctx.wait(`document.querySelector('.identity-details')?.open`);
    await reachable('.identity-details-body input[type="email"]',0,true);
    const request=await reachable('.identity-details-body button');assert.equal(request.disabled,true);
    await ctx.page.evaluate(`document.querySelector('.identity-details-body button').focus()`);
    assert.equal(await ctx.page.evaluate(`document.activeElement===document.querySelector('.identity-details-body button')`),false);
    await reachable('.identity-details-body input[type="password"]',1,true);
    await reachable('.identity-details summary',0,true);await ctx.page.key('Enter');
    await ctx.wait(`!document.querySelector('.identity-details')?.open`);
    assert.equal(await ctx.page.evaluate(`document.querySelector('.identity-details-body input')?.checkVisibility()`),false);
    if(state==='locked')assert.equal(await ctx.page.evaluate(`!!document.querySelector('.identity-profile-row button:not(:disabled)')`),false);
  };
  return {
    async guest(){
      const g=geometry();assert.equal(g.outer[2]-g.outer[0],600);assert.equal(g.outer[3]-g.outer[1],500);assert.equal(g.responding,true);
      await ctx.wait(`innerWidth===${g.client[2]-g.client[0]}&&innerHeight===${g.client[3]-g.client[1]}`);
      this.geometry=g;this.viewport=await ctx.page.evaluate('({width:innerWidth,height:innerHeight,dpr:devicePixelRatio})');
      await audit('guest');await guestControls('guest');
    },
    async signedIn(){
      await audit('signed-in');await route('设置');
      await ctx.wait(`!!document.querySelector('.feature-review-panel select:not(:disabled)')`);
      const count=await ctx.page.evaluate(`document.querySelectorAll('.feature-review-panel select').length`);assert.ok(count>=11);
      for(let i=0;i<count;i++){const r=await reachable('.feature-review-panel select',i,true);assert.equal(r.disabled,false);}
      const save=await reachable('.feature-review-panel button');assert.equal(save.disabled,true);
      const privacy=await reachable('.workspace-privacy-settings button');assert.equal(privacy.disabled,true);
      await route('投资终端');await ctx.wait(`!!document.querySelector('.ledger-holdings-card details summary')`);
      await reachable('.ledger-holdings-card details summary',0,true);await ctx.page.key('Enter');
      await ctx.wait(`document.querySelector('.ledger-holdings-card details')?.open`);
      assert.equal(await ctx.page.evaluate(`document.querySelector('.ledger-holdings-card details').innerText.includes('G03 synthetic opening source')`),true);
      await reachable('.ledger-holdings-card details p',0);
      await clickText('新建账户');await ctx.wait(`!!document.querySelector('.ledger-form input[maxlength="40"]')`);
      await ctx.fill('.ledger-form input[maxlength="40"]','G07 ordinary multistate unsaved draft');
      const before=await ctx.page.evaluate(`[...document.querySelectorAll(${expression(accountControls)})].map(e=>e.value)`);
      await audit('signed-in-draft');await route('投资终端');
      assert.deepEqual(await ctx.page.evaluate(`[...document.querySelectorAll(${expression(accountControls)})].map(e=>e.value)`),before);
      const controls=await ctx.page.evaluate(`[...document.querySelectorAll(${expression(accountControls)})].filter(e=>e.checkVisibility()).length`);
      assert.equal(controls,5,'normal account name/currency/opening/time/source');
      for(let i=0;i<controls;i++)await reachable(accountControls,i,true);
      await route('设置');await clickText('注销当前身份');await ctx.wait(`!!document.querySelector('.workspace-logout-confirm')`);
      await reachable('.workspace-logout-confirm button',0,true);await reachable('.workspace-logout-confirm button',1,true);
      await clickText('仍要注销并丢弃未保存输入');await ctx.wait(`!!document.querySelector('.investment-workspace.is-guest')`);
      await audit('locked');await guestControls('locked');
      return {geometry:this.geometry,viewport:this.viewport,navigation,bounds,featureReviewControls:count,normalSourceExpanded:true,draftPreservedThroughNavigation:true,explicitLogoutDiscard:true,lockedOfflineDisabled:true,webviewTabAndEnter:true,scope:'DOM navigation and WebView input; no OS mouse/keyboard or screenshot visual QA'};
    }
  };
}
