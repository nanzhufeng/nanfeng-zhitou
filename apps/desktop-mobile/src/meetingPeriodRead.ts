export type ReadMeetingCalendar={frequency:'monthly'|'quarterly';start_month:string;offset_minutes:number};
export type ReadMeetingPeriod={index?:number;label:string;calendar_start_ms?:number;from_ms:number;to_ms:number;due_ms:number};
export function meetingPeriodLabel(label:string):string {
 const month=/^(\d{4})-(0[1-9]|1[0-2])$/.exec(label),quarter=/^(\d{4})-Q([1-4])$/.exec(label);
 return month?`${month[1]}年${Number(month[2])}月`:quarter?`${quarter[1]}年第${quarter[2]}季度`:label;
}
export function fixedMeetingOffset(minutes:number|undefined):string {
 if(minutes===undefined||!Number.isInteger(minutes)||minutes< -840||minutes>840)return '待核对';
 const value=Math.abs(minutes);return `UTC${minutes<0?'-':'+'}${String(Math.floor(value/60)).padStart(2,'0')}:${String(value%60).padStart(2,'0')}（固定）`;
}
/** Verify the original returned period identity and boundary shape; never calculate a calendar here. */
export function matchesMeetingPeriod(meeting:{calendar:ReadMeetingCalendar;index:number}|null,period:ReadMeetingPeriod|null,prepared:number):boolean {
 if(!meeting)return period===null;
 if(!period||period.index!==meeting.index||!Number.isSafeInteger(period.index)||period.index!<0)return false;
 const times=[period.calendar_start_ms,period.from_ms,period.to_ms,period.due_ms,prepared];
 if(times.some(v=>!Number.isSafeInteger(v)||v!<0||v!>253402300799999))return false;
 return period.calendar_start_ms===period.from_ms+1&&period.due_ms===period.to_ms+1&&period.from_ms<period.to_ms&&period.due_ms<=prepared&&(meeting.calendar.frequency==='monthly'?/^\d{4}-(0[1-9]|1[0-2])$/.test(period.label):/^\d{4}-Q[1-4]$/.test(period.label));
}
