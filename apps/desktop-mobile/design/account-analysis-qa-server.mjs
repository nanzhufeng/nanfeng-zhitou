import {createServer} from 'vite';
import {readFileSync,existsSync} from 'node:fs';
import {join} from 'node:path';
const server=await createServer({server:{host:'127.0.0.1',port:17732,strictPort:true},plugins:[{name:'isolated-account-analysis',configureServer(s){s.middlewares.use(async(req,res,next)=>{
 if(req.url?.startsWith('/__analysis_market?')&&process.env.NANFENG_BENCHMARK_RECEIPT_DIR){const id=new URL(req.url,'http://127.0.0.1').searchParams.get('id');if(!['csi300','sse','sp500','ndx','fx_usdcny'].includes(id)){res.statusCode=400;res.end();return}const root=process.env.NANFENG_BENCHMARK_RECEIPT_DIR;const p=join(root,id+'-production-live.json');const meta=JSON.parse(readFileSync(join(root,'live-receipts.json'),'utf8'));res.setHeader('Content-Type','application/json');res.end(JSON.stringify({id,body:readFileSync(existsSync(p)?p:join(root,id+'-live.json'),'utf8'),fetched_ms:meta.fetched_ms}));return}
 if(req.url==='/__analysis_fixture'){res.setHeader('Content-Type','application/json');res.end(readFileSync(process.env.NANFENG_ACCOUNT_ANALYSIS_FIXTURE??'../../.runtime/account-analysis-implementation-20261105/thread33/native-report.json'));return}
 if(req.url?.split('?')[0]==='/__analysis_qa'){res.setHeader('Content-Type','text/html');res.end(await s.transformIndexHtml(req.url,'<!doctype html><html><head><meta name="viewport" content="width=device-width,initial-scale=1"/></head><body><div id="root"></div><script type="module" src="/design/AccountAnalysisQa.tsx"></script></body></html>'));return}
 next();
})}}]});await server.listen();console.log('Isolated account analysis QA http://127.0.0.1:17732/__analysis_qa');
