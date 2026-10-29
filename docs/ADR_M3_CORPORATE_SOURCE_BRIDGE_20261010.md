# M3 月档公司行为来源接入原审阅与应用链

2026-10-10。对应 MC-13、MC-14.6/14.7、MC-18.4；ROOT正式移交唯一writer01a124c1。完整MASTER MC00–18/11模块/G01–24/M0–M5/MC17保持，完整M3前不跳M4。此次为原能力的来源接入，不改变金融算法、实体、认证/加密或已确定需求。

## 问题与正常支持路径

月档StandardMonth已保存CorporateAction，原CorporateSource与CorporateApplication已存在；普通月档解析页只有数量审计，不能将这些事实称为已接通。新增月档原入口内的低频公司行为审阅：读取原件解析 → 明确本人账户/稳定证券/Conid/时间偏移/同刻顺序和有证据的比率 → 原来源候选 → 本人仅归档来源 → 原完整历史与应用候选 → 本人独立确认 → 原应用回执及持仓/成本投影。来源读取和归档不修改现金、成交或仓位。

[IBKR官方Corporate Actions Flex字段说明](https://www.ibkrguides.com/reportingreference/reportguide/corporate%20actionsfq.htm)本轮实际打开核对，更新日期2025-03-20：Type为两字母，FS/RS为Forward/Reverse Split，SO/SD为Spin Off/Stock Dividend；Transaction ID为记录唯一ID。Quantity只描述为相关数量，不能据此推算比率或判断两条来源腿是两个发行人事件。使用真实FS/RS结构，不用内部SPLIT占位通过。

本次正常支持单一股票FS/RS、有原数量且相关amount/proceeds/value缺失或零的来源。比率从本人明确审阅的独立证据输入，方向与正值检查使用原精确Decimal；正式数量和成本变化只由原提案/应用/投影计算。Conid精确绑定所选记录，证券须为本人的同symbol/币种Stock、稳定listing及有效定义；券商账户/原币须已有原成交或现金确认链的映射。时间从原DateTime与明确偏移转换，不从description或数量猜类型、比率、费用或现金。

## 所有权、持久化与拒绝边界

- Broker adapter仅生成来源候选。Ledger拥有正式应用及计算；复用原CorporateSource、提案、审阅、授权、ActionRecord及FinancialPrefix，无新金融事件表、第二投影或影子“已应用”状态。
- 使用原CorporateSourcePrepare公开Input及专用source标记。该标记下reason承载严格Review，Native从本人不可变Raw/当前Parsed重建规范Input，忽略客户端占位raw/namespace/version；比率仍需本人提供。绑定Raw ID/hash、完整parser版本、parsed hash、稳定记录、账户、listing、Conid、偏移、顺序、比率及证据。归档保留Review；原月报字节不替换为生成条款JSON。生成条款档案的正文SHA与月报原件SHA分别呈现。
- 仅复用现有表与Schema69，无新迁移。来源归档ID稳定绑定owner/source/Raw/记录/账户/listing；同一档案重复返回原Frozen，不因时间或新备注重建。改变已归档的审阅正文拒绝，修订需独立流程，不能静默覆盖。
- 这是一份券商账户来源的授权，不是发行人事件对所有账户的授权。原CorporateApplication预览和确认都校验此来源及绑定账户；另一同币账户拒绝。原通用非broker公司行为路径保持原合同，须自己的完整历史与人工授权。
- 原应用记录经已有读接口验证完整性，按原账户/证券核对已应用broker来源事件。已应用事件不能因为来源改版或重新审阅再应用；已保存同token仍返回原回执。读取旧回执/Frozen不要求来源仍为最新。
- 原月档同日同Conid或symbol的多FS/RS来源腿保守拒绝；不把不同Transaction ID当独立发行人动作。需要后续真正的分组及修订协议，不能用多个单腿勾选替代。SO/SD/其它类型、缺数量、非零相关现金、非股票及歧义仍保留原解析并明确待补，未宣称公司行为全覆盖。
- 当前身份、访问授权与恢复只读沿原Native权限链。来源Raw变版在归档/应用预览及实际确认前拒绝；FinancialPrefix继续防止预览后金融历史变化。来源与应用结果未知均先读原标识，读到原回执才显示成功；原应用界面未知时禁编辑/再确认，明确读回未找到后须重新核对与勾选，不自动重发。

## 验收、兼容与回滚

独立隔离期初两股、单价100、费用1；FS 2:1 → 四股，RS 1:2 → 一股，原总成本201保持、现金799.25及原成交/现金事件精确不变。通过原Native Runtime，不预置公司行为或修改真实资料；不冒称手机App IPC/真实IBKR。

验收覆盖原候选/人工确认、相同token只读/重复、冷读、不同账户/owner/access、预览后Raw变版、多腿/未支持类型、来源改版后的再次应用拒绝、旧来源Frozen及应用回执、原备份恢复与只读拒写。实际Native DTO消费者和原分红/应用邻接合同、当前TypeScript单独报告。正式App、ARM、手机、签名与真实资料层尚未提供，不以开发合同EXE当交付软件。

回滚只撤本次broker来源接入及其UI/未知结果约束，保留原全部WIP、Raw、Frozen、回执、密钥和失败证据；不删既有金融记录、不改已有Schema或原档案。动态结果和下一步以本轮专用交接与closure为准，本文不是完成证据。
