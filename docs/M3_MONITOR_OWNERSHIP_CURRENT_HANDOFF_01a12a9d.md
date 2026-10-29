# M3 验收监控实例归属安全接续

2026-10-11 19:18 +08:00；唯一owner01a12a9d-e957-7723-b926-ef0fafc7f55d，ROOT01a08ba0-6c5c-7be1-939c-23b22d970eac只读。完整MASTER/M3仍Active，不转M4；工程主线与金融现状看[PROJECT_STATUS](PROJECT_STATUS.md)及[ETF NAV原交接](M3_ETF_NAV_CURRENT_HANDOFF_01a12a6d.md)。没有新金融能力、App编译、设备或发布。

## 原问题与修复范围

原基础监控器仅按ParentPID递归：根90172被复用后，将启动前的156104/VBCSCompiler及126104/conhost认作自有残留，使restore-bound业务exit0但complete=false。原创建时间证据和部分收据保留，不能靠改complete或排除名称刷绿。

只改 `.runtime/android-identity-qa/m3-so-01a1296a-monitor.py`；新增canonical `scripts/monitor_process_ownership.py`与纯测试 `scripts/test_monitor_process_ownership.py`。position/nav两层wrapper未改。根从Popen保留句柄读取原始FILETIME ticks；归属以(pid,ticks)及已证明父实例统一追踪。新子必须不早于实际父实例、父子句柄仍匹配；已证明孤儿可保留历史实例，首次晚发现孤儿不猜。PID复用、未知创建时间、父实例变化拒绝归属/操作，未知关联使完整性不放行。

候选全系统查询只申请0x100410，不含TERMINATE；采样在已保留查询句柄上核对实例。清理仅接受known内不可变canonical对象；已证明子实例才打开动作句柄0x100411，并在同一动作句柄验证birth/alive后terminate。根沿用Popen原句柄。没有裸PID kill或taskkill /T；正常清理只保留原vctip helper边界，其他合法残留保持未完成。超时按已证明实例处理，无法安全停止根时只等待3秒后记录root-not-safely-stopped，不退回树杀。

实际加载nav/position/base/helper四份源码哈希纳入before/after绑定，原wrapper单文件monitorSHA仍保留兼容字段，不冒称全部依赖图。新增显式--reuse仅在现有EXE及旧restore-bound声明输入哈希匹配后直接执行，避免编译；资源门槛位于该分支之前。

## 已验证与未验证

- 真实red：提取原基础ParentPID闭包，在纯数据fixture中断言应仅归属新根，原实现错误纳入156104/126104，1项失败；`m3-monitor-ownership-01a12a9d-red.log`。
- 最终纯测试 **16/16，0失败/0skip，0.043秒**，`m3-monitor-ownership-01a12a9d-startup-green.log`。此前13例保留，增加真实监控启动异常分支AST的mock根清理、终止失败仍finally等待及已退出根只wait；其余覆盖合法多级、实际旧树时间反例、根/子PID复用、父实例变化、创建时间不可读、已证明/首次孤儿、清理前实例变化、同key伪实例、动作句柄竞态与查询权限分离、加载基础源码变动绑定。全部backend/Popen为mock，不操作实际外树。
- helper/基础监控语法检查通过；四份监控依赖实际绑定。当前EXE SHA **0c305464d13a1acca274a995a58b445393ccb0f91ae956e02ee57368988e27c2**，旧绑定35项声明输入当前0漂移；不是完整依赖图。
- 当前实际原监控复核 **NOT RUN / 资源阻断**：单次fresh可用提交7797276672字节，但其后三次原startup采样未满足6979321856字节。runner在 `assert min(startup)>=START` 退出，尚未Popen目标EXE，未生成规范native收据。三次最小值原代码未记录，因此为Unknown，不编造数值。不重新采样刷资格。日志 `m3-monitor-ownership-01a12a9d-restore-runner.log`。
- 当前汇总 `.runtime/android-identity-qa/m3-monitor-ownership-01a12a9d-closure.json` 明确nativeRecheck.started=false/complete=false；它是纯测试与阻断汇总，不能冒称实际监控complete=true。旧partial全字节SHA不变且complete仍false，三份旧legacy原件SHA不变。

所有证据位于 `.runtime/android-identity-qa/`。未重跑NAV业务/8UI合同、大套、全App或Rust编译。原Start6.5GiB/Stop3.5GiB/LIMIT600/offline/jobs1/D固定缓存/8MiB栈/Node2048均保持，不扣外进程内存改变门槛，不扩大heap/pagefile。

## 恢复与安全

下一由ROOT安排：资源真正满足原三次启动门槛时，以新标签运行：`$env:M3_ETF_NAV_LEGACY_MODE='restore'; python .runtime/android-identity-qa/m3-etf-nav-monitor-01a12a6d.py <unique-tag> --reuse --restore-old-etf-nav`。实际EXE和声明输入变化则拒绝复用，不编译未变Rust或重造旧金融材料。只有实际新规范收据complete、实例残留为空、四份监控源码稳定，才可放行原生监控层。真实Windows句柄/失败清理尚未由本轮目标运行证明，纯mock不能替代。

当前无目标运行实例可清理；未读取私有日志正文、操作主手机/AVD/其他项目进程/真实数据、发布、reset/clean或改安全配置。原1750WIP保留。状态快照 `m3-monitor-ownership-01a12a9d-project-status-before.md`；回滚仅反向撤本任务基础监控补丁、helper/test与状态增量，不回滚金融WIP或改写旧收据。最后预算JS/模型与权限回核后本owner停止源码/测试/运行，交ROOT协调工程主线，不自建任务。

ROOT于本阶段追加授权：根创建时间不可读时，也须用本次刚创建根的Popen原句柄terminate并在finally等待，不留根无监控运行。canonical stop_created_root只接受该原Popen对象，不开PID、不枚举或操作未证明子树；cleanupAttempted=true、rootStopped/exitCode及终止/等待错误均如实记录，unprovenSubtreeState=unknown-not-enumerated、ownershipUncertain=true、complete=false保持。根终止/等待确实失败时须ROOT接管，不回退PID/T树杀。本机Python标准库只读核terminate/_wait实际使用self._handle；没有调用真实终止API。原异常分支纯mock红灯为根未终止，保留startup-red.log（14例中1失败）；新16例已绿，但真实Windows失败分支与Native恢复仍未演练。

最终现场1753项（原1750加helper/test/专项交接3项）；仅移除本轮新helper生成的单个pyc，未清任何旧缓存或WIP，监控进程内禁写该bytecode。workflow HARD_ERRORS none，AGENTS长度软警告保留；原JS最终预算OK/context38.45%/effective194680，父证明官方刷新且安全配置未改。ROOT/self actual model与权限再次匹配sol/medium/never/fullaccess。本owner至此停止源码、测试与目标运行，等待ROOT接管，不自建任务。

19:32启动清理补充后仍1753WIP；最新原JS预算OK/context40.64%/effective213753，workflow无硬错误、旧partial哈希仍相同。没有重新启动Native或刷新资源资格。本次补充收口后再次停止执行，回ROOT工程主线。
