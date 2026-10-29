import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {formatWorkspaceTime} from './workspaceTime';
import {meetingPeriodLabel,fixedMeetingOffset,type ReadMeetingCalendar,type ReadMeetingPeriod} from './meetingPeriodRead';
export function MeetingPeriodView({calendar,period}:{calendar:ReadMeetingCalendar|undefined;period:ReadMeetingPeriod}){
 return <section className="workspace-source-group workspace-record-body" aria-label="会议归档期间"><h4>会议归档</h4><WorkspaceRecordFields rows={[["归档期间",meetingPeriodLabel(period.label)],["会议频率",calendar?.frequency==='monthly'?'月度':calendar?.frequency==='quarterly'?'季度':'待核对'],["固定时差",fixedMeetingOffset(calendar?.offset_minutes)],["期次",Number.isSafeInteger(period.index)?`第 ${period.index!+1} 期`:'待核对'],["开始时间",formatWorkspaceTime(period.calendar_start_ms??period.from_ms+1)],["结束时间",formatWorkspaceTime(period.to_ms)],["归档到期",formatWorkspaceTime(period.due_ms)]]}/><details><summary>原日历记录</summary><pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{JSON.stringify({calendar,period},null,2)}</pre></details></section>;
}
