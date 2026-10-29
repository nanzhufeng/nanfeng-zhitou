import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import type {ReactNode} from 'react';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
/** Read-only original extraction metadata; does not extract or alter source bytes. */
export function ResearchArchiveMetadata({rows,children}:{rows:readonly (readonly [string,ReactNode])[];children?:ReactNode}){
 return <details className="research-archive-metadata workspace-source-group workspace-record-body"><WorkspaceDisclosureSummary>提取与校验信息</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={rows}/>{children}</details>;
}
export function pdfPageKind(value:string){return ({text_layer:'文字层',blank:'空白页',scan_preview:'扫描预览',ocr_text:'已识别文字',ocr_complete_empty:'识别完成，未提取文字',orientation_pending:'方向待选择'} as Record<string,string>)[value]??`未识别页类型（${value}）`;}
export function ocrOutcome(value:string){return ({text:'有可定位文字',empty:'识别完成，未提取文字',unaligned:'文字角度待调整'} as Record<string,string>)[value]??`未识别状态（${value}）`;}
export function imageEnhancement(value:string){return ({original:'原色',grayscale:'灰度',binary128:'固定阈值二值化（128）'} as Record<string,string>)[value]??`未识别增强方式（${value}）`;}
