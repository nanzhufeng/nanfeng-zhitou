import assert from 'node:assert/strict';import {after,test} from 'node:test';import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});const {snapshotMetrics}=await server.ssrLoadModule('/src/fundSnapshotMetrics.ts');after(()=>server.close());
const saved=[{id:'synthetic',account:'test',profile:'test',collected:1,snapshot:{version:'fund-assets-screenshot-v1',channel:'synthetic',asOf:'2026-10-28',unchanged:true,total:'200',sources:[],rows:[{code:'000001',name:'Synthetic fast NAV',amount:'100',shares:'100',navDate:'2026-10-28',held:'10',latest:'1'},{code:'000002',name:'Synthetic delayed QDII',amount:'100',shares:'100',navDate:'2026-10-28',held:'5',latest:'2'}]}}];
const histories={'000001':{code:'000001',points:[{date:'2026-10-28',nav:'1',event:''},{date:'2026-10-29',nav:'1.1',event:''},{date:'2026-10-30',nav:'1.3',event:''}]},'000002':{code:'000002',points:[{date:'2026-10-28',nav:'1',event:''},{date:'2026-10-29',nav:'1.05',event:''}]}};
test('a delayed fund cannot roll another fund daily profit back to the oldest date',()=>{
 const m=snapshotMetrics(saved,histories);assert.equal(m.rows[0].price.value,'130.00');assert.equal(m.rows[0].price.date,'2026-10-30');assert.equal(m.rows[0].price.latest,'20.00','Oct30 latest disclosed gain must not display Oct29 gain10');assert.equal(m.rows[1].price.latest,'5.00');assert.equal(m.latest,'25.00');assert.equal(m.dayDate,undefined,'mixed-date gains must not claim one common date');assert.deepEqual(m.latestDates,['2026-10-29','2026-10-30']);
});
test('a missing NAV preserves the other fund latest gain and leaves the aggregate unknown',()=>{
 const m=snapshotMetrics(saved,{'000001':histories['000001']});assert.equal(m.rows[0].price.latest,'20.00');assert.equal(m.rows[1].price.latest,undefined);assert.equal(m.latest,undefined);
});

test('a current NAV calibration must not retain a different-day screenshot daily gain',()=>{
 const current=[{...saved[0],snapshot:{...saved[0].snapshot,asOf:'2026-10-31',total:'130',rows:[{...saved[0].snapshot.rows[0],amount:'130',shares:'100',navDate:'2026-10-30',latest:'9',latestDate:'2026-10-29'}]}}];
 const m=snapshotMetrics(current,{'000001':histories['000001']});assert.equal(m.rows[0].price.latest,'20.00');assert.equal(m.rows[0].latestDate,'2026-10-30');assert.equal(m.dayDate,'2026-10-30');assert.equal(m.latest,'20.00');
});
