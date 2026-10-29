import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
export const securityFinancialTabs=['盈利预期','每股现金质量','综合复核','财务报表','财务指标'] as const;
export function SecurityFinancialTabs({page,onPage}:{page:string;onPage:(page:string)=>void}){
 return <WorkspaceSectionTabs className="security-secondary-tabs security-financial-tabs" label="公司指标" items={securityFinancialTabs} value={page} onChange={onPage} secondary/>;
}
