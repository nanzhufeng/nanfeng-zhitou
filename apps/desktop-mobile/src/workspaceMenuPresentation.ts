import type {WorkspaceIconName} from './WorkspaceIcon';
type Presentation={group:string;name:string;icon:WorkspaceIconName};
const entry=(group:string,name:string,icon:WorkspaceIconName):Presentation=>({group,name,icon});
const entries:Record<string,Presentation>={
 '版本管理':entry('估值管理','版本管理','clock'),
 '估值来源':entry('估值管理','来源口径','provenance'),
 '导入持仓与本金':entry('资料管理','导入资产','import'),
 '导入持仓资料':entry('资料管理','导入资产','import'),
 '导入截图':entry('资料管理','导入截图','import'),
 '查看报表':entry('资料管理','资产报表','report'),
 '查看行情':entry('资料管理','查看行情','holdings'),
 '导入记录':entry('资料管理','导入记录','clock'),
 '持仓资料来源':entry('资料管理','持仓来源','provenance'),
 '资料来源':entry('资料管理','资料来源','provenance'),
 '来源与口径':entry('资料管理','来源口径','provenance'),
 '月报与自动更新':entry('资料管理','自动更新','sync'),
 'IBKR 数据归档 · Flex 与官方 PDF':entry('资料管理','盈透归档','archive'),
 '结单与归档':entry('资料管理','结单归档','archive'),
 '本地账本':entry('账户与资金','本地账本','book'),
 '交易账本':entry('账户与资金','交易账本','book'),
 '截图持仓':entry('账户与资金','截图持仓','holdings'),
 '账户与录入管理':entry('账户与资金','账户管理','accounts'),
 '账户与口径':entry('账户与资金','账户口径','accounts'),
 '定存与负债管理':entry('账户与资金','定存与负债','savings'),
 '平台与对账':entry('账户与资金','平台对账','building'),
 '交易确认':entry('账户与资金','交易确认','check'),
 '资产变动':entry('资产分析','资产变动','changes'),
 '资产分析':entry('资产分析','资产分析','asset'),
 '收益分析':entry('资产分析','收益分析','trend'),
 '配置分析':entry('资产分析','配置分析','asset'),
 '风险分析':entry('资产分析','风险分析','shield'),
 '底层暴露':entry('资产分析','底层暴露','grid'),
 '净资产与负债来源':entry('资产分析','资产与负债','balance'),
 '身份多币种汇总与历史审阅':entry('资产分析','币种与汇总','exchange'),
};
export function workspaceMenuPresentation(label:string,icon:WorkspaceIconName):Presentation{return entries[label]??entry('其他功能',label,icon);}
export const workspaceMenuGroups=['资料管理','账户与资金','资产分析','估值管理','其他功能'];
