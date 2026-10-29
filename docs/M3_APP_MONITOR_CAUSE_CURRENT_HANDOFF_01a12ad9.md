# App x86 监控归因与最小修复收口

2026-10-11 21:17 +08:00。唯一writer01a12ad9，ROOT01a08ba0只读；完整MASTER/M3仍Active。当前状态归[PROJECT_STATUS](PROJECT_STATUS.md)，原两ABI产物归[App交接](M3_CURRENT_APP_CURRENT_HANDOFF_01a12ad9.md)。本范围到此停止编码、构建、目标运行；无新任务、设备或发布。

## 已证实与仍未知

只检查三个假设：快照后退出竞争；身份查询额外权限；全表OpenProcess扩大窗口。旧184128/183840已无历史错误码和出生句柄，真实原因仍Unknown，不追认旧PARTIAL。

确定性红灯：原canonical观察无关900/901也OpenProcess；模拟身份可查询但VM_READ拒绝时，原0x100410返回None。最小修复只让ParentPID筛候选（known父/孤儿作种子），后续原pid+ticks/父实例/句柄核验不变；WindowsBackend.identity改0x101000、action改0x101001，没有VM_READ或查询TERM权限。采样/终止仍同句柄校验，仅已证明实例可开action；unknown不计数、不操作。

API错误按stage/pid/accessMask/Win32整数码有界聚合，不输出argv或秘密；App收据新增win32Failures。没有名称排除、PID时间猜测、改complete或降低资源门槛。API依据：[GetProcessTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes)、[GetProcessMemoryInfo](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getprocessmemoryinfo)及Windows访问权限正文；当前系统受限查询实际支持两个API。

pure3/3、canonical相邻16/16、App7/7，零skip；red与green均保留，所有假权限/外树动作均mock。实际Windows自有短root/child验证两个查询mask都可读创建时间/内存，正常退出并清理原Popen。首探针错误假定退出后OpenProcess必返87而失败；原日志/json保留。纠正探针后实际退出对象仍可打开，creationTicks相同、Wait返回0，canonical仍把首次已退出子候选保持unknown，不伪造87。本轮没有真实DACL修改或外树动作。

## 一次必要实际 App 构建

原fresh三采样10798198784/10795704320/10751598592B达6.5GiB；最低8138977280B高于3.5GiB。固定D/offline/jobs1、Node子2048、栈8MiB、600秒不变。只构建x86一次；ARM未重建，金融/产品源码未改。

原scripts/android-build.ps1正常Vite/Cargo/Gradle exit0，32.27秒；Rust dev6.29秒、Gradle15秒。793生产/591测试声明输入和10份监控源before/after稳定，非完整依赖图。实际API证据：候选114108的OpenProcess.identity在0x101000下返回Win32 **87**，因此ownershipUncertain=true/complete=false；未计数/操作候选，最终已证明残留空。这里只证实本轮返回阶段/代码，不证明出生身份或旧184128原因。较低权限及候选过滤未消除快照竞争，不可自动刷绿。

## 产物与旧证据

新x86独立审计PASS：APK2753bb47a49cd7c251deb614d33df7b507526ccde5c23ea741fe62a3c09578bf，SO145a0bae3e98eb96a96ca28fb3b3a46c01d1c34cf805dd2d80c27bcbfe515962，均与上一包字节一致；APK内SO stream、实际depfile3dist、ZIP gap4096B、实际.debug manifest及原Android Debug cert0f89bc92…核齐。同前ARM产品源码，但host监控版本不同，不能称两ABI新监控全通过。旧包受控保留，原x86PARTIAL仍false/SHA100c12ad7f3c815b3c35b35d151362a2d3e3b48dc847c01b28594f874a0ab99f。

QA目录：m3-monitor-cause-01a12ad9-{red,green,final-pure,canonical,app-pure,before,after}.{log,json}（按实际存在）；m3-bound-nav-app-monitor-fixed-01a12ad9-x86-64.json/.log；m3-app-monitor-fixed-binding-01a12ad9.json/.log；x86-64-nav-app-monitor-fixed-01a12ad9-native.d。before探针失败与新partial不改字节。当前源码/监控源及旧包保护收尾再次hash匹配。

## ROOT 下一主能力建议

停止围绕监控重复构建。建议收窄为 **FundUnit基金单位/净值→原本地资产估值与NAV→正常月档审阅**：core securities已定义FundUnit（50行），但broker_position_comparison的supported与broker_nav_comparison的来源映射仍限STK/Long/乘数1的Stock/Etf，基金单位目前属于明确主能力缺口。

下一owner先核现有来源类别/字段及基金份额、净值时点/币种、本人身份与稳定映射，沿既有金融投影计算，缺数据维持Unknown。新增语义先明确版本审阅/ADR，保旧Stock/Etf/None/v1/v2/v3字节解释；不直接给旧协议加FundUnit匹配、不同时扩Short/非单位乘数或把partial置完整。工程与真实IBKR/Query资格分层，缺真实材料只阻相应层。本阶段仅建议，未实施。

设备仍NOT RUN：原AVD资格要求build.complete，当前x86监控partial不满足；本轮不采12.5GiB资格、不启动AVD/安装/connected测试。正式发行签名、普通non-probe Release、真实来源及完整M3均未放行。ROOT/self实际turn_context及guard仍sol/medium/never/fullaccess；原JS阶段OK/context53.56%，原Token异常/权限/阈值未改。原1760WIP全保；新增确定性test和本交接，最终计数见状态收口。回滚仅本轮canonical/App诊断补丁与新test，不清原WIP、资料或凭据。

最终1762WIP；原JS OK/context55.01%/effective348945，guard权限一致、workflow HARD_ERRORS none。总收据m3-monitor-cause-01a12ad9-closure.json；声明源/10监控源及当前APK收尾hash匹配，原PARTIAL SHA100c12…完全未变。状态已区分构建/产物PASS、监控PARTIAL、设备/正式NOT RUN。此后停止本范围，ROOT派下一主要业务工作。
