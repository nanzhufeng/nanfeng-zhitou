# G10 正常基金赎回结算分项贡献与冻结重登

阶段context_gate最终51.99%/OK；交接由赎回闭环→正常合并主能力的阶段变化触发，不由累计原始Token触发。最终WIP all802。唯一后继01a0f4c8-763f-7653-967b-d46e621a4aee已在软件开发local项目显式gpt-6.1-sol/medium创建，创建后SQLite核原主线与后继均匹配，wait_threads确认active/inProgress；本聊天停止源码/测试/构建，仅交接。

2026-10-01，聊天01a0f4bc-0330-7a60-8052-39bb64e9b15a，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。只读SQLite核双方gpt-6.1-sol/medium。实际checkout C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou；HEAD53fa319/codex/v00-foundation；起始WIP all800，全保留。MC-00/03/04/12/13，沿用ADR_G10_FUND_SETTLEMENT_COMPONENT_FLOWS_20261001.md；Fund settlement唯一保存owner，Portfolio Returns只读冻结适配。未改产品源码、正式库、schema、收益算法或冻结格式。

## 独立输入与结果

隔离合成身份，全部业务写入通过正常页面控件与人工确认流程。正常手工声明期初10份/NAV2CNY、独立成本18；期初后1ms申请赎回4份，独立JSON确认4份/NAV2/价值8；独立结算JSON实际到账7、费用1，明确关联正常现金事件+7/顺序1。

- 完整现金＋基金范围：1000＋20=1020 → 1007＋12=1019；组合外部流0、金额收益−1。现金分项+7、贡献0；基金分项−7、贡献−1。
- 基金单独范围：20→12、外部流−7、金额收益−1；只有基金分项，未生成未选现金账户。
- 冻结基金份额10→6、NAV均2、价值20→12；本金赎回不成为收益，实际费用1不丢失。

独立断言：申请种类/份额、确认份额/价值/NAV，确认及结算原文逐字字节与独立SHA，唯一receipt与order/confirmation/owner/context/account/currency一致，到账7/费1/未解释差额0、时点与顺序，冻结flow原金额/converted/币种/owner/时点及完整source对象与规范回执相同。完整Frozen source字符串在重登比较中逐字保持；未把JSON字段排列重建当作原始字节。

## 正常关窗重登与证据

正常CloseMainWindow关窗，同身份同隔离资料库重新登录，两份完整Frozen、Contribution、正式fund_orders_view.facts与fund_settlement_view（含原文和现金链接）deepEqual，两份可见贡献正文逐字相同。公共只读IPC用于独立补证；DOM正常控件激活不是OSmouse，没有截图视觉QA或真实外部认证。

- 最终`.runtime/g10-fund-redemption-native-final.log`：1/1、零skip，业务111376.2711ms，总118959.5623ms，exit0；含冻结前与重登前两段各45000ms停顿。生产120POST/60秒不变，无清限流表、自动写重试或扩大就绪超时。
- 完整范围冻结b681e523f127877696ac6c890a9628f8；基金单独ea6db6fd2e892789462294a19de116ce；基金group53f8f737869a2e1ac427137dccd8cebc；唯一结算receipt62a5b5150e890e0f4d01a64d402ec05e；现金f75f68bc8282946ce16c08f21ae16467。
- first日志：1/1零skip，111322.4828ms/总119046.7244ms，先证明两范围金额与重登。provenance日志红灯为测试驱动把CashFact.effective_ms现有整数文本IPC当数字；改为严格String预期，未改产品序列化。最终新增来源断言全部通过。
- 两个修改测试模块`node --max-old-space-size=2048 --check`通过；每Node临时2048，环境在finally恢复。本轮只改测试驱动与文档，不新增Rust/App编译；不将前继storage/前台检查称为本轮重新执行。
- 复用前继明确完整构建的Debug EXE，SHA60C051FE74D2744C5C6343CF41ADAA62FBE9F88695B885C7018DA0C1DC894CA9，运行前核实相同；前继完整App构建exit0/Rust30.17秒，详见申购收据。
- 结束后仅受保护普通Release129372，标题南枫智投、响应，SHA4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA；无Debug残留。固定D缓存/tmp，C/D空闲运行前105817948160/503856939008字节，未生成第二构建缓存。

## 未完成与接续

结算模型只有fee_amount，没有独立tax_amount；本轮不证明独立税款分解或外部税凭据。正常合并/拆分、晚到NAV/receipt和现金修订后旧冻结、复杂FX与完整细归因仍未验；真实基金/银行原件缺失，整体G10/G01–G24未放行。G06新Release/安装升级仍缺，受保护运行版本不自动发布。

下一主能力为正常合并结算两独立订单→一现金事件→两规范分配完整加总→现金＋基金与fund-only范围来源/贡献→冻结正常关窗重登。先核已有绿链；前继合并仅适配单测，不是正常GUI贡献验收。旧申购/本赎回及24/20USD等绿链不重跑。

阶段切换后本聊天停止源码/测试/构建，仅更新动态交接及唯一显式同模型后继。原next原字节归档docs/archive/next-codex-prompt-20261001-01a0f4bc-before-fund-redemption.md，SHA F7CB2E98503D881E6163EB932AC58867D2941DCDF71551B121B76E273E807F43；交接文档回滚副本.runtime/g10-fund-redemption-before-handoff。workflow audit HARD_ERRORS none，既有全局AGENTS软超限和Skill元数据软警告不在本范围。
