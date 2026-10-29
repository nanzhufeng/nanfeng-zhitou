# G09 账户现金来源检查点：主增量继续中

2026-10-03；唯一编码者01a0ffd8-11ef-73e1-805e-4e28ea6aace4；MC-00/05/09/10/12/13；决定见 [ADR](ADR_G09_ACCOUNT_CASH_20261003.md)。**只有公开存储有限工程链已验，Native、正常界面、在途及完整G09/G01–G24均未完成。**

## 当前实际改动

新增fund_account_cash，复用既有DeclaredCashBalance与唯一现金账本。本人抄录明确settled_cash、原件ID/SHA/定位、精确基金来源账户、本地现金账户、币种与对应理由；来源账户ID不默认映成现金账户ID。来源预览/确认不产生cash_events；现金差额为本地减来源，不使用基金成本口径。独立校准仍经Input::Cash预览/确认追加事件。

当时reviewed_ms之外冻结现金seq与账户成交rowid上界，审计通过既有现金负责人重放前缀、复算差额与指纹。同毫秒后录事实不进入旧来源。确认前新事实/配置/原件变更使旧预览失效；已确认记录按精确ID幂等。历史最多30条，固定不可变ID游标，错账户/不存在游标拒绝；当前同截止来源现金冲突Unknown，旧确认数学不被改写。

既有声明余额表按需安装，未更改schema5或旧来源协议。新来源审计挂入identity_funds，有新记录才追加其canonical字节，旧无新来源路径不增字节。backup_finance生成目录/文件前调用基金领域审计，恢复沿原financial_recovery审计。打开账本不是全部业务事实审计成功证明；读取来源历史和备份的语义拒绝分别验收。

## 实际证据（均在.runtime）

- 初始公开缺能力红灯g09-account-cash-red.log：编译成功，账户原件不能进入独立审阅。g09-account-cash-green.log是夹具币种错误，默认USD与Draft CNY冲突；改用公开preview_mapped明确CNY，没有放松币种门禁。integer_text私有和篡改夹具partial move是编译错误，不冒产品红灯；共享无损整数模块现public，时间/现金seq/成交rowid均字符串边界。
- g09-account-cash-storage-complete.log 1/1零ignored，1.68s：来源999.75、本地1000.25、差额0.5；来源确认不记账、错误范围/口径拒绝、单独补录-0.5后当前一致、旧确认字节保持，重开与同Keys实际加密恢复/只读/恢复工作区重开；34条30/4分页及新页前插旧游标稳定。
- 同毫秒事实红灯g09-account-cash-same-ms-red.log是真实产品边界失败，随后g09-account-cash-prefix-final.log 1/1，1.72s通过；该次尚未包含最终篡改/备份闭环，不冒最终状态。
- 篡改夹具仅使用临时加密库：重算preview ID、receipt payload SHA并更新合法列，恢复原no_update触发器后验证。g09-account-cash-storage-verified.log是partial move编译失败；g09-account-cash-storage-final-verified.log是错误“open必须拒绝”的假设失败；g09-account-cash-storage-accepted.log及g09-account-cash-audit-final.log是**真实备份漏审计红灯**，保持断言。实际调用链证明backup_finance只审计估值/现金投影，新增基金audit只挂恢复不足以拒绝备份。
- 最终当前源码g09-account-cash-backup-final.log：exit0，1/1零ignored，1.77s；包含上述合法链、同毫秒旧receipt不变、重算全部ID/SHA的伪造冻结数学在公开历史读取与备份被拒。编译1m03s，固定D盘缓存jobs1/stack8388608/testthreads1。损坏包在恢复入口的拒绝尚未单独制造并运行，不能把调用链路由冒实测。
- Native三种请求prepare/confirm/page、Response与认证/恢复只读路由已写，account_cash_native_confirmation_history_and_lock_are_enforced合同已写但**尚未编译或运行**。NANFENG_ACCOUNT_CASH_NATIVE_SNAPSHOT可输出实际DTO用于后续正常DOM绑定。不要用storage绿灯冒Native验收；需核实Native夹具accounts[0]是否精确CNY账户。

## 未覆盖及唯一接续

没有新正常UI、功能审阅条目、DOM、TS、本轮Release或GUI。上一成本阶段FB1D77B1/FC5F0546及730清单是旧候选证据，不能冒本轮现金源码。未确认申请/实际结算在途未实现；没有真实平台格式、许可/准确率、本人GUI或旧实际发行receipt字节基线。Declare表/新审计相邻旧来源成本、订单/结算与兼容回归尚未重跑。

当前持久化篡改同时改变comparison/fingerprint，未分别证明每一字段的独立损坏拒绝；公开伪造预览分别篡改两者已拒绝。same-ms实际合同仅现金新事实，成交rowid虽已冻结但独立同毫秒成交合同待补。分页已证同截止新页前插，晚录更早effective的跨页边界待补。打开账本当前允许、按需来源读拒绝，不能宣称启动全审计。以上续接时按主能力相关风险补齐，不在已停止旧线程加跑。

下一仍是同一账户现金/在途主能力：先认证Native合同与正常FundPanel低频来源审阅入口、功能审阅、失败保输入/修改撤审阅/不确定确认精确重读、分页和历史差异、独立既有现金事件审阅；补相邻及损坏恢复公开合同，再在足够上下文内冻结当前全部本地源码/配置并构建新普通候选及真实新guest。随后独立在途来源/申请/确认/实际结算精确截止与币种解释，不自动账务/抵销/覆盖。继续完整总审计G01–G24与G24分层证据。

## 保护与线程

g09-account-cash-protection-before/after.json：25protected SHA/bytes与四正式根330元信息零差；阶段末status998/deleted0（文档接续会增加数量），全WIP保留。三入口基线g09-account-cash-entry-before.json旧bytes951496/122980/129529，后续前置入口须验证旧完整suffix；禁止无上下文@@追加冒前置。

context_gate62.59% WARN后仅等待已启动的最后回归exit0；之后已停止所有产品源码/测试/构建/GUI，只文档与唯一串行接续。主线01a08ba0动态model/thinking启动/阶段/接续须重核；本轮实际gpt-6.1-sol/medium一致不代表永久配置。真实checkout显式workdir、单编码者、手工apply_patch；禁父Git/subagent/并行coder/worktree/reset/clean/缓存整树复制。旧A/B/正式数据/凭据/设备/schema5与connectedAndroidTest永久门禁保持。

唯一local串行后继01a0fff3-7365-7ba3-aa1b-54c85c2dbb9a已创建，父软件开发项目保存、真实checkout命令显式workdir。派发前主线动态dispatchArguments显式两字段；真实目标回读exit0/targetVerified=true。主动wait已见active/inProgress/error=null，后继已开始模型核验与G09 Native接续。前任不再执行产品操作，避免重复编码链。三入口实际最后检查旧suffix全部true，不丢历史字节。
