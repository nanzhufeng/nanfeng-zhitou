import {readFileSync,writeFileSync,mkdirSync,existsSync,unlinkSync} from 'node:fs';
import {resolve,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
const root=resolve(dirname(fileURLToPath(import.meta.url)),'..');
const app=resolve(root,'apps/desktop-mobile');
const dependency=process.env.NANFENG_QA_PACKAGE || resolve(root,'.runtime/mac-qa/package.json');
if(!existsSync(dependency))throw Error('Install Playwright into .runtime/mac-qa first; see docs/mac-evidence/README.md');
const source=readFileSync(resolve(root,'tests/fixtures/mac-handoff/display-fixture.json'),'utf8');
const fixture=resolve(root,'.runtime/ibkr-read/display-fixture.json');
mkdirSync(dirname(fixture),{recursive:true});
if(existsSync(fixture)) {
 if(JSON.stringify(JSON.parse(readFileSync(fixture,'utf8')))!==JSON.stringify(JSON.parse(source)))throw Error('Existing fixture differs; preserve it and resolve manually. No overwrite performed.');
}else writeFileSync(fixture,source,{flag:'wx'});
mkdirSync(resolve(root,'.runtime/asset-feedback'),{recursive:true});
const tests=['FundLedgerRestore.browser.mjs','PortfolioTotalSummary.browser.mjs','AppSkinPicker.browser.mjs','IdentityAssetStartup.browser.mjs'];
const selected=process.argv.slice(2);
const available=[...tests,'PortfolioMarket.browser.mjs','EastmoneyAssets.browser.mjs','IdentityAssetAutoRestore.browser.mjs','AssetExchangeRates.browser.mjs','IbkrScreenshot.browser.mjs','SettingsPresentationPages.browser.mjs','PreferenceSettings.browser.mjs','PrivacySettingsLayout.browser.mjs','SettingsDataLayout.browser.mjs','SourceSettingsLayout.browser.mjs','AiModelService.browser.mjs'];
if(selected.some(name=>!available.includes(name)))throw Error('Unknown baseline script; choose one of '+available.join(', '));
const requested=selected.length?selected:tests;
for(const name of requested){
 let text=readFileSync(resolve(app,'src',name),'utf8');
 text=text.replaceAll("createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json')",'createRequire('+JSON.stringify(dependency)+')');
 text=text.replaceAll("executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'","executablePath:process.env.NANFENG_QA_CHROME || undefined");
 if(text.replace(JSON.stringify(dependency),'').includes('C:/'))throw Error('Unmapped Windows dependency in '+name);
 const temp=resolve(app,'src','.mac-qa-'+process.pid+'.mjs');
 try{
  writeFileSync(temp,text,{flag:'wx'});
  const run=spawnSync(process.execPath,['--max-old-space-size=2048',temp],{cwd:app,stdio:'inherit',timeout:120000});
  if(run.error)throw run.error;
  if(run.status!==0)throw Error(name+' failed: '+run.status+' '+(run.signal||''));
 }finally{if(existsSync(temp))unlinkSync(temp);}
}
console.log('PASS portable synthetic browser baseline ('+requested.length+' scripts); native/device acceptance not covered');
