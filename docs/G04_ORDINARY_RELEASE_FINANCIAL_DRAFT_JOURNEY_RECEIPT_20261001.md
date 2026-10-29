# G04 普通 Release：金融底座、组合与基金输入草稿主旅程

2026-10-01，MC-00/03/06/09/12/13。Financial Foundation 拥有证券历史，Ledger 拥有负债，Market Data 拥有FX原文，基金与组合沿用既有唯一负责人。本轮只补验收驱动，没有产品源码、算法、Schema、编译、安装或外发。

原主线01a08ba0-6c5c-7be1-939c-23b22d970eac、前继01a0f5c7-84a2-7732-ae8e-e997e933d3e6、本线程01a0f5d4-7471-7660-8344-a17acf7d1ee8，SQLite只读两次以上回核实际全部gpt-6.1-sol/medium。单一编码链，起始Git porcelain目录汇总784行，全部WIP保留，无子代理/worktree/reset/clean。

## 实际范围

旧FOUNDATION/FUND草稿收据主要证明Debug，普通保存链不能替代本轮未保存草稿。新增`apps/identity-service/test/ordinary-financial-draft-journey.mjs`，既有ordinary候选驱动增加`NANFENG_NATIVE_FINANCIAL_DRAFT_JOURNEY`模式。

复用A `.runtime/g06-candidate-native-gZQYlJ/data`、端口5962、本人73afa16fa57bc14536fa39203b377ee2、normalActivation=false。密码只自动读同根identity-service-v1/g03-synthetic-password.txt，不输出。没有新账户、基金配置、金融来源或确认写入。

- 证券修订：选本人已有可编辑上市线，填写合成新代码、依据与理由；更换另一已有上市身份→继续编辑，完整9控件与原上市线保持；正常身份版本预览→取消，输入保持，没有发布。
- 负债历史：A正常读取事件0/历史0，填写合成历史时点及依据并核选；正常零负债声明预览→取消，完整11控件保持，没有确认任何负债历史或现金。
- 组合范围：正常读取原现金账户及已有范围，合成范围名称/理由、核选原账户；正常预览中精确原账户ID存在→取消，4控件保持，没有保存新范围。
- FX：只选择37字节合成未归档文件g04-unsaved-fx.json及归档理由，原生FileList保持；本轮不校验该占位内容为有效FX，也不归档、不形成汇率观察。3个本族控件纳入比较。
- 基金：正常读取A显式账户0，编辑未保存账户别名和配置理由；更换平台→继续编辑，原平台与本族19控件保持。正常读取订单候选/投影，身份来源为空，仅编辑申请理由，其余13控件原样保持；没有订单预览或提交。

59控件完整value/checked/FileList跨首页、投资终端、公司研究、估值、机会观察、市场观察台、提醒中心、基金中心、组合九模块deepEqual。ownPID正常关闭→继续编辑；设置注销→继续编辑当前工作区，实际准确返回最后业务页“组合”，全部控件保持。

公开只读快照完整比较已核域保存事实不变→ownPID关闭→明确丢弃草稿并退出，exit0、身份子服务停服→同根同本人密码重登→完整保存事实deepEqual。按正常入口读负债、范围、基金配置与候选，证券新代码/依据/理由、负债依据、范围名称/理由、FX理由/FileList、现金勾选、基金别名/理由/申请理由恢复为空或默认未选；最后正常关窗，候选App/身份服务残留0。只证明上述字段默认值，不冒称所有基金抄录/结算字段均逐项验过重登默认值。

## 绿证据与验收节奏

最终`.runtime/g04-ordinary-financial-draft-native-ready-reopen.log`1/1、零skip、136.1547595秒，Node总136.3215617秒。包含明确45秒关窗至重登间隔及60秒重登事实读取至控件核验间隔，不能当无停顿性能证据。两个驱动语法检查通过；Node及子进程2048MiB、串行、环境finally恢复。普通窗口实际标题“南枫智投 · 普通候选”、响应、独立WebView、身份子服务/正常停服与原本人重登通过。DOM正常控件与ownPID关窗证据，不是OS鼠键或视觉QA。

完整收据`g04-ordinary-financial-draft-native-receipt.financial-draft.json`、before-close.json及主驱动receipt.json保留。重登只读检查点`g04-ordinary-financial-draft-reopen-read-checkpoint.json`：完整保存事实相等，global计数23；60秒后计数33，旧until_ms已自然过期。读取只查nf_rate global的count/until_ms，不查凭据、不改生产120次/60秒门禁。

## 红灯和驱动修正边界

全部日志保留：first为误查不可编辑内置SYN的个人证券历史；history-scope为内层details未展开；details为驱动与组合页自动读取共享门禁相撞；liability-diagnostic为诊断表达式误写；liability-message捕获“正在处理请求”，源码确认requestInFlight重入会返回空。修正为先等待正常读取结束、正常负债读取结果显示再下一操作。serial为FX采集器误纳入另一details复选框，改成只采独立FX详情区。

fx-scope、after-rate-window和paced-reopen均在重登后密集读取触发身份一分钟限流；停止即时重试，等待自然结束，减少重复boot，并拆分只读事实/控件验收节奏。paced-controls已通过重登事实比较，最后因未挂载的异步控件被立即读value而红；改成等控件就绪并正常读取基金候选后，ready-reopen通过。没有扩大内存/超时、改限流、自动重试写入或产品修改。失败测试的正常关闭无法完成时既有finally只处理ownPID；数据根与原WIP保留。

## 独立核对与产物保护

独立Python跨上一普通日志草稿收据核完整账户、三文件/三证券库存、八研究事实/问题、估值事实及两完整冻结决定逐项相等；本轮before-close与最终before/draft逐项相等。可编辑两上市线完整历史、负债完整视图、FX归档完整历史、基金完整视图及范围目录均纳入本轮前后/重登比较。只排除accountTruth原有snapshot.as_of_ms读取时钟，不删冻结或来源字段；日志复盘/会议保存事实未作为本轮新增快照字段，不称全库所有表已验。独立证据`g04-ordinary-financial-draft-independent-cross-receipt.json`。

账户1234.56与上一SHA4820c5b6真相对象不变；正式DCF2d1e73849527d86004e22b6d23aec1b1与冻结决定保持。普通schema2 EXE SHA6327D49786541EE138990D2FB29130721382D87A725B9A7B7072F77871ADA571，runtime-resources SHA E15D49BA1B08D5463F964C8A255C69688AFAE05AA52F14C3EB4FF2A598BCCE34，3184文件开始/结束及最终测试后逐项重核一致，全部probe false，HEAD53fa319892676a462533cde44be0b2b1c0b68fde+dirty。默认330/metadata5526ca84、旧Release129372/SHA4F78184B响应/Node2244-17365与前轮一致。保护证据`g04-ordinary-financial-draft-artifact-before.json`及artifact-recheck.json。残留检查限定App/Node，排除含同字面路径的核验PowerShell自身。

## 限定结论与下一闭环

仅上述普通Release合成未保存草稿、取消、九模块保留及明确退出重登限定绿。A只有两个watch决定、links=[]，无有效卖出/成交关联报价源；基金账户/订单身份来源/范围基金组均0，报价及基金订单/结算/持仓重叠有效来源分支暂跳；不造金融事实。FX无独立预览，直接归档确认未运行。没有第二真实账户，账户替换未验。

下一MC-12先核普通Release会议连续流程/归档摘要、行动状态及引用控件未保存草稿的原范围、预览取消、关闭/注销取消、明确退出重登；A已有会议计划/归档及本人复盘来源，可先核当前源码与旧G12/日志草稿收据，已有完整绿不复跑，来源不足暂跳。不要重复本轮、来源/三表单/本人复盘与会议计划修订草稿或G19/G13/G11/G12已绿保存链，不扩恢复/基金收益/通知边角。

B与所有新密钥路径CredWriteW8、G15/G20缺真实Endpoint凭据仍暂跳。全草稿/所有结果未知矩阵、扫描OCR/复杂Office、OS鼠键/文件对话框、多DPI、安装、生产身份、七日过期、长期未验，G04/G01–G24不整体放行。永久禁止connected*AndroidTest、设备、浏览器编辑器窗口、真实资料凭据变更、外发及全局规则/记忆修改。

动态文档前原字节快照`.runtime/g04-ordinary-financial-draft-before-doc-sync`；旧next原字节归档`docs/archive/next-codex-prompt-before-g04-ordinary-financial-draft-20261001.md`。回滚只逆补本轮验收模块/模式及动态文档，不清A/B或原WIP。workflow hard_errors=[]；阶段变化按本线程精确rollout运行context_gate，仅唯一显式同模型串行后继，SQLite回核与wait确认启动后停止本线程开发。


 阶段结束，本线程已停止源码/测试/构建，仅交接派发回核。唯一后继01a0f5f0-9a44-7473-b019-068d3312e4b5显式model=gpt-6.1-sol/thinking=medium创建；SQLite两次只读回核原主线/本线程/后继实际一致，wait_threads确认active/inProgress且已开始会议与行动草稿缺口只读核验。787目录汇总WIP保留，workflow hard_errors=[]，精确rollout context_gate61.90%WARN；因主要目标阶段变化串行接续，不因累计raw tokens派发。
