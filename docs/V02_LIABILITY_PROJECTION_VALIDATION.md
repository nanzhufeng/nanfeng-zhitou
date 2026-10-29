# V02 负债本金、利息与现金影响重放

## 已完成边界

本增量新增独立的单账户、单币种负债事实与精确重放核心，覆盖 `borrow`、`principal_repayment`、`interest_accrual`、`interest_payment` 四种明确语义。

- 必须提供有证据的“零负债历史起点”，不把缺历史当作本金或利息为零。
- 每条记录保留稳定 ID、账户/币种、原始证据、业务时点、共同顺序域、明确顺序和记录时点；同业务时点来自未对齐顺序域时拒绝计算。
- 本金偿还不得超过当时未偿本金，利息支付不得超过当时应计利息；所有金额为正的规范 Decimal，现金正负由事件种类派生。
- 借入增加本金及现金；偿还本金减少本金及现金；计提利息增加应计利息和累计利息费用但不改现金；支付利息减少应计利息和现金。
- 纠错使用追加 `Reverse` 事件；旧 `known_ms` 仍重放原事实，新知识前缀排除被冲销事实并接受另行追加的替代记录。
- 核心只输出现金影响供后续对账，不向 `cash_events` 自动写入第二套现金事实。

## 独立黄金值

依次借入 1,000、计提利息 30、支付利息 10、偿还本金 250，结果必须是：未偿本金 750、应计利息 20、累计利息费用 30、净现金影响 `1,000 - 10 - 250 = 740`。四步现金影响分别为 `+1000 / 0 / -10 / -250`。

晚到纠错样例先计提 30；在其后追加冲销及替代计提 25。旧知识前缀仍为 30，新前缀精确为 25，原事实和冲销事实均保留。

## 存储与验证

- 新 `liability_events` SQLCipher 表只追加；UPDATE、DELETE、INSERT OR REPLACE 均由触发器拒绝。重复同正文幂等，不同正文复用 ID、重复冲销、未知目标、非活动账户均拒绝。
- 表中关键列与完整 JSON、自 SHA-256 逐项互验；账户必须存在、活动且币种一致。独立审计字节在加密关闭/重开前后完全一致。
- 通用金融审计在检测到 `liability_events` 表时进入 v58；检测到独立 `liability_history_events` 表时进入 v59；检测到配对表时进入 v60，并把负债、历史与配对的规范字节和数量纳入总指纹。旧结构仍保持原版本兼容。关键列篡改会使读取和全局审计失败。
- 产品身份财务库依次加入 v40 `identity liability events`、v41 `identity zero liability history events` 和 v42 `identity liability cash binding events` 迁移；各域独立追加，不修改已发布结构。
- 身份备份验证按每个本人账户分别读取负债事实与零负债历史，再与两个全表规范审计计数比对；任一域含其他账户事实即关闭恢复。恢复预览分开显示两类条数，确认后新隔离库逐条与审计字节一致。
- 活动主账代次摘要新增向后兼容的 `liability_history_events` 计数；有历史事实时将其完整规范字节连同负债事实纳入事实指纹，同数量换正文不能绕过候选/目标一致性检查。零历史的旧摘要仍沿用原编码。
- 身份账本折叠区会读取本人当前账户的原始负债与零负债历史。没有有效声明时保留负债事实但阻断余额；声明确认后自动驱动本金、应计利息、累计利息费用和净现金影响，无需每次重填。账户开户或现金为零不会被推断成负债为零，且计算仍不写现金事实。
- 当前身份账本开放零负债历史首次声明、修订与撤回的独立预览确认链。新 `liability_history_events` SQLCipher 表拒绝 UPDATE、DELETE 和 REPLACE；修订/撤回必须指向当前有效声明，旧目标分叉关闭失败。预览不写库，取消令牌不可确认，重复确认不重记；撤回后负债事实保留但余额重新关闭。
- 四种负债事实与冲销现默认读取已保存的零负债历史；临时历史只保留为旧调用兼容，若与已保存声明冲突则拒绝。预览期间任一负债或历史事实变化都会使确认过期。恢复工作区只读显示两类事实，Native 门禁拒绝所有新增、修订、撤回和冲销动作。
- 当前有效的原负债事实可进入同一预览确认链追加冲销。冲销前后均由正式核心重放，旧事实不删、不改；已冲销事实从候选中排除，未知、重复或会使剩余链无效的目标由核心/存储拒绝。恢复只读状态同时隐藏并拒绝冲销。
- 负债投影中的非零现金影响可与已有现金根事实人工配对；计息的零现金步骤不参与。金额和业务时点完全一致才计为精确，缺失、金额/时点不一致以及现金链被修订或冲正均明确为未配对或需复核。
- 配对/撤回自身也是追加事实；同一负债或现金根的重复活动配对、未知目标、计息目标及错账户关闭失败。它只记录关系，不创建、修改或冲正现金。预览冻结负债、历史、现金、配对四域，恢复工作区只允许读取。
- `v02-liability-core-red.log`：实现前模块不存在，合同编译红灯。
- `v02-liability-final.log`：core 3 passed、storage 3 passed；覆盖黄金值、历史知识前缀、失败关闭、不可变存储、现金表零写入和加密重开。
- `v02-liability-process.log`：独立子进程 1 passed；Windows 以 `CREATE_NO_WINDOW` 启动，事务提交前退出码 121 后读回 0 条，正式保存后退出码 122 再开库读回本金/现金 `1000/1000`。
- `v02-liability-audit.log`：storage 4 passed；新增全局审计 v58、重开一致及关键列篡改拒绝。
- `v02-liability-audit-regression.log`：旧基础恢复、既有 v57 严格组合恢复和公司行为审计各 1 passed，证明无负债表的旧路径版本与恢复不变。
- `v02-liability-clippy-final.log`：core/storage 定向 Clippy 退出 0；命令只豁免仓库内已存在且不属于本增量的既有 lint 类别，新文件没有剩余告警。
- `v02-liability-audit-build.log`：Windows debug/no-bundle 构建退出 0；EXE SHA-256 为 `f7e707a3fa5318ca4727a1bfeb1b23ffcb14a43cbe8634f2a075299f13d79a84`。
- `v02-liability-identity-recovery-red.log`：修正测试夹具后只剩恢复预览缺少 `liability_events` 的预期编译红灯。
- `v02-liability-identity-recovery-green.log`：1 passed；身份库迁移、2 条事实备份、预览计数、隔离恢复、逐条相等及恢复库审计计数全部通过。
- `v02-liability-final-suite.log`：core 3、storage 4、独立进程 1、身份恢复 1、迁移 2，全部通过。
- `v02-liability-identity-regression.log`、`v02-liability-v57-regression.log`、`v02-liability-active-finance-regression.log`：既有身份恢复、v57 严格组合恢复及活动主账切换各 1 passed。
- `v02-liability-ui.log`：共用财务审计摘要合同 1 passed，前端 TypeScript 检查退出 0；恢复预览与主账代次摘要均显示负债事实条数。
- `v02-liability-clippy-after-identity.log`：storage lib Clippy 退出 0；本次改动文件没有诊断，日志中的 41 条为仓库其他既有 lint。
- `v02-liability-identity-build.log`：当前 Windows debug/no-bundle 构建退出 0；EXE SHA-256 为 `35eb4ab2419a782ad8c9585e3df6f69fc33ac98b325fc055a3421a462e18a9b4`。
- `v02-liability-view-red.log` / `v02-liability-view-green.log`：先以 Ledger 缺少只读入口得到编译红灯，后转为 1 passed；无历史时保留 2 条事实并关闭余额，有明确起点时精确得到本金 1000、应计 20、费用 20、现金影响 1000。
- `v02-liability-panel-storage-final.log`：身份 Ledger、迁移、备份与恢复的合并合同 1 passed。
- `v02-liability-panel-native-final.log`：Native `liability_read` JSON 合同 1 passed；接受空历史或完整显式历史，额外写入字段因 `deny_unknown_fields` 拒绝。
- `v02-liability-panel-ui-final.log`：历史输入失败关闭 2 passed、折叠只读呈现 1 passed，TypeScript 检查退出 0。
- `v02-liability-panel-storage-clippy.log` / `v02-liability-panel-native-clippy.log`：两端 Clippy 均退出 0；本次新增文件/行无诊断，Native 日志只保留 `identity_client.rs` 既有旧行告警。
- `v02-liability-panel-build.log`：最新 Windows debug/no-bundle 构建退出 0；EXE SHA-256 为 `60a4a72ebdf069c0725c8541957694491dfacec5491a387644e7bd394dfa69dd`。
- `v02-liability-write-red.log` / `v02-liability-write-green.log`：Ledger 写入方法缺失的 6 条编译红灯转为预览、取消、确认、重试、关闭重开合同通过。
- `v02-liability-write-storage-final.log`：2 passed；身份写入依次借入1000、计息30、付息10、还本250，最终本金750、应计20、费用30、净现金影响740；4条事实跨两次重开一致，现金事实与账本现金保持0。恢复账本能读取2条既有事实但写入被只读门禁拒绝。
- `v02-liability-write-native-test.log`：Native `liability_read / liability_preview / liability_confirm / liability_cancel` JSON 合同 1 passed。
- `v02-liability-write-ui-final.log`：历史与写入草稿失败关闭4 passed；普通账本显示预览确认表单、恢复只读隐藏全部写控件的SSR 2 passed；TypeScript检查退出0。
- `v02-liability-write-storage-clippy.log` / `v02-liability-write-native-clippy.log`：两端Clippy退出0，本次新增行无诊断。
- `v02-liability-write-build.log`：当前 Windows debug/no-bundle 构建退出0；EXE SHA-256 为 `bd75d103d50d424014fa8a7498dadd614306560f4aa6da059c9aac4073873258`。软件未启动，相关进程和端口均0。
- `v02-liability-reverse-red.log` / `v02-liability-reverse-green.log`：冲销草稿/预览方法缺失的编译红灯转为黄金链通过；冲销“支付利息10”后旧记录保留，事件4→5，应计20→30、净现金影响740→750，重复确认和关闭重开一致。
- `v02-liability-reverse-storage-final.log`：身份迁移/恢复与新增/冲销合并合同2 passed；`v02-liability-reverse-native.log`：五类负债Native动作JSON合同1 passed；`v02-liability-reverse-ui.log`：输入合同4、普通/恢复SSR2及类型检查通过。
- `v02-liability-reverse-storage-clippy.log` / `v02-liability-reverse-native-clippy.log`：两端Clippy退出0，本次新增行无诊断。
- `v02-liability-reverse-build.log`：最新Windows debug/no-bundle构建退出0；EXE SHA-256 为 `b42c26f9b88580394f56b63cabb04d39e0449f1ef8223c44f305e729beca8b52`。软件未启动，相关进程和端口均0。
- `v02-liability-history-red.log` / `v02-liability-history-green.log`：核心声明、修订、撤回和旧目标分叉合同由缺接口红灯转为 1 passed。
- `v02-liability-history-storage-red.log` / `v02-liability-history-storage-final.log`：v41 不可变历史存储从缺接口红灯转为基础 6 与身份 3 全通过；v58 旧结构兼容、v59 双域审计、加密重开及追加链均覆盖。
- `v02-liability-history-recovery.log`：1 passed；声明→借入→重开→修订→撤回→备份→恢复保持负债 1 条、历史 3 条，恢复只读拒绝历史写入。
- `v02-liability-history-native.log` / `v02-liability-history-ui.log`：Native 九类动作 JSON 1 passed；前端草稿失败关闭、普通/恢复 SSR、双域摘要与 TypeScript 检查通过。
- `v02-liability-history-storage-clippy.log` / `v02-liability-history-native-clippy.log`：两端 Clippy 退出 0，本次相关文件无诊断。
- `v02-liability-history-build.log`：Windows debug/no-bundle 构建退出 0；该次 EXE SHA-256 为 `45522235da3f79b0a85a1d7f20e816e1594945bb0a24054b72f1d044a2d8c10c`。软件未启动，项目进程与开发端口均 0。
- `v02-liability-cash-pairing-red.log` / `v02-liability-cash-pairing-green.log`：核心配对接口由缺模块红灯转为 1 passed；覆盖精确、缺失、金额/时点不一致、现金修订/冲正、重复占用和零现金计息排除。
- `v02-liability-cash-binding-storage-red.log` / `v02-liability-cash-binding-storage-green.log`：v42 配对存储由缺模块红灯转为 1 passed；配对2→撤回后精确1/未配对1，加密重开且现金零新增。
- `v02-liability-cash-identity-final.log` / `v02-liability-cash-switch-final.log`：身份追加链、备份恢复和旧主账切换各 1 passed；恢复后负债1、历史3、配对2，恢复库只读。
- `v02-liability-cash-native-final.log` / `v02-liability-cash-frontend.log` / `v02-liability-cash-typecheck.log`：Native 五动作、前端草稿与普通/恢复SSR、类型检查均通过。
- `v02-liability-cash-storage-clippy.log` / `v02-liability-cash-native-clippy.log`：两端 Clippy 退出0；`v02-liability-cash-windows-build.log`：Windows debug/no-bundle构建退出0，当前EXE SHA-256为 `f9fe9f51bb1580d037d1d3faea4023ffb866df3e1207393ae8287dce0c107810`。软件未启动。
- 新文件已单独 rustfmt，受影响文件 `git diff --check` 退出 0；构建后仓库相关进程 0、端口 9467/17365 监听 0。

## 尚未放行

本增量已进入产品身份财务库迁移、备份/恢复审计、恢复预览、活动主账代次摘要，以及身份 Ledger 的只读审阅、零负债历史声明/修订/撤回、四类事实、追加冲销和已有现金人工配对/撤回。配对不生成或纠正现金，也未接跨币种报告。本轮仅有 Native/UI 合同与 Windows 构建，没有实际 GUI 点击验收。没有真实贷款、券商融资、利率、账户或 API。净现金影响不能当作可用现金余额。负债复利、浮动利率、费用税费、抵押品、保证金和跨币换算仍未实现，V02 继续为“部分，未放行”。
