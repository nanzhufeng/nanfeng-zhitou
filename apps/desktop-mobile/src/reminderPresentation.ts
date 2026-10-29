export function isActiveReminder(entry:{choice?:string;snoozed_until_ms?:number|null}|undefined,nowMs:number):boolean{
 return entry?.choice!=='close'&&!(entry?.choice==='snooze'&&(entry.snoozed_until_ms??0)>nowMs);
}
