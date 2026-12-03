export type FlexDailySummary={sha256:string;account:string;from_date:string;to_date:string;days:number;executions:number;cash_records:number;position_records:number};
export type FlexDailyPreview={source:string;summary:FlexDailySummary};
export type FlexDailyArchive={id:string;account:string;broker_account:string;from_date:string;to_date:string;version:number;sha256:string;name:string;archived_ms:number};
export type FlexDailySources={source:string;records:FlexDailyArchive[]};
export type FlexDailyReply={broker_flex_daily_preview?:FlexDailyPreview|null;broker_flex_daily_archive?:FlexDailyArchive|null;broker_flex_daily_sources?:FlexDailySources|null};
export function validateFlexDailySources(value:FlexDailySources|null|undefined){if(!value||!/^[0-9a-f]{64}$/.test(value.source)||!Array.isArray(value.records)||value.records.length>1200||value.records.some(r=>!/^[0-9a-f]{64}$/.test(r.id)||!/^[0-9a-f]{64}$/.test(r.sha256)||!/^U\d+$/.test(r.broker_account)||r.version<1||!/^\d{4}-\d{2}-\d{2}$/.test(r.from_date)||r.to_date<r.from_date))throw Error('invalid Flex sources');return value}
