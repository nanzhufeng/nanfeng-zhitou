# 私有 Job 整组关闭工程闭环限定通过

收口回读：现场1789WIP（1788原有加本交接1项），最终小binder全部当前指纹0diff，前轮PARTIAL与旧两ABI收据hash仍精确；workflow前后HARD_ERRORS none。最终原JS预算OK/context49.55%/effective285262，未触阈值；只是本工程阶段完成，停止源码/测试/实验后交ROOT下一具体派单。

2026-10-12；ROOT01a08ba0只读，writer01a12dc6，开始1788WIP保留。范围与状态归[PROJECT_STATUS](PROJECT_STATUS.md)，前阶段归[Job准入PARTIAL交接](M3_JOB_MONITOR_CURRENT_HANDOFF_01a12dc6.md)。本阶段仅明确停止后等待终态和一次独立自建整组关闭，不构建Native/App/APK、操作AVD/ADB/真实资料或资源资格采样；完整MASTER保持Active。

## 问题与最小修正

`AppBuildMonitor.finish`原来在canonical.terminate返回接受后立即继续，没有等待该实例原query HANDLE终态。公开异步终止fake在原finish真实红灯：complete=false且child仍在remaining，不是环境/import红灯。新增 `test_finish_waits_each_original_query_handle_before_close`。

canonical新增 `wait_terminal(item,timeout=3)`：仅已注册的原保留HANDLE，birth一致→WaitForSingleObject→明确terminal再核birth；失败保持uncertain，Job模式sticky，不另开PID。WindowsBackend.wait只接受WAIT_OBJECT_0。App finish在每个接受停止后显式用原HANDLE等待，cleanedInstances记录waitedOriginalHandle与terminal；超时/失败保留instance-terminal-unconfirmed/不complete。沿用3秒上限，不改变原资源阈值、正常清理目标选择或增加轮询架构。

红灯1/1失败与绿灯1/1通过分别在 `m3-job-close-01a12dc6-red.log`、green.log。最终当前源码统一纯回归 **43/43、0skip、0.048秒**，`m3-job-close-01a12dc6-final-pure.log`：Job10、launcher3、query5、App8、Parent17。此后未修改这些源码，因此不以旧源绿灯覆盖最终指纹。无Job模式原严格规则保留，所有旧unknown/PARTIAL不回溯改变。

## 唯一独立真实关闭实验

`.runtime/android-identity-qa/m3-job-close-live-01a12dc6.py`，同名目录 `receipt.json` / `child.json` / `own-process.log`，外层同名.log。**单次exit0、complete=true**；不覆盖或重跑前轮脚本/日志/收据。

原创建root与实际parent同为104256，正常exit0；指定child176668。本轮使用原resource真实进程表作为候选名字/ParentPID来源，具体本Job+原query HANDLE才是authority。首次观察候选3、注册3、live2：root原HANDLE已终态，python.exe child176668与其parent关系为176668的conhost.exe194452均live且具体Job核验成立。env/cwd精确保真，首次孤儿准入与原HANDLE采样正向；negative不属于本Job，sample/action拒绝，最后仅由negative原创建HANDLE独立回收。

canonical停止指定child并在其原query HANDLE等待终态后，remaining live数0；该轮conhost也在原保留HANDLE上明确终态。此时候选数1仍只对应注册且已证terminal实例，不据候选数就误判live；finally再次记录候选0/live0/注册3全部terminal，uncertain=false。所有本run query HANDLE在最后terminal证据后才ownership.close；root通过原creation HANDLE wait/reap后proc.close，Job HANDLE及negative原HANDLE各单一owner关闭，**cleanupErrors=[]、win32Failures=[]**。本轮没有关闭Job后另制造WinError6，不借旧close-case误当当前失败。

驱动在成功/失败finally都保留同一短明确12秒deadline，按canonical原query/action HANDLE证明路径尝试本run确证live成员停止/等待；unknown仅拒绝并留失败收据。实际本轮指定child等待后其余成员已自然终态，未额外强停conhost；不冒称实跑了额外活跃成员批量停止分支。没有TerminateJobObject/KILL_ON_JOB_CLOSE/按名称或PID操作/现有进程归属扩张。

**本轮观察到conhost是真实事实，但不能反推前轮未记录残留就是它，也不能给前轮补造当时清单或整组终态。** 前轮PARTIAL complete=false/ownResidualEmpty=false及SHA b8f8324ad968d110e41bfb986337f7a0b8370ab8abccaca32f6d4153d74bbd4a原样保留。

## 当前绑定与未放行

小绑定 `.runtime/android-identity-qa/m3-job-close-final-binding-01a12dc6.json` 包含当前canonical/App monitor/launcher/QA adapter、5个测试文件、真实driver及receipt/log SHA。真实receipt **921a48857254f0abdb82d805805dd3dbee7349198ab0c82d2e63b22206f04e15**，driver script SHA与原receipt精确；当前纯43日志独立绑定。这是最终文件绑定，不伪造运行前快照或完整依赖图。

旧两ABI原build收据hash与其原binder仍精确，ARM64原complete=true、x86原complete=false不改；旧App属于旧监控源码，不能称已重验新Job模式。本阶段只放行本自建监控工程关闭层，**当前App x86新Job监控、手机、两屏/8owner/折叠、真实IBKR/完整M3/正式签名交付均未放行**。ROOT下一具体派发必要当前x86 App一次验收，不能本writer自行建包/启动设备。

回滚只撤本wait_terminal/Backend.wait与App等待增量、一个新App回归及本动态文档；快照 `.runtime/android-identity-qa/m3-job-close-before-01a12dc6`。保留前阶段私有Job实现、原1788WIP、所有失败与Raw、旧PARTIAL/凭据/缓存。原JS门禁OK/context48.22%/effective275377；fullguard同层一致，实际本turn01a12dea/ROOT01a12dcc均sol/medium/never/danger-full-access，SQLite双方sol/medium/never/disabled/d127…一致。阶段完成后停止源码/测试/实验，仅收口文档核验，官方terminal交ROOT。
