# G09 实际结算原件比较：核心检查点

阶段唯一串行后继 `01a10122-d21c-7193-9045-6527009e4233` 已创建；派发前动态主线gpt-6.1-sol/medium显式双参数，返回真实ID回读exit0/targetVerified=true，主动wait实见active/inProgress/error=null及启动核验说明。前任01a1010f在51.93%停止产品操作，仅文档收口；后继独占来源存储/Native/正常UI及后续完整G01–G24，不存在并行编码者。

2026-10-03；唯一串行编码者 `01a1010f-3d49-7d70-b279-de2b09eab207`，原始只读主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。启动和阶段动态核主线/自身 `gpt-6.1-sol / medium`、exit0/targetVerified=true。MC-00/05/09/12/13；[ADR](ADR_G09_ACTUAL_SETTLEMENT_SOURCE_20261003.md)。G09 和完整 G01–G24 未完成。

## 本轮行为与实际证据

新增 `crates/core/src/fund_settlement_source.rs`：精确本人基金账户/配置、现金账户/币种、原件ID/SHA与定位理由，针对一个已审计实际现金事件作独立原件比较。复用现有结算 assess；不以申请500、估算999或确认100冒实际98，不从确认值构造应收。分次只比较所选真实现金腿40，不冒全订单98或未到账58；合并60+38共享同一98现金事实只比较一次。未知fee保留None；完整显式fee合计、现金方向、独立分配身份及现金根必须一致。

合并完整性抽到已有 `fund_settlements::merged_cash_complete`；旧存储 `merged_complete` 与新来源比较共用。加强序号范围/现金方向/独立来源检查，旧合并实际恢复和跨基金路径通过。新Source/Comparison及金额明细时间保持文本/null；没有更改旧SettlementAmounts或旧收据格式。核心要求存储传入经过审计的完整事实、真实receipt发布seq、Journal头状态；当前cash_current=false返回Unknown，当时冻结不变。纯核心的冻结样例不冒已保存/恢复来源收据。

| 本轮层 | 实际结果与 `.runtime/` 日志 |
|---|---|
| 公开核心red | `g09-settlement-source-core-public-red.log`：已存在合同引用缺失的公开模块，E0432、实际exit101；不是猜错路径或环境错误 |
| 首green/扩展 | `g09-settlement-source-core-first.log` 1/1；`g09-settlement-source-core-expanded.log` 9/9零ignored |
| 最终核心 | `g09-settlement-source-core-final.log`：**12/12、0fail、0ignored、0.01s、TEST_EXIT=0**；独立实际金额/差0.25、分次/合并、完整/缺失fee及方向冲突、双截止/晚记录/真实传入seq、现金后来修订、缺截止金额/非settled/终止、错身份/绑定/重复、超过2^53精度及合并溢出、文本/null均已验 |
| 相邻核心 | `g09-settlement-source-core-adjacent.log`：既有基金现金合同**7/7、零ignored、0.00s、实际exit0** |
| 受影响旧存储 | `g09-settlement-source-storage-merge-adjacent.log`：`identity_fund_merged_debit`过滤实际**2/2、零ignored、1.39s、实际exit0**；一个现金两个订单恢复/冻结分配前缀，以及跨基金单现金流。不代表新增来源存储完成 |
| 既有赎回证据 | 本轮UI34SHA、storage/Native24SHA verify零差，未重跑旧DOM/旧赎回Native。新模块和本轮受影响旧结算文件另建独立manifest |

所有Rust复用固定 `D:/CodexBuildCache/nanfeng-zhitou-target`，jobs1、RUST_MIN_STACK8388608/testthreads1与finally恢复。启动C/D约60.5/431.7GB可用。相邻核心命令提前进入等待同缓存锁，日志保留；两个合同未共享业务数据库，后续检查只顺序启动。一次PowerShell索引语法错误和一次apply_patch匹配失败未修改产品文件，不作为产品red。未新Release/访客GUI/安装或外发，旧6ACAEE36不绑定新增源码。

## 下一唯一纵向及完整主线

继续本ADR新增来源的公开存储red → 原件/当前配置与精确已有结算receipt/Journal绑定 → prepare明确confirm、幂等、不可变冻结/独立当前 → 完整ById、30历史/旧配置原件、同Keys readonly恢复/恶意包 → 认证Native真实DTO → 正常父UI/草稿dirty和失联精确完整同内容/功能审阅。先按真实路径核已有Ledger结算入口与 `fund_settlements::receipts_prefix`；复用 `fund_pending_source::source` 原件身份审计、已有账户现金查询及receipt事件绑定，不接受UI任意catalog/fund/金额/Journal头bool。不能只截取结算rowid而遗漏订单、canonical、Journal或别名前缀；同毫秒晚发布应使新预览stale，旧冻结保真。来源记录不另写结算或现金，不复跑已绿核心。

已确认未到账的独立金额来源仍缺，完整输入矩阵的真实许可/抄录OCR准确率、本人金融GUI、真实旧发行receipt字节和正式签名发布仍缺相应授权证据；不补造。只剩外部阻塞时继续总审计G01–G24其他授权项，不无限重复G09精度/分页或guest。总表仍完整保留（本轮前约402–425行）。

全部WIP保留；25protected与四正式根330metadata启动零差。唯一串行编码链、手工apply_patch、显式checkout/UI workdir、禁父Git/subagent/worktree/reset/clean/缓存复制。G01/G03KeyP0/G15/schema5/四探针/910凭据/明文fallback/provider外发/正式数据/本人GUI/设备及所有环境永久connectedAndroidTest门禁保持。阶段切换停止产品操作后唯一串行接续；动态核原始主线model/thinking，60只收口当前、70前接续。

文档收口实际核验：三入口旧967789/139719/143925 bytes最终suffix SHA全保留，新证据manifest17文件verify零差。第一次无锚点补充误追加到末尾，保护检查失败且旧prefix仍零差；随后手工apply_patch移至首部，再实核三suffix全true后才capture，不把失败保护检查冒绿色收据。后继的后续合法源码扩展应另建阶段manifest，不把旧17SHA当新增存储验收。
