export type DailyPoint={date:string;nav:string;nav_text:string;daily_percent:string|null;daily_percent_text:string;cumulative_percent:string|null;cumulative_percent_text:string;nav_line:number;daily_line:number;cumulative_line:number};
export type DailyReport={version:'ibkr-pa-daily-evidence-v1';sha256:string;account:string;currency:string;measure:'TWR'|'MWR';analysis_period:string;points:DailyPoint[];authenticity_verified:false};
export type DailyArchive={id:string;account:string;broker_account:string;currency:string;measure:'TWR'|'MWR';from_date:string;to_date:string;version:number;sha256:string;name:string;archived_ms:number};
export type DailySources={source:string;records:DailyArchive[]};
export type DailyPreview={source:string;report:DailyReport};
