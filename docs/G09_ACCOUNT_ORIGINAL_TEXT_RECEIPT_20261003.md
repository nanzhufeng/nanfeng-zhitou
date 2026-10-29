# G09 首份独立账户原件：文本阶段收据

2026-10-03，MC-05/09/10/12/13；唯一编码者 `01a0ff58-e5c7-7813-97a2-b6ebe7daf3b7`。[账户容器决策](ADR_G09_ACCOUNT_ORIGINAL_20261003.md)。此阶段完成账户所有权、存储、查阅与独立抄录确认的客户端链，**账户 OCR、逐格式持久化证据及普通 Release/GUI 尚未完成；不宣称 G09 或 G01–G24 完整**。

新账户无需已有确认基金身份，可在基金中心低频原件入口选“当前独立账户”，准备并授权保存首份原件。独立 SQLCipher 不可变表 `identity_fund_originals` 按需安装，真实 owner/platform/account/profile 冻结；旧 OriginalReport/研究证券范围与 schema5 版本保持。无研究假证券、份额、期初、订单或现金写入。旧库无新表读取不安装，恢复工作区不允许写入。内容校验从研究原件提取共用，不代替账户所有权校验。

账户和研究事实ID双向不可占用，读取及审计拒跨表重名。同ID完整一致幂等，不同内容拒绝覆盖。基金清单合并旧研究原件与当前精确账户原件，分页稳定；选择及历史查阅复用正文组件。本人抄录可绑定新账户原件，SHA/账户/定位/日期校验后仍须单独确认。父 FundPanel 原件忙碌/不确定锁定、完整分页不存在或精确内容一致后解除的门禁保持。账户替换与草稿门禁保持；设置功能审阅已同步。

| 证据 | 实际结果 |
|---|---|
| `.runtime/g09-account-storage-final2.log` | 2/2，零ignored，1.43s；真新独立账户零基金来源、无用户基金身份，保存前后完整基金view/证券选择器与订单view一致；跨账户/异owner/未授权/错SHA/变字节拒绝，同ID幂等，重开及新空TestKeys备份恢复精确，只读拒同ID和新ID写入；关联后独立confirm，真实基金scope可通过研究身份校验；双向ID占用拒绝、53条混合分页无遗漏重名 |
| `.runtime/g09-account-native2.log`、`g09-account-native-snapshot.json` | 认证facade实际1/1，零ignored，0.38s；新账户无基金来源→账户scope→保存/幂等/变字节拒绝→基金view不变→lock/Offline身份复核后精确读取/分页。合成身份与资料，非本人WebView |
| `.runtime/g09-account-bound-dom-final.log` | 6/6，零skip，5470.5971ms；首份账户原件无确认来源请求、回执丢失锁定/精确恢复；正常FundPanel消费本轮实际Native账户原件/清单，核对owner/account/SHA并显示正文；原有父锁定恢复/分页不存在/迟到scope保持 |
| `.runtime/g09-account-neighbor-dom.log` | 相邻手工原件/基金草稿/结算恢复13/13，零skip，12292.9967ms |
| `.runtime/g09-account-old-storage.log` | 旧研究基金原件上传与手工关联2/2，零ignored，4.89s；旧无账户原件表路径、旧分页及恢复兼容 |
| `.runtime/g09-account-core-neighbor.log` | research_archive_contract 8/8、research_contract 9/9、research_pdf_scan_archive_contract 2/2；旧文档/研究/扫描PDF内容校验相邻19/19 |
| `.runtime/g09-account-research-client.log` | 原件草稿相邻4/4，零skip，1310.933ms |
| `.runtime/g09-account-closed-ts.log` | 最终 tsc --noEmit exit0；Node每进程2048MiB、单组concurrency1 |
| 编译 | storage check与Native check --tests exit0；最终Native测试已重新编译本轮Rust。固定D缓存/jobs1/stack8388608，无新缓存树 |

失败日志全部保留：storage首轮用了不存在的备份API；storage2误把默认基础证券选择器断言为空；storage-final错误用仅覆盖股票catalog的securities选择器寻找独立基金catalog。修正测试使用完整前后不变与确认后的真实基金scope/研究身份校验，未改变产品目录结构。Native首次测试编排误用了其他字段名/Keys类型，修正后实际Native2才是通过。DOM最初断言未展开正文；绑定Native测试初次误读不存在的view.owner，随后漏计账户切换的既有fund_cancel；均修正测试后实际最终通过，不冒业务红灯已被产品修复。

## 立即接续

账户入口当前开放UTF-8文本、DOCX主文档、PDF文字层；**本阶段完整持久化/重开/恢复样例是合成纯文本，不冒DOCX/PDF完整链已验**。图像和扫描PDF尚缺真正账户授权的OCR候选链；页面明确隐藏该账户OCR选择并说明未接通，旧研究范围OCR保留。下一仍为G09主增量：共用识别/请求完整性与精确账户授权、会话/范围变化失效、候选读取/方向选择、原件保存及恢复，只能用真实账户scope，不制造ResearchScope或FundUnit。补逐格式保存/重开/空Keys恢复及Native/DOM证据后再普通Release/隔离GUI，并回总审计继续声明格式/精度舍入/导入校准/G24逐模块分层证据。缺真实样本只阻真实来源。

本轮未构建新的普通Release，未运行GUI、未登录本人或操作正式数据/设备/凭据；前一CB80A261/resources1D52A349只是历史产物，不能冒本轮代码。首次保存前后股票选择器不变不等于已枚举所有独立基金catalog；真实基金身份创建仍由独立确认的既有ensure/audit拥有。

本线程context_gate64.40%已收当前阶段；现已停止全部产品源码、测试、构建和GUI操作，仅文档与唯一串行接续。禁subagent/并行coder/worktree/reset/clean/整树缓存复制。原主线01a08ba0-6c5c-7be1-939c-23b22d970eac只读协调；启动/阶段/接续实时重核模型，未来不固定本轮gpt-6.1-sol/medium。

唯一local后继 `01a0ff74-26e1-7aa2-ba19-51633f771fd6` 已创建；派发前读取原主线实时dispatchArguments并显式传model/thinking，真实后继ID回读exit0且targetVerified=true，双方当时gpt-6.1-sol/medium。wait快照active/inProgress/error=null，已说明开始模型/真实路径/G09交接核验与账户OCR候选链。前任派发前已停止全部产品操作，无重叠编码；后续仍须实时重核。
