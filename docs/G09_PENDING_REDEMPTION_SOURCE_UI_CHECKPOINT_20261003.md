# G09 正常基金面板：待确认赎回申请份额来源

2026-10-03；唯一串行编码者 `01a100f9-fecf-7a93-ab31-bcf348d3dbc6`，原始只读主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。启动及构建阶段动态核主线与自身 `gpt-6.1-sol / medium`，exit0、targetVerified=true。MC-00/05/09/10/12/13；Import拥有来源审阅，FundOrder拥有订单事实，不新增第二套份额或现金算法。[核心](G09_PENDING_REDEMPTION_SOURCE_CORE_CHECKPOINT_20261003.md)、[存储/恢复/认证Native](G09_PENDING_REDEMPTION_SOURCE_STORAGE_NATIVE_CHECKPOINT_20261003.md)、[存储ADR](ADR_G09_PENDING_REDEMPTION_SOURCE_STORAGE_20261003.md)保持。G09及完整G01–G24未完成。

## 正常入口及保护

`FundPanel` 新增当前独立账户的低频折叠区，不新增常驻导航。选择当前资料页、同账户和当前配置的精确已确认基金声明，再从账户原件清单精确读取ID/SHA；本人填写申请份额、业务截止、定位与对应理由。币种取所选声明，catalog/fund仍只由Native审计声明与确认收据取得，前端不按代码推断身份，不重算差额。份额与时间全程文本；缺值传null而非零。

prepare返回完整相同Draft、本人身份、算法/单位、字符串时间及完整指纹后才显示明确确认。修改声明、原件或输入撤销预览与勾选。确认只保存独立不可变来源，不确认订单、结算、现金或唯一采用权威；退出待确认赎回申请不代表到账。

父级dirty、跨页、换账户/平台/配置保护复用公共JournalDraft与FundReplacement。原件、现金、申购来源和赎回来源的保存锁相互隔离。失联保完整preview并锁住父级；只有complete精确ById、相同账户配置及完整同内容收据才确认已保存。complete精确不存在保输入并撤销预览；非完整、同ID错内容及错误范围保持锁定，不凭第一页absence解锁、不自动再次提交。

按精确账户发现只承载旧赎回收据的配置，不切换活动写入配置。配置/来源每页最多30条、游标有进度、返回较新页、精确ID及按收据原件读取保持独立。历史分别展示当时冻结前缀/比较/理由与当前独立比较；恢复只读可读旧配置及原件，不渲染prepare/confirm。Ledger将四个赎回查询纳入纯读集合。设置功能审阅新增去留、低频入口建议及理由；既有本人选择持久化路径不变。

## 本轮证据

| 层 | 本轮实际结果与 `.runtime/` 文件 |
|---|---|
| 正常父UI red | `g09-redemption-ui-public-red.log`：0/1，缺已确认声明选择入口，exit1；不是文件缺失或环境失败 |
| 首green | `g09-redemption-ui-first.log`：1/1零skip，5.36s，exit0 |
| 最终正常父UI | `g09-redemption-ui-final.log`：**11/11、0 fail、0 skip，6.07s、exit0**。精确12.5/12.25差0.25、明确确认、父dirty/相邻锁定、完整失联核对/不存在保输入、真实恢复DTO当时0.25与当前-12.25分离、readonly旧配置与原件、30+4分页/重复游标拒绝、错账户基金和31条拒绝、错误原件SHA、Number时间/错单位/错Draft/错owner拒绝、null及超2^53文本传递、功能审阅 |
| 相邻风险 | `g09-redemption-adjacent-*.log`：FundDraftLifecycle 6/6、FundOriginalArchive 5/5、FundPendingSource 12/12、FundPendingAdjudication 9/9、FundAccountCash 5/5、JournalDraftLifecycle 1/1；合计**38/38零skip**，顺序单进程，每个Node 2GiB |
| TypeScript | `g09-redemption-ui-ts-first.log`捕获新原件组件props错误；复用kind=original/fact后 `g09-redemption-ui-ts-final.log` exit0。一次错误workdir的工具启动日志保留，不作为产品red |
| 旧存储/Native | 本轮 `g09-redemption-storage-native-evidence.py verify`：**24SHA零差**；未重跑或覆盖旧storage/Native测试及DTO，不冒本轮新结果 |
| 普通Release | `g09-redemption-ui-release.log`：app.ps1 -Mode release，固定D缓存、jobs1，**2m08s、exit0**。EXE SHA `6ACAEE369897DE10325683EB209A3D35973BBF45AADA403A869DCFD7ED59A488`；resources SHA `3B23F0D5AAEB9200B7D231ED83308C277F455F44D3E067B1925AFB651D50E542`。754输入freeze，`g09-redemption-ui-binding.json`源码零差/EXE一致。已有OpenSSL PDB链接warning不扩大修复 |
| 新访客GUI | 新根 `.runtime/g09-redemption-ui-guest-01a100f9/data`；`g09-redemption-ui-guest-window.json`标题“南枫智投 · 普通候选”、handle非0、Responding=true、helperWindow=0；`g09-redemption-ui-guest-page.json`11导航/设置/960×760/FoundationProbe=false、无本人功能审阅。App PID122556/helper145648精确回收、监听0，不复开旧身份或旧guest |
| 保护 | 本轮结束25protected SHA与四正式根330metadata零差；WIP1039/deleted0（新增本检查点前），全部保留。三入口先记录966234/138255/142552旧bytes，再以suffix SHA保留验证；新增独立UI证据manifest |

真实Native DTO来自既有认证工程合同。UI资料清单使用明确标注的合成元数据，身份ID/配置/币种取该DTO；30+4仅是前端分页扰动，不冒新的Native/storage事实，金额比较不由fixture计算。普通访客GUI不能证明登录后的本人业务WebView。未安装、签名发布或触碰正式金融资料、910凭据、明文fallback、provider外发或设备。

## 下一唯一闭环及完整主线

本次只补赎回申请份额来源正常UI。完整输入矩阵尚缺已确认未到账与分次/合并实际结算的独立原件来源/冻结比较链；先核现有FundOrder确认值、FundSettlement actual/fee/split/merge及现金事实的准确口径，再选一个本地纵向ADR/公开red，不借申请金额或份额推算应收/到账。确认值不是默认到账金额，未知费用、分配及来源范围保持Unknown。不擅实现申购来源唯一采用/修订关系。

随后按总审计完整G01–G24持续推进；表位于当前约400–423行，不能仅照最新摘要缩主线。真实格式许可/OCR抄录准确率、本人金融GUI、旧真实发行receipt字节、正式安装发布仍需相应授权样本；仅剩外部边界时明确记录并继续其他已授权G项，不重复本次Release/guest。

所有命令显式真实checkout或apps/desktop-mobile workdir。源码、测试、文档及临时脚本手工apply_patch；禁止subagent、并行coder、worktree/reset/clean、整树缓存复制。阶段切换停止产品操作后唯一串行接续，动态核原始主线model/thinking，不固定默认；60只收口当前、70前接续。G01/G03KeyP0/G15/schema5/四探针与所有环境永久connectedAndroidTest门禁保持。

## 唯一串行后继

52.52%阶段切换停止全部产品操作，本线程只文档收口。后继 `01a1010f-3d49-7d70-b279-de2b09eab207` 已显式gpt-6.1-sol/medium创建，派发前动态核主线、创建后真实ID回读exit0/targetVerified=true；主动wait实见active/inProgress/error=null及启动门禁说明。后继独占下一产品链，继续在途来源与完整G01–G24；原始主线无需回复，无并行编码。新增UI34SHA capture/verify零差，旧24SHA核验零差、25protected/330正式零差与三入口原suffix保留；全部WIP保留。
