# G04 普通 Release：市场未保存草稿注销保护缺口

2026-10-01；MC-00/03/06/09/12/13。Market拥有工具备注、线索候选及人工状态修订；主壳拥有注销/关闭保护。本轮仅新增诊断驱动和普通候选模式，无产品源码、编译、Schema、正式业务写入、身份密钥、安装或外发。结论是缺口已复现，G04未通过；诊断脚本通过不是产品门禁通过。

原主线01a08ba0-6c5c-7be1-939c-23b22d970eac、前继01a0f5f0-9a44-7473-b019-068d3312e4b5、本线程01a0f5fd-89fe-7e41-9ebd-b73a8351d2ab，SQLite只读核实际均gpt-6.1-sol/medium。起始790项WIP全保；同checkout、单一编码链，无子代理/worktree/reset/clean。

## 当前源码边界

`WorkspacePanel`访问后保留子组件，隐藏模块不卸载，所以跨模块草稿可保留。`MarketToolRegistry`的draft/uncertain、`MarketInsightPanel`的线索输入及修订状态、`MarketReviewPanel`的reason/preview/accepted均为面板私有状态。

Ledger的市场工具及线索挂载未传公共草稿登记回调；TerminalPanel的MarketReviewPanel挂载也未传登记回调。Ledger的exitDraftDirty及uncertain聚合只采集已接入的账务、文件、研究、估值及注册表状态。InvestmentWorkspace的requestLogout只在聚合dirty/uncertain为真时展示workspace-logout-confirm，否则直接onLogout。关闭监听使用同一聚合条件，但本轮没有带市场脏草稿实际关窗，不把源码判断称关窗复现。

这是通过普通Release注销路径确认的缺口；不把三个面板源码未登记单独当作全部行为确证，不把此缺口归因于网络或身份限流。

## 复现与观察收据

复用A `.runtime/g06-candidate-native-gZQYlJ/data`、5962、本人73afa16fa57bc14536fa39203b377ee2，normalActivation=false。密码仅自动读同根identity-service-v1/g03-synthetic-password.txt，未输出/上传；B不动。

1. 普通同本人登录→投资终端已打开本人账本→公开只读动作读取完整保存事实。市场现有一条G19线索、一条人工修订、一条原件关联及一条工具备注，不创建新来源。
2. 正常打开首工具“登记本人使用情况”，改版本、状态、关联、权限说明及备注5控件为合成未保存输入；不保存。正常打开手动线索，填写标题、HTTPS合成地址、发布/观察时间、观点、信心度、关联既有证券、主题、支持/反对摘要及影响11控件；不保存。原G19线索“人工修订状态”改strengthened及合成理由2控件；不保存。
3. 共18个input/textarea/select完整value/checked/disabled跨首页、投资终端、基金中心、组合、公司研究、估值、机会观察、投资日志与会议、提醒中心、市场观察台十模块deepEqual。公开只读动作完整保存事实与开始相同。
4. 设置→正常“注销当前身份”→直接成为访客，workspace-logout-confirm不存在，三个编辑表单卸载。没有“继续编辑/明确丢弃”选择。本轮未主动确认丢弃这18个输入。
5. 正常关候选窗口→同根同本人重登→完整保存事实deepEqual。市场线索标题/地址/观点为空，备注和修订编辑器不存在；合成未保存输入丢失。最后正常关闭，候选App/Node残留0。

完整观察`.runtime/g04-ordinary-market-draft-gap-observation.json`明确kind=diagnostic-observation、productDraftGatePassed=false、logoutGuard=false、unsavedInputsLostOnLogout=true、confirmedWrites=false。保存事实包含完整账户/证券/文件、研究scope/facts/questions、估值scope/facts、完整决定/关联、复盘与会议、市场线索/修订/原件关联/备注，不称全数据库表。

最终`.runtime/g04-ordinary-market-draft-native-logout.log`诊断1/1、零skip，21.1131138秒/总21.2058562秒。这证明观察可复现及已保存数据保护，不是G04绿色验收。首轮first.log 25.8478037秒红因驱动错写“注销并锁定”，尚未执行注销；改成源码实际“注销当前身份”后观察完成。两轮日志保留，不修产品、不改120次/60秒限流、不扩大超时/内存；Node及子进程2048MiB且串行，环境finally恢复。两个驱动语法检查通过。

## 独立交叉核对与产物保护

Python独立比较本轮before与上一普通会议草稿before的account/securities/files/research/valuation/journal/review/meeting，完整逐字段相同；市场四个完整目录分别与G19 ids的insight/review/link/note完全相同。会议均start0 selection，不排除持久字段。仅既有account snapshot.as_of_ms与meeting now_ms读取时钟按原合同去掉。独立证据`.runtime/g04-ordinary-market-draft-independent-cross-receipt.json`。

账户1234.56/SHA4820c5b6、三文件三证券、八研究事实、两完整冻结决定及原DCF保持；本轮没有新增证券历史/负债/FX/基金范围快照，不称这些全表本轮重新验证。普通schema2 EXE SHA6327D49786541EE138990D2FB29130721382D87A725B9A7B7072F77871ADA571，资源E15D49BA1B08D5463F964C8A255C69688AFAE05AA52F14C3EB4FF2A598BCCE34、3184文件开始/结束独立重核一致，全部probe false。默认330/metadata5526ca84、旧Release129372/SHA4F78184B响应与Node2244/17365保持。artifact-before/recheck.json与主native-receipt保留。

## 待修边界与接续

产品修复应让市场工具备注、线索及状态修订、市场证据审阅的dirty/uncertain/原范围接入既有公共生命周期，正常取消与确认读回再清草稿。特别是工具保存uncertain不能只在面板内锁按钮。需要产品源码修复和普通Release重建后行为验收；本轮授权仅验收驱动，不执行该修复，也不通过修改合同免除保护。

市场证据审阅暂未执行：A当前账户无成交/持仓，TerminalPanel只在positions下挂载该面板；本轮未读原始行情目录，不能说全库无市场证据，也不造持仓/报价以挂载审阅。市场预览取消、草稿直接关窗、结果未知保存、全部重登默认字段仍待验。本轮无市场写入，未调用线索保存/状态确认/工具保存/市场排除确认。

下一主要目标先核G11普通Release研究分支对照及证据立场/版本追溯的正常主能力。旧V06_RESEARCH_BRANCH_COMPARISON_VALIDATION仅旧probe不替代普通；当前A两正式版本均main，不预设存在同截止不同冻结分支。先核实际来源、合同与普通收据；来源不足暂跳，已有完整绿不重复。仍不修改产品源码/编译，不重复本市场诊断或既有金融/会议/来源/三表单及G19/G13/G11/G12保存链，不扩恢复/基金收益/通知边角。G01–G24不整体放行。

B/所有新密钥CredWriteW8、G15/G20缺真实Endpoint凭据、有效卖后/成交/基金/行情来源缺失暂跳。永久禁connected*AndroidTest/设备/浏览器编辑器窗口/真实资料凭据变更/外发/全局规则记忆修改。OS鼠键、多DPI、安装、生产身份、长期及扫描OCR/复杂Office未验。

动态文档原字节快照`.runtime/g04-ordinary-market-draft-before-doc-sync`，旧next原字节归档`docs/archive/next-codex-prompt-before-g04-ordinary-market-draft-20261001.md`。回滚只逆补本轮诊断模块/驱动模式及动态文档，不清A/B或原WIP。


阶段结束，本线程已停止源码/测试/构建，仅交接派发回核。当前793项WIP，起始790全保；workflow hard_errors=[]，本线程精确rollout context_gate 47.89%OK。主要目标从市场草稿诊断转研究分支对照/来源追溯，按阶段变化唯一同模型串行接续，不因累计raw tokens派发。

唯一后继01a0f608-f1be-78d3-b40b-f2bc78e71292显式model=gpt-6.1-sol/thinking=medium创建；SQLite两次只读回核原主线/本线程/后继actual一致，wait_threads确认active/inProgress且已开始普通研究证据只读核验。前继01a0f5fd保持停止源码/测试/构建，仅交接回核，793项WIP全保，无并行编码链。
