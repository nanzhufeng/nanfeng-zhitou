# M3 SO：明确单后继来源、成本分配与独立交付

2026-10-11；MC03/04/05/09/14/16/18。唯一领域所有者沿原CorporateSource、ActionApplication与Ledger；Runtime负责本人授权，页面只消费原提案和读模型。用户授权继续SO主能力，不创建新金融模型、普通买卖/现金或Schema。

## 已核事实与首次范围

原领域已支持SpinOff与multi_successor、独立成本分配、前继持仓重放、后继权益、独立DeliverSuccessorPosition及后继持仓读模型。本人应用、手机桥和普通前台尚缺SO。首次正常路径选择单个明确同币种股票后继，完整多后继及跨币FX协议保留余项，不以单后继通过冒称完整SO/M3。

来源不能把SO数量当比率或成本分配。Review明确前继listing/Conid、后继listing/Conid、稳定人工发行人事件标识、完整所选腿与独立条款证据；Native重建当前Raw/parser/hash及证券身份。SO组使用前继与后继Conid相关腿，而非SD的同Conid，也不把同日所有SO全部并成一组。同日另一个无关证券组保持独立、不污染本组；本组腿遗漏/重复/外来/乱序与角色/币种/时间不一致拒绝。

Raw缺可验证发行人事件ID时，人工事件标识不自动证明真实发行人关系。同一前后继对同日多个独立事件仍须进一步明确协议，歧义可见；第三后继不强塞单后继路径。前继、后继数量比率由独立条款证据确认，不从源Quantity猜测。

## 原应用与成本

来源事件绑定原后继instrument；本人应用Draft可选spin_off后继listing及独立成本分子/分母，Native解析稳定listing实际revision并与来源绑定一致。分配必须正且小于总成本，原领域判断精度/零碎股；没有UI金融算法。旧非SO可选字段省略，保持兼容。

独立原2股/成本201；新后继1股对应1:2，独立后继成本份额1:4：原提案/应用记录前继2股/成本150.75，后继1股/成本50.25，原总成本仍201、现金799.25及原成交/现金不变。原ActionReport及SuccessorPosition读取模型承接，不用显示候选数值代替实际重放。

## 独立交付

应用条款仅形成未交付权益。独立交付走原DeliverSuccessorPosition，不自动发生：本人另填实际收到数量、实际交付UTC时点和独立证据，Native核与唯一原未交付权益精确相同、来源属于原应用且仍当前，再生成原命令预览；单独勾选确认原子持久化。预览绑定原FinancialPrefix；变版/其它财务变化拒绝，不盲重试。结果未知仅读取原64位token回执；重复确认读回同原记录，再次预览已交付权益拒绝。冷读和只读恢复可读取实际交付/原持仓，禁止预览与确认写入。

## 验证与安全

### 2026-10-11 实际Native暴露的完整审阅元数据边界

原Runtime SO完整父/后继Review编码1026字节，被原来源reason普通文字1000字节上限拒绝；实际Native红灯与独立核心回归均复现，不删短证据绕过。普通文字原1000字节上限不变；超过该长度时，仅完整有效JSON对象可在4096字节内保存，先检查文本字节上限再解析，不允许数组/标量/损坏JSON或超界内容。来源身份、原文/Hash、解析版本、当前Raw、腿/时间/归属、人工成本和权限校验不变。

这只是既有reason字段结构化审阅元数据的有界校验修正，不新增金融模型、认证协议或Schema，也不截断审阅。旧合法Frozen重放不变；超过原1000字节的新档案不可假定旧程序能重放，普通App/升级兼容须另验，开发合同EXE不冒称交付。回滚只撤该reason对象边界及对应回归，保留新旧证据；不清金融库。

适用范围明确为所有来源的reason有效JSON对象，而非仅broker；核心层不依赖IBKR供应商标识。它只放宽有界结构化元数据容量，不授予任何权限，也不替代具体来源的严格Review形状/归属/Hash/当前Raw验证。普通1001字节、畸形/非对象/控制字符以及超过4096字节的对象仍拒绝。

资源诊断仅确认原dev路线全局commit-low，原峰值归属未证实。采用项目已存在test package debug0/codegen64编译同一非cfg(test) Runtime合同，固定D缓存/jobs1/offline/stop3.5GiB/600秒不变；逐轮采样全局commit及自有树Private/PeakCommit并记录源码绑定，不把该路线或13.5GiB估计改成永久门禁。实际结果以当前收据为准。

test profile路线仍触发全局停止，自有树峰值3.10GiB并不足以解释总下降。开发验证另设仅binary的nanfeng-runtime-contracts包，bin直接引用原mobile-broker-source-contract.rs及其全部原Runtime/断言模块，不复制金融实现、不替换Runtime公开链、不删断言；依赖沿原锁定版本，省去该开发合同不消费的App GUI staticlib/cdylib链接。它仍使用既有test profile/固定D缓存/jobs1/offline，普通App构建、签名和交付配置不变；不能借开发包证明App或手机交付。同步采样外树仅PID/创建时间/名称/内存数值，峰值和增量与GlobalMemoryStatusEx分别解释，禁止杀外树。

真实Runtime源→归档→应用→原重放→独立交付→前后继持仓及回执，真实DTO前台消费者、Wrong owner/access/角色与成本证据、重复与Raw修订、同日无关SO、旧回执冷读/备份恢复、Unknown读回，以及必要FS/RS/SD相邻。阶段状态以最终证据另记，不预称已通过。

构建曾触发commit停止门禁，原因归属尚未定位；只停止自有树，未杀其它进程。完整Native运行需重新核资源并有实际证据，元数据check不代替Native绿灯。AVD/AppARM/真实IBKR/正式验签不在本次工程证据内。

回滚仅撤本次SO来源、可选SO成本条款、原报告/独立交付桥及其低频UI/测试；保留全部1720原WIP、Raw/Frozen、原SD及其它失败证据/真实密钥资料。原ActionRecord与备份历史不删除，不reset/stash/clean/发布。
