# G02/G16 功能审阅保存回执：客户端正常保存链检查点

2026-10-04；唯一串行编码者 `01a10430-3889-7b73-8f1c-df32e86ed99a`；原始主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。MC-00/06/12/13，Settings 拥有决定，Identity 拥有设置保存回执，Storage 继续拥有加密设置真相。完整 G01–G24 未完成。本次不改变金融算法、冻结版本、加密设计、Schema 或正式凭据，不运行 provider、本人金融 GUI、安装、签名发布或设备操作。

## 起始保护与 G03 判断

先等 `g10-reinvestment-costs-handoff-ready-01.json` 的 ready，再用真实环境线程 ID 核模型。主线和本线程 actual 均为 gpt-6.1-sol/medium，exit0/targetVerified=true。费用再投当前28项 SHA 零差，三入口994426/163166/163250字节历史后缀保留；前complete24只有其4源码有意差、无非预期差。25保护文件 SHA 和330正式目录path/bytes/mtime零差。全uall WIP起始1180项；没有父Git、子代理、worktree、reset、clean或缓存复制。

按 G03 安全反馈与因果诊断收据重新定向读锁定 Windows keyring 源码：Generic/Local/32 bytes/Flags0直接进入 CredWriteW；旧零bytes、Session及独立namespace错误8对照已经存在。源码未提供可只读证明的新根因或安全修复，不再重复四探针。922/910凭据与873归属未解析条目不等于已证容量满或可删除孤儿。新Key仍是未解决P0；不能通过重写API、旧B激活、清凭据、明文/Session fallback假放行。因此切到可以推进的正常客户端P0保存反馈。

## 问题与修复

原 FeatureReviewPanel 仅 await onSave，直接采用返回决定和版本并显示成功；Identity.run 在采用返回state前只检查隐私、报告币、AI字段，没有核对 feature_review。这会把换项或缺项的成功回执当成本人选择已保存，丢掉未保存决定。

新增共享 `featureReviewSave.ts::validateFeatureReviewReceipt`：完整key/choice集合必须与本次提交相同，枚举只能keep/adjust_entry/defer；空map用于明确取消决定，不能以省略字段代替空map。返回map必须为普通对象且自身字段存在，版本须为有效安全整数且严格递增，原版本须非负安全整数。只比较集合，不要求序列化键顺序一致，不删除未知但合法历史功能ID。FeatureReviewPanel和正常Identity.save_preferences入口共用校验；Identity在采用state前拒绝坏回执。失败保留草稿、不报保存成功、不采用坏版本，既有revision冲突/明确放弃修改合同保持。设置功能审阅沿既有入口同步声明，无新常驻按键。

“保存结果未确认”是客户端证据：坏回执、丢回执不能证明Native未落库。后续真实重试若遇revision冲突须重读核对，不循环提交旧版本。没有回滚或改写已保存设置的动作。

## 实际工程证据

专属 `FeatureReviewReceipt.interaction.mjs` 先真实执行，3/3失败：换决定替换草稿、缺项没有错误、正常Identity链接受错误map。red日志单独保留，不把编译/工具错误冒产品red。修复后3/3绿；扩展最终4/4、零skip/fail，7096.4591ms，覆盖12种丢项/加项/错误map/错误枚举/空回执/缺失或过期或小数或不安全版本、反序键正确回执、明确取消决定、Identity采用版本前拒绝，以及报告币/AI/隐私隐藏与显示四次完整map保存，expected_revision依次4/5/6/7。使用注入bridge的实际Identity组件路径，不冒真实Native或本人GUI保存。

相邻既有设置10/10、零skip/fail，7713.528ms：报告币正常与坏回执、AI许可、隐私隐藏/显示与失败草稿、功能审阅正常/写失败/版本冲突。旧安全存储反馈另1/1，97.265ms；合并前专属3+旧安全1为4/4/13930.8564ms，不重复计数。独立tsc exit0。全部Node单进程2048/concurrency1，没有内存/超时重试。

唯一 app.ps1 -Mode release 成功，Rust33.61s；原linker警告保留。构建前EXE零运行进程、固定D缓存/C D空间预核；780源码inputs前后零差。EXE `4C7049AED240CA30DDC07B4932E7FA40DBB163773DD6D2FD11F75DC2584DEC43`，资源 `A76E180BA63C2BDEF399500F3622F73A7D20DCCC0F03DCEE92647CD7147378C6`。首次隔离启动本轮脚本漏创建父目录，Native candidate_runtime.rs要求已有父目录解析，PID148740提前退出/window0，失败收据window-01保留、监听0；修正本轮脚本后同尚未创建候选root的第二次验证成功，window-02不覆盖首份。6005窗口PID158288/title南枫智投 · 普通候选/handle125387494/Respondingtrue；直属helper149904/window0；finally定向关闭、helperStopped=true/listenersAfter0。仅当前普通App隔离启动，不冒本人金融GUI、平台新Key、安装升级或发布。

费用再投28项旧manifest不重采；其中功能审阅catalog为本轮新增行有意改变，其余27项须零差。旧日志119cefea…原SHA仍未恢复，historicalLogProtectionPassed=false、singleLogKnownExceptionAuthorized=true；旧manifest/原件/事故/独立234B UI副本/取证证据保持，不冒历史零差。所有三入口prepend前995777/164491/164293字节快照在startup-01，新旧历史suffix持续核验。

## 接续完整范围

下一仍按完整原24行推进，不把本次4+10绿当全部完成。G03新Key目前无现边界可证安全修复，保留具体系统写入层缺口后继续正常P0客户端。G04设置未保存决定/报告币与关闭、注销、会话重读的草稿生命周期是可定向检查候选：当前Financial draft护栏来自Ledger，FeatureReviewPanel的dirty为本地状态；先公共行为red核实，不能以静态初筛当缺陷验收，也不要重复已绿保存回执。优先完整正常UI主闭环；跨日期基金权益净再投/在途、双端转移、定存本金与实际到账利息、既有证券additive/general mixed、全部G01–G24保留。独立可信锚、真实来源许可/准确率、本人GUI、新Key、安装/签名发布及跨端须具体安全输入，只暂跳其受阻层。

回滚范围仅本轮validator、FeatureReviewPanel/Identity接入、功能审阅新行、专属测试及本轮证据/入口prepend；保留所有原WIP与历史bytes。Rust仍固定D缓存/cargo.ps1/jobs1/stack8388608/testthreads1/真实taskArgs数组/LASTEXITCODE/finally；所有环境禁止connectedAndroidTest。每阶段重核原主线当前model/thinking，60%仅收口、70%前唯一同模型串行后继。
