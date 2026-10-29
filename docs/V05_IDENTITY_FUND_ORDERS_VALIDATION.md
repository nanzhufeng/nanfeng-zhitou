# V05 本地基金候选与独立确认验收

2026-09-09；基线9f994c1；MC-05/12 V05、MC-13；ADR-065。[范围](V05_IDENTITY_FUND_ORDERS_SCOPE.md)。本增量闭环完成，完整V05/V00–V10未关闭。

## 行为与所有权

仅当前身份、已确认非估算且同截止无冲突、当前enabled精确profile版本的声明可作为基金身份锚点。锚点绑定statement/profile/fund/币种及原文确认收据；声明份额不用于自动造订单。用户独立填写申购金额或赎回份额、币种、申请日期、可选估算与日期、理由，预览复选后保存本地FundOrder。UI明示“本地候选，不向平台提交”。平台profile的ImportFile权限约束本地来源；本次保存还要求操作级本人复选，不代表平台交易权限。

缺独立确认时不形成份额。独立本地JSON绑定精确order_id，保留原文、SHA、本地使用声明、解析问题和归档时间；错ID/估算/缺数值/日期无效不能发布。预览显示候选ID、SHA、确认份额/实际金额/净值、确认/净值/披露时间及预计投影，复选后原子追加既有FundOrderConfirmation和收据。确认official=false、reviewer为本身份，未验证真实外部来源。

FundOrder/FundOrderConfirmation、fund_position_projection、fund_reconciliation保持唯一事实/计算所有者。fund_cash_effects已调查，本轮不调用其缓存刷新，也不调用普通现金/成交/调账入口。已确认事实不删除或覆盖；取消只追加最小审阅事件（类型/目标/指纹/时间），不存取消预览原文、不产生可投影订单/确认。重复处理同预览拒绝并保留既有结果。

历史保存来源锚点/当时订单与确认前缀，确认时投影单独冻结；当前投影和当前对账另行纯读。新profile/声明冲突/订单变化使旧预览失效；后来disabled不会改写历史。预览超过5分钟、未来/倒退时间、错token、未复选、异身份拒绝。锁定/身份切换/恢复选择清理待确认状态。

## 迁移与隔离

身份catalog20追加不可变workflow事实表，不改已有迁移SQL。原fund_orders适配事务内save_order_tx/confirm_tx供原子用例复用，公开API保持原职责。旧库缺新表审计不创建；正常打开显式迁移。恢复/ActiveControl事实指纹纳入来源/候选/确认/取消历史，无新增workflow事实保留此前指纹。

恢复只读可查看当前投影、当时历史与原文；prepare、archive、finish（包括取消写审阅）全部拒绝。设置功能审阅同步折叠入口建议，提交订单后使旧基金资料面板重新读取，避免保留陈旧“当前对账”。

## 定向证据

- identity_workspace_contract 9项通过；本地订单合同单独补充复跑通过：未确认来源不能选；候选取消/过期/错币种；候选保存后仍Unknown；错ID及估算确认文件保留问题但不发布；文件重复同ID；确认取消不发布；申购10份matched、赎回9份difference；旧确认10份和原声明Unknown历史不变；profile后来disable及同截止冲突拒绝新候选；独立恢复事实一致；普通cash_events/trade_executions均0。
- 补充断言：真实第二个合成身份Bob不能选择Alice声明或处理其预览；确认原始SHA篡改/确认预览过期/归档前时间拒绝。隔离触发器使workflow收据INSERT失败时，canonical fund_orders也回滚为0；移除该精确触发器后重试成功。
- 既有fund_orders 3、fund_position_projection 3、fund_reconciliation 7项通过，保留原领域结果。原生24项通过，新增未复选拒绝、取消不生成订单、readonly纯读及四类写入拒绝、锁定清理。
- 首轮第二笔确认发现临时追加确认列表与落盘按ID读取顺序不同，导致输入指纹不一致；统一排序后上述契约全部通过。未改金融算法。
- TypeScript、前端打包、固定Windows程序构建通过；当前Bible清单53文件SHA一致；git diff --check通过。

## 真实Windows合成流程

固定程序 `D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`，SHA-256 `44dc72de00e54510e00e4ce1520596687f7c8a0920a623b14bc4183d06abcda5`。构建完成时保存479个源码文件manifest，验收后确认源字节未变化；最终提交绑定同一程序。

现有合成已确认statement作为精确身份，界面独立填写CNY申购20、可选估算21和日期/理由。第一次取消不生成订单；第二次明确保存仍无确认持仓。错order_id文件保留失败证据；独立确认文件预览取消后仍无确认；核对ID/SHA/数值/日期再复选，得到10份、成本20、matched。独立填写赎回1份，保存候选时仍10份，独立确认后为9份、成本18、difference（份额和净值日期）。此前申购确认当时10份历史保持不变，原statement当时Unknown收据不变。

原生重启及备份选包/独立码恢复后9条workflow事实逐字段一致；恢复只读UI无预览发布入口，四类原生写请求拒绝。返回原主库，现金1093/799/6995和交易2/1/1保持。两个候选、两份有效独立确认、一个错ID文件和两次取消审阅均保留，未向真实平台发送任何内容。

证据：`.runtime/validation/fund-orders/`的result.json、subscribed.png、redeemed-history.png、ui-run.log、storage.log、boundaries.log、native-test.log、frontend.log、build.log、build-source.json、bible.json、final-binding.json。两个截图已目视核对当前9份与当时10份的区别、候选ID/SHA/实际数值/日期和本地未提交标识。QA服务与EXE已关闭，17365/9349监听0；合成资料/备份/恢复目录保留。

## 限制与回退

全部为本地合成、外部未验证，不代表真实平台订单、官方确认或基金现金桥完成。未实现正式订单撤销/逆转、真实账号/API/用户CSV、网络提交及跨端；不允许普通账本因基金数据自动记账。UI沿用基础样式，未宣称独立视觉基线完成。

测试日志有SQLCipher VirtualLock资源警告，测试通过；构建仅链接器提示。context_gate仍因全局codex_thread_token_audit.py缺失未完成，未扩大修改全局工具。

回退依赖Git、固定程序SHA和相应加密备份，不删除新workflow或canonical事实，不用旧程序直接写catalog20库。需要旧版时用旧备份在独立工作区审阅，主库切换仍走既有明确确认流程。

## 2026-09-09 证据范围纠正

再投增量实测发现基金订单四个Ledger操作未统一检查恢复只读。此前Native/Windows拒绝证据不能推定这些存储接口全部覆盖；本轮已补共享financial_writable及四入口断言，见 [再投验收](V05_FUND_REINVESTMENT_VALIDATION.md)。旧合成业务与历史证据保持。
