# First-seen orphan：父退出时间窗口不足以安全放行

2026-10-12；ROOT只读，唯一writer01a12d90，开始1779WIP保留。只做一次自有Windows短父/长子实验和归属负例回归；无APK/AVD/ADB/设备/业务测试或真实资料。当前项目范围与包仍归[PROJECT_STATUS](PROJECT_STATUS.md)、[交易App交接](M3_MIXED_TRADES_APP_CURRENT_HANDOFF_01a12d90.md)，不另建状态正文。

## 已确认事实

canonical WindowsBackend.birth调用GetProcessTimes但丢弃exit字段；Ownership只接纳父实例仍在live中的新child，first-seen orphan保持unknown。实际自有parent131444创建134362413092932431、退出134362413095122782，child179228创建134362413095024574。持续保留原parent HANDLE，parent实际退出后首次observe，真实ParentPID和birth落在parent区间，canonical仍排除child并uncertain=true；原症状在真实短生命周期里成立。

仅一次实验，`.runtime/android-identity-qa/m3-orphan-lifetime-experiment-01a12d90.json`及同名log/script。child的原创建HANDLE由自有parent DuplicateHandle至observer；finally通过原parent Popen HANDLE和child原副本HANDLE等待/回收，两对象均终态。没有按PID回收、操作未知实例或改变系统时钟；未操作172396。

## 假设边界与结论

[微软PID复用说明](https://devblogs.microsoft.com/oldnewthing/20110107-00/?p=11803/)支持保留HANDLE阻止该对象销毁及其PID复用；[ParentPID说明](https://devblogs.microsoft.com/oldnewthing/20150403-00/?p=44313/)也明确旧child可能早于当前同PID实例。[GetProcessTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes)提供UTC FILETIME创建/退出日期；[Windows时间戳说明](https://learn.microsoft.com/en-us/windows/win32/sysinfo/acquiring-high-resolution-time-stamps)区分UTC与不受系统时间变更影响的QPC。

**判断，不是本机已发生回拨的事实**：相同可观察值parent PID7/birth100/exit120、child ParentPID7/birth110，可对应新父真实child，也可对应旧父PID7的孤儿先出生UTC110、旧父退出释放PID、监控前UTC回拨、当前父复用PID7并birth100/exit120。当前原HANDLE只能绑定当前父及其后不复用，不能还原它被创建前的PID/时钟历史。现有canonical没有独立可核验的此前时钟连续性或单调进程创建标识；增加退出UTC窗口本身不能排除这一反例。实际实验只证明正常正例，不能把它泛化为无歧义归属。

未取得满足“clock rollback必须unknown”边界的严谨证明，因此**没有修改canonical/ownership/complete/资源阈值**，未采用更短采样或按名称/PID动作，也未扩Job/ETW工程。不称归属bug已修好，不回溯洗白已有PARTIAL。closed handle、查询失败、PID变化和未知exit仍走原拒绝规则。

## 回归与交接

只新增 `test_unattested_utc_lifetime_window_is_not_orphan_action_authority`：公开Ownership.observe/terminate验证时间窗即使符合也保留unknown、再次观察不洗白、无action handle或terminate。全文件 **17/17、0skip、0.057秒**，`.runtime/android-identity-qa/m3-orphan-ownership-regression-01a12d90.log`。这是假设否证与安全负例通过，没有产品修复红绿，不冒称新App或完整M3通过。

canonical SHA2cec76696442ee6766a96ded57d91f93ca8d0adabf40ce53a7382d7abaaf1491与两原App监控依赖绑定一致；原ARM complete=true/x86=false不改。App的801生产声明清单目前唯一差异是新增该验证测试脚本（其分类器将scripts中的此测试计入production），不是产品/App编译模块变化；不把原801全零差异称为当前事实，也不因此再编APK。

同层fullguard/actual模型与权限一致；原JS最后测得OK/context45.73%/effective235303。状态页旧ac677/50f55改标历史持仓包，当前交易为d250/c66。workflow无硬错误；最终1780WIP（1779原有加本交接1项），两原App收据hash再次回读精确，原complete分别true/false保持。本阶段停止源码/测试/构建，官方结束交ROOT选择下一主线或独立归属证据，不能自行扩设备/Job/ETW或重新构建。

回滚仅移除本新增回归及当前文档增量。测试改前原WIP已精确按旧构建hash恢复到`.runtime/android-identity-qa/m3-orphan-ownership-test-01a12d90-before.py`；状态快照`m3-orphan-lifetime-01a12d90-project-status-before.md`。保留原1779WIP、所有Raw/material、实验和PARTIAL收据。
