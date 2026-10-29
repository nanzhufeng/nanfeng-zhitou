import {copyFileSync,existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync} from 'node:fs';
import {createHash,randomUUID} from 'node:crypto';
import {dirname,join,resolve,relative,isAbsolute} from 'node:path';
import {fileURLToPath} from 'node:url';
const repo=resolve(dirname(fileURLToPath(import.meta.url)),'../../..');
const source=join(repo,'apps/pdf-parser/node_modules/pdfjs-dist'),parent=join(repo,'target');
const final=join(parent,'pdf-parser-package'),stage=join(parent,`pdf-parser-stage-${randomUUID()}`),marker='nanfeng-pdf-bundle.json';
const version=JSON.parse(readFileSync(join(source,'package.json'),'utf8')).version;
if(process.platform!=='win32'||version!=='6.3.289')throw Error('Expected Windows PDF.js 6.3.289');
const node=join(parent,'identity-service-package/node.exe');
if(!existsSync(node))throw Error('Stage the existing identity Node runtime first');
if(JSON.parse(readFileSync(join(parent,'identity-service-package/nanfeng-identity-bundle.json'),'utf8')).node!==process.versions.node)throw Error('Staged Node runtime version differs from build');
const within=p=>{const suffix=relative(parent,resolve(p));if(!suffix||suffix.startsWith('..')||isAbsolute(suffix))throw Error('PDF package escapes target');};
within(final);within(stage);
if(existsSync(final)&&!existsSync(join(final,marker)))throw Error('Preserving non-generated PDF directory');
mkdirSync(stage,{recursive:true});
let backup;
try{
 const hashes={};
 const copy=(from,to)=>{if(!lstatSync(from).isFile())throw Error('PDF asset must be a regular file');mkdirSync(dirname(to),{recursive:true});copyFileSync(from,to);hashes[relative(stage,to).replaceAll('\\','/')]=createHash('sha256').update(readFileSync(to)).digest('hex');};
 copy(join(repo,'apps/pdf-parser/src/worker.mjs'),join(stage,'src/worker.mjs'));
 for(const file of ['LICENSE','package.json','legacy/build/pdf.mjs','legacy/build/pdf.worker.mjs'])copy(join(source,file),join(stage,'library',file));
 const cmaps=readdirSync(join(source,'cmaps')).filter(f=>f.endsWith('.bcmap')||f==='LICENSE');
 if(!cmaps.includes('LICENSE')||!cmaps.includes('UniGB-UCS2-H.bcmap'))throw Error('CMap assets/license missing');
 for(const file of cmaps)copy(join(source,'cmaps',file),join(stage,'library/cmaps',file));
 // No canvas, native addons, render assets, WASM, ICC, fonts or source maps.
 writeFileSync(join(stage,marker),JSON.stringify({format:1,parser_version:'pdfjs-6.3.289-text-layer-v1',node:process.versions.node,lockfile_sha256:createHash('sha256').update(readFileSync(join(repo,'pnpm-lock.yaml'))).digest('hex'),files:hashes})+'\n',{flag:'wx'});
 if(existsSync(final)){backup=join(parent,`pdf-parser-previous-${randomUUID()}`);within(backup);renameSync(final,backup);}
 try{renameSync(stage,final);}catch(error){if(backup)renameSync(backup,final);backup=undefined;throw error;}
 if(backup)rmSync(backup,{recursive:true});
 console.log(`Windows PDF text runtime staged: ${Object.keys(hashes).length} files; Node reused`);
}catch(error){if(existsSync(stage))rmSync(stage,{recursive:true});throw error;}
