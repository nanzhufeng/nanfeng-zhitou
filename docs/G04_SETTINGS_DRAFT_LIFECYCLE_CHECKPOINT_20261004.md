# G04 正常设置草稿生命周期检查点

2026-10-04；唯一串行编码者 `01a10442-b74b-7602-91f0-e7ef43a3594c`，原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。前任 ready 后才进行产品操作，真实环境线程门禁 exit0/targetVerified=true，双方实际 gpt-6.1-sol/medium。MC-00/04/12/13：Settings 拥有未保存设置输入，Identity 按 authority/user_id 拥有页面生命周期，Ledger 继续拥有金融草稿及未确认写入的恢复语义。完整 G01–G24 未完成。

## 问题与最小修改

新公共行为测试实际 3/3 失败：功能审阅决定、默认报告币修改分别未拦截窗口关闭，同身份设置重读将 USD 草稿直接替换为 HKD。前两个 red 在关闭断言处停止，不能称 red 已执行到注销，也不是 OS 本人窗口测试。原 red 日志保留。

FeatureReviewPanel 向所属 Workspace 报告 dirty/saving；Workspace 聚合设置与既有 financialDraftState，沿用原关闭、注销确认。金融 uncertain 保留原 recoveryPage/recoveryLabel，设置不能覆盖它；仅设置草稿时继续编辑返回设置。报告币记录编辑基线版本与值，同身份重读保留输入，任意新版本阻止旧草稿覆盖；只在未修改且不是更旧版本时采用偏好。明确放弃使用最新已读设置，保存的正确回执不被较旧父属性覆盖。异 owner 和权威锁定沿既有 Identity key/卸载清除草稿，不新增第二份设置真相源。

报告币放弃入口仅有修改时呈现，关闭/注销复用既有确认，无新增常驻按键。功能审阅同步说明去留、入口、小字理由。没有 Schema、金融算法、冻结版本或 Native keyring 变更。坏设置保存回执仍只表示客户端未确认，不能证明 Native 未落库；真实版本冲突须重读，不能循环旧请求。

## 当前证据

`SettingsDraftLifecycle.interaction.mjs` 最终 7/7、零 skip/fail，7397.7248ms：关闭阻止与返回设置、注销取消及明确丢弃、两类设置草稿聚合与单项保存/放弃、同身份更新冲突、已确认保存优先于旧父属性、金融 uncertain 原领域恢复、实际 Identity 同 owner 检查/异 owner/DEVICE_REVOKED 清除。前 3/3 green 与早期 7/7 不重复累计。注入 bridge/WindowLifecycle 的实际组件路径，不冒 Native 偏好持久化或本人 GUI。

相邻原合同 29/29、零 skip/fail，15786.4611ms，含设置保存/坏回执/隐私、原关闭与注销金融恢复、会话核验与同 owner 草稿、About/来源/备份入口。最终 TypeScript exit0。Node 均单进程2048/concurrency1，无内存/超时重试。之后仅补报告币基线版本避免旧父属性覆盖，重跑最终7与tsc，再定向运行旧报告币保存及坏/过期回执合同2/2、零skip/fail、6989.945ms；此前相邻29对应修改前一版，不能冒该微调后重新运行29。

唯一 `scripts/app.ps1 -Mode release` exit0，Rust21.01s；既有 linker PDB 警告保留。固定 D 缓存，构建前 C48.25GiB/D394.88GiB、目标 EXE 无运行进程，781源码输入构建前后零差。EXE `9646F98510AE02FF4DAFF9DD2458526522619C389B75A5FB2EC5D09465878DFA`，resources `A20009895C5746B046ADD3E780067A77AD397698193705A25990553C794B5991`。6006 TIME_WAIT 在启动前被拒，未启动失败 App，改为已核空闲6094。窗口PID143312/title南枫智投 · 普通候选/Respondingtrue/handle311103896，直属helper158984/window0；finally helperStoppedtrue/listenersAfter0。只证明新源码绑定普通 EXE 的隔离启动，不冒新 Key、本人金融 GUI、原生设置保存、安装升级、签名或发布。

## 保护和下一范围

全uall WIP起始1183保留，未使用父Git/子代理/并行coder/worktree/reset/clean/缓存复制。入口起始997172/165807/165310字节须保持完整历史suffix；更早995777/164491/164293、994426/163166/163250等历史仍保留。前任21 manifest仅 FeatureReviewPanel 与 featureReviewCatalog 本轮有意差，其余19零差；费用再投28旧manifest仍只有catalog有意差、其余27零差，禁止重采旧manifest。25保护文件与330正式文件已核零差，最终继续核。历史 `g10-reinvestment-v2-adjacent.log` 原SHA119cefea…仍未恢复，historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true；旧事故、manifest、取证与独立UI副本保留，不冒恢复/零差。

下一按完整原24行继续正常可见主闭环，不能因本轮7/29绿停止，也不反复扩设置边角。G03新Key仍具体Windows写入P0，旧因果/源码无现边界安全可证修法，不清910、不旧B激活、不循环A/B、不明文或Session fallback。真实来源许可/准确率、独立可信锚、本人GUI、正式凭据、安装签名发布和跨端仍需具体安全输入，仅暂跳其受阻层。跨日期权益净再投与独立未到账、双端转移、定存本金/实际到账利息、证券 fund_contribution_legs/allocate 与 additive/general mixed 均保留，房产私募保险第一版不做。

回滚仅本轮两个组件的设置草稿修改、功能审阅新声明、新测试/证据和入口prepend；保留所有旧WIP、旧算法/Schema/历史字节。每阶段实时重核主线和自身模型；context_gate使用找到的真实rollout路径，60仅收口70前唯一同模型后继。所有源码/测试/文档/临时脚本手工apply_patch；Rust固定缓存/cargo.ps1/jobs1/stack8388608/testthreads1/真实taskArgs/LASTEXITCODE/finally。provider/正式资料/凭据/设备/本人GUI/安装发布不扩授权，所有环境禁止connectedAndroidTest。
