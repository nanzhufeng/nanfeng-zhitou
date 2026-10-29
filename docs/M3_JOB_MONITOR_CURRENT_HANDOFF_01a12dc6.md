# 私有 kernel Job 监控：准入正向，整组关闭未放行

2026-10-12；ROOT01a08ba0只读，writer01a12dc6。本阶段仅scripts canonical/App monitor与最小QA启动适配，不改金融/UI/权限/资源阈值；完整项目保持Active，范围与摘要归[PROJECT_STATUS](PROJECT_STATUS.md)。开始1783WIP保留；未reset/clean/worktree/新thread/subagents/构建/AVD/ADB/资源资格采样。

## 已实现的工程能力

- `scripts/windows_job_launcher.py`：原命令/env/cwd/流与CREATE_NO_WINDOW，原创建root CREATE_SUSPENDED→新私有unnamed/noninheritable无limits Job→原root HANDLE Assign与具体Job成员核验→Resume原thread HANDLE。直接调用现Python `_winapi.CreateProcess`与ctypes，无Popen对象拥有这些HANDLE；poll/wait/close单一owner。仅支持当前QA参数列表与继承/file/DEVNULL/STDOUT流，不实现shell/PIPE框架。
- canonical `Ownership` 可选明确 `job_handle`，authority为kernel-job；无Job仍为原parent-instance模式。Job PID列表只作候选；原query HANDLE的birth/alive/具体本Job成员关系准入、采样前重核，动作另开action HANDLE后也核birth/alive/membership。false/error/identitylost/closedjob持续拒绝；旧unknown/旧receipt不洗白。
- Native alive_state为True/False/None，只有WAIT_OBJECT_0是终态；WAIT_FAILED保持unknown。官方Job ID列表assigned/listed必须相等且容量足够，有界三档查询仍不完整则None/不complete。
- App monitor选择proc.job_handle并保留启动失败Win32诊断、终态后关闭launcher；`.runtime/android-identity-qa/m3-bound-qa-build.py`改用新launcher，原env/cwd/命令/阈值/监控流程不变，JobLaunchFailure记录阶段/Win32码及原root清理。不启用任何Job限制、breakaway、KILL_ON_JOB_CLOSE或TerminateJobObject。
- 新helper明确列入实际dependency_hashes；当前只读这些入口的6文件绑定中helper hash精确。这是指定入口加载链，不冒称完整依赖图或原Native24+7仍0diff。新增源码已改变当前监控指纹，旧App监控不是本源码重验。

## 验证分层

原公开first-seen orphan行为red **1/1失败**：旧规则在parent退出后返回空集合，不因import/配置错误失败；`.runtime/android-identity-qa/m3-job-monitor-01a12dc6-red.log`。显式新Job模式初绿8/8；launcher纯生命周期3/3。原Parent-instance17/17、identity query3/3、App seam7/7在首次改动后通过；这些日志保留，不冒称此后每次细化都重跑旧绿。

ROOT指出WAIT_FAILED与候选列表完整性边界后，新针对性 **14/14、0skip**，`m3-job-monitor-01a12dc6-final-pure.log`；随后补精确action HANDLE末次重核并单独正向行为 **1/1**，`m3-job-monitor-01a12dc6-action-regression.log`。最终启动失败诊断/适配收据字段及action open失败sticky细化只做源码语法检查；未执行App构建证明它们。不要把历史纯绿数量简单相加称为同一最终源码全套测试。

## 唯一真实新launcher实验：PARTIAL

脚本 `.runtime/android-identity-qa/m3-job-launcher-live-01a12dc6.py`；同名目录receipt.json、child.json、零字节own-process.log及外层同名.log。**单次exit1、complete=false**，不覆盖前轮旧实验，不重试。

original root/实际parent同为163748；child91664；自建negative152352。真实env/cwd保真，parent正常exit0后child仍alive，canonical首次准入与原HANDLE采样通过；negative不在具体Job、不是候选，sample/action拒绝。指定child通过确证action HANDLE停止且原query HANDLE等待终态。Job关闭后query/observe/sample/action全部拒绝，预期WinError6只来自关闭Job的负例QueryInformationJobObject；**没有前轮Popen析构错误**。

但停止指定child后 **ownResidualEmpty=false**，uncertainBeforeClose=false。当时未记录其余live成员逐实例清单；驱动随后o.close使finally跳过其余成员清理。receipt中的allControlHandlesClosed仅证明控制HANDLE关闭，不能证明所有自建组对象终态。**不能称整组干净、monitor ready、手机解阻或产品修复完成**。不能事后按PID补查/操作或补造当时清单。

只读sys.executable与resolve均为`C:/Users/Administrator/AppData/Local/Programs/Python/Python313/python.exe`，root与actual parent一致。多层解释器/redirector只是未证伪假设，当前证据不能确定剩余原因；原日志没有更多内容。ROOT已明确下一阶段另授权“所有kernel-proved live成员逐HANDLE停止/等待、逐实例收据”，本阶段不越权再运行。

## 保留与下一步

旧两ABI原build receipt hash仍与原binder一致：ARM complete=true、x86=false/PARTIAL不改；未重编App/APK/Native或读取真实资料，手机/正式发行/完整MASTER均未放行。最初实验Popen析构WinError6及acceptedComplete=false审计原样保留，不以新路径的局部正向洗白。

回滚快照 `.runtime/android-identity-qa/m3-job-monitor-before-01a12dc6` 保存原canonical/App monitor/QA adapter/PROJECT_STATUS。只撤本Job增量与新增纯测试/launcher/状态，不清1783原WIP、缓存、凭据、原PARTIAL或实验收据。最终观测WIP1787（新增交接前口径），不把总数变化都推定为本阶段归属。

本阶段启动fullguard SQLite双方sol/medium/never/disabled、fingerprint d127…一致；实际ROOT turn01a12dcc与本turn01a12dd2同sol/medium/never/danger-full-access。原JS预算最后OK/context43.51%/effective237581，官方证明真UTC刷新/完整归档hash、原继承计数与阈值不改。workflow前置HARD_ERRORS none，AGENTS软长度警告保留；本阶段收口后停止源码/测试/实验，仅文档与核验，官方terminal交ROOT派下一阶段。

官方依据：[Job继承](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects)、[具体HANDLE成员查询](https://learn.microsoft.com/en-us/windows/win32/api/jobapi/nf-jobapi-isprocessinjob)、[Assign与nested约束](https://learn.microsoft.com/en-us/windows/win32/api/jobapi2/nf-jobapi2-assignprocesstojobobject)、[完整PID列表](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_process_id_list)。

收口后现场1788项WIP；workflow前后HARD_ERRORS none。真实原receipt SHA b8f8324ad968d110e41bfb986337f7a0b8370ab8abccaca32f6d4153d74bbd4a，complete=false/ownResidualEmpty=false回读仍保持；PROJECT_STATUS最新段已指向本交接。最后少量action重核/启动失败诊断字段细化晚于该真实轮，不能把该单次PARTIAL当最终源码重新真实验收。当前只允许后续ROOT具体派单。
