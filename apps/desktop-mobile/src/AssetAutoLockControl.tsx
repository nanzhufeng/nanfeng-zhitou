import type {useAssetAccess} from './useAssetAccess';
export function AssetAutoLockControl({access}:{access:ReturnType<typeof useAssetAccess>}){
 if(!access.required)return null;
 return <label className="asset-auto-lock-control"><span>离开 App 后锁定</span><select aria-label="资产自动锁定时间" value={Math.max(30,access.status?.autoLockMinutes??30)} disabled={access.busy||access.blocked} onChange={e=>void access.request('set_auto_lock',Number(e.target.value))}>{[[30,'30分钟'],[60,'1小时'],[120,'2小时'],[240,'4小时'],[480,'8小时'],[720,'12小时'],[1440,'24小时']].map(([value,label])=><option key={value} value={value}>{label}</option>)}</select></label>;
}
