import assert from'node:assert/strict';import{readFileSync,readdirSync}from'node:fs';
let rules=0;const violations=[];
for(const name of readdirSync('src').filter(n=>n.endsWith('.css'))){const css=readFileSync('src/'+name,'utf8');for(const m of css.matchAll(/([^{}]+)\{([^{}]*)\}/g)){
 const selector=m[1];
 if(name!=='workspace-chrome.css'&&/(?:^|;)\s*--chrome-(?:bar-(?:height|pad|inline-pad)|rendered-height)\s*:/.test(m[2]))violations.push({name,selector:selector.trim()});
 if(!/\.investment-topbar(?:\[[^\]]*\]|:not\([^)]*\))*\s*$/.test(selector))continue;
 if(!/(?:^|;)\s*(?:height|min-height|max-height|padding|padding-top|padding-bottom|padding-block|top|margin-top)\s*:/.test(m[2]))continue;rules++;
 if(name!=='workspace-chrome.css'&&!selector.includes(':not([data-topbar-kind])'))violations.push({name,selector:selector.trim()});
}}
assert.deepEqual(violations,[],'only the shared chrome owner may assign topbar geometry; old prototypes must explicitly exclude shared headers');
const surface=readFileSync('src/systemSurface.ts','utf8');assert.ok(!surface.includes('setHeaderEdge'),'page/skin changes cannot move native top ownership');
for(const file of ['src/InvestmentWorkspace.tsx','design/PreviewShell.tsx'])assert.ok(readFileSync(file,'utf8').includes('data-chrome-layout="safe-viewport"'),'production and preview adopt the same shell contract');
console.log(`PASS chrome ownership guard: ${rules} geometry rules, production/preview shared shell, no page-controlled native edge toggle`);
