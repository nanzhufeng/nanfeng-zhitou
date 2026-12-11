import {test,after} from 'node:test';
import assert from 'node:assert/strict';
import {createServer} from 'vite';
import {createElement} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
import {Window} from 'happy-dom';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {StockOverviewView}=await server.ssrLoadModule('/src/StockOverviewView.tsx');
const {EarningsExpectationsView}=await server.ssrLoadModule('/src/EarningsExpectationsView.tsx');
const {MarketPageView}=await server.ssrLoadModule('/src/MarketPageView.tsx');
const window=new Window();after(async()=>{await server.close();await window.happyDOM.close()});
function render(component,props){const root=window.document.createElement('div');root.innerHTML=renderToStaticMarkup(createElement(component,props));return root}
const noop=()=>{},stock={period:'1日',onPeriod:noop,onEarnings:noop,onCash:noop,onSources:noop};
const earnings={metric:'EPS',onMetric:noop,year:'',onYear:noop,unit:'USD/股',onDetails:noop,onResearch:noop};
const market={tab:'波动环境',onTab:noop,period:'1月',onPeriod:noop,session:'收盘',onSession:noop,metric:'两者',onMetric:noop,quotes:[],onSources:noop};
for(const [name,component,props,selector] of [['stock',StockOverviewView,stock,'.stock-price-chart'],['earnings',EarningsExpectationsView,earnings,'.earnings-step-chart'],['market',MarketPageView,market,'.market-volatility-chart']])test(`${name}: absent or invalid history has one honest empty state and no implied chart samples`,()=>{
 for(const series of [undefined,[],[{x:NaN,value:10}]]){const value=name==='market'?{vix:series??[],vxn:[]}:series;const root=render(component,{...props,series:value}),chart=root.querySelector(selector);assert.equal(chart.getAttribute('role'),'status');assert.ok(chart.classList.contains('is-empty'));assert.equal(chart.querySelectorAll('.workspace-series-empty').length,1);assert.equal(chart.querySelectorAll('line,polyline,.market-chart-y,.earnings-chart-y,.stock-chart-y').length,0);}
});
test('valid price samples keep the source order and a readable gutter above and below the line',()=>{
 const source=[{x:0,value:10},{x:1,value:20}],before=JSON.stringify(source);
 const stockRoot=render(StockOverviewView,{...stock,series:source});
 const points=stockRoot.querySelector('.stock-price-plot polyline').getAttribute('points').split(' ').map(point=>point.split(',').map(Number));
 assert.deepEqual(points.map(point=>point[0]),[0,1000]);
 assert.ok(points[0][1]<280&&points[0][1]>points[1][1]&&points[1][1]>0);
 assert.equal(stockRoot.querySelector('.stock-price-chart').getAttribute('role'),'group');
 assert.equal(JSON.stringify(source),before);
});
test('valid volatility samples retain their original coordinates',()=>{
 const source=[{x:0,value:10},{x:1,value:20}],before=JSON.stringify(source);
 const marketRoot=render(MarketPageView,{...market,series:{vix:source,vxn:[]}});assert.equal(marketRoot.querySelector('.market-chart-plot polyline').getAttribute('points'),'0,220.5 1127,147');assert.equal(JSON.stringify(source),before);
});
test('valid earnings retain original step geometry and distinct window gaps',()=>{
 const source=[{x:0,value:10,label:'10.00',date:'10-01'},{x:1,value:20,label:'20.00',date:'10-10'}],before=JSON.stringify(source);
 const root=render(EarningsExpectationsView,{...earnings,year:'FY2027',series:source,range:{min:10,max:20},current:{value:'20.00',date:'10-10'},changes:[{days:7,percent:'+2%',amount:'+0.4',history:'19.6 → 20'},{days:30,note:'该窗口历史不足'},{days:90,note:'来源期间不匹配'}]});
 assert.equal(root.querySelector('.earnings-chart-plot polyline').getAttribute('points'),'0,304 1040,304 1040,0');assert.match(root.textContent,/该窗口历史不足/);assert.match(root.textContent,/来源期间不匹配/);assert.equal(JSON.stringify(source),before);
});
test('an identical unread reason is shared once without suppressing distinct history reasons',()=>{
 const changes=[7,30,90].map(days=>({days,note:'读取口径待确认',history:'尚未读取修正'}));
 const root=render(EarningsExpectationsView,{...earnings,currentNote:'读取口径待确认',changes});assert.equal(root.querySelectorAll('.earnings-summary-grid > div').length,4);assert.equal(root.textContent.split('读取口径待确认').length-1,1);assert.equal(root.textContent.split('尚未读取修正').length-1,1);
 changes[1].history='仅有近七日资料';const different=render(EarningsExpectationsView,{...earnings,currentNote:'读取口径待确认',changes});assert.match(different.textContent,/仅有近七日资料/);
});
