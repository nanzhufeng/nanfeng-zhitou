# G10 正常基金申购结算的分项贡献与冻结重登

唯一后继01a0f4bc-0330-7a60-8052-39bb64e9b15a已在软件开发local项目显式gpt-6.1-sol/medium创建；创建后SQLite核原主线与后继均匹配，wait_threads确认active/inProgress。阶段context_gate最终71.7%HANDOFF，本聊天停止源码/测试/构建，仅交接。最后WIP all800，未清理或覆盖。旧next原字节归档docs/archive/next-codex-prompt-20261001-01a0f4a4-before-fund-component.md，SHA DBE79D6D05E5492EF1DC4934776ABF4802A564B47C33F9059F7920485C65EBF6。

2026-10-01，聊天01a0f4a4-c36a-7aa1-aa04-0d8dfb81766c，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。只读SQLite回核双方gpt-6.1-sol/medium。实际checkout C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou；HEAD53fa319/codex/v00-foundation，全部WIP保留。MC-00/03/04/12/13，方案见ADR_G10_FUND_SETTLEMENT_COMPONENT_FLOWS_20261001.md。

## 结果与独立常量

正常合成身份、本人手工声明10份/NAV2CNY、独立期初成本18；正常申购申请20CNY、独立确认新增10份/NAV2/价值20；另行归档独立结算JSON实际扣款22、费用2，与正常现金事件-22明确关联。业务写入全部正常控件，不使用SQL/内部写绕过。

- 完整现金＋基金范围：期初1000现金＋20基金=1020；期末978现金＋40基金=1018；组合外部0，金额收益-2。现金分项收到-22、基金收到+22；现金贡献0、基金贡献-2，总贡献-2。申购本金未计收益，实际费用未被零化。
- 基金单独范围：20→40，外部资金22，金额收益-2；唯一基金分项收到22，没有生成未选现金账户。
- 基金确认份额10→20、NAV均2。原低频贡献读取区可见精确分项、-22/+22资金流、现金事件及回执标识；完整可见正文重登逐字相同。

正常CloseMainWindow关窗、同身份同资料库重登：两份完整Frozen收益、两贡献响应、正式fund_orders_view.facts、fund_settlement_view（原文件/回执/现金链接状态）deepEqual；两可见贡献正文精确相同。公开只读IPC只作独立补证，DOM正常控件激活不是OSmouse，未做截图视觉QA或真实外部认证。

## 实现及兼容

贡献读取从冻结closing.cursor.funds.settlements与known_ms取规范Fund回执，从同冻结FX前缀按结算时点换算。核完整source字节/owner/币种/金额/时点/顺序与范围；完整合并分配精确加总，对未知、缺回执/FX、部分范围或错属拒绝。分项反向腿不改变既有组合external_total口径。旧冻结格式、原字节、审计、正式事实及收益率算法不变；设置功能审阅同步。

## 验收证据

- `.runtime/g10-fund-component-native-final.log`：1/1、零skip，业务111780.5666ms，总119001.4856ms。包含两段各45000ms的明确阶段停顿；生产120POST/60秒不变，无清限流表、自动写重试或扩就绪超时。
- 完整范围冻结0f0e82e7d4517d3354871ecb5be5da1b；基金单独冻结307e4a8a91387a6ee96071fe66eb763d；基金group372f6f9ccd9af6e4717a9a84df47b737；结算回执6701325d68a62cfde38157246b137015。
- `.runtime/g10-fund-component-storage-merged-final.log`：1/1、零ignored，0.28秒/编译8.42秒。独立合成适配合同包括相反腿、基金单独范围、缺回执/FX、错金额/source/owner拒绝、完整合并11＋11及部分/缺分配拒绝；原冻结字节与audit/后加现金/reopen合同通过。合并只到适配合同，不冒称正常合并GUI已验。
- 前台`.runtime/g10-fund-component-frontend.log` 9/9、零skip；`.runtime/g10-fund-component-view-final.log` 展示合同通过。
- 完整App `.runtime/g10-fund-component-debug-build.log` 明确结束，exit0/Rust30.17秒，含TS/Vite及资源staging。Debug SHA60C051FE74D2744C5C6343CF41ADAA62FBE9F88695B885C7018DA0C1DC894CA9；此后仅测试驱动/测试模块/文档改动，无生产源码改动。最终GUI运行在该构建明确结束之后。

## 红灯及剩余边界

first/exact-source/form-state日志：期初标题含“非申购”被旧选择器误选，且保存期间表单仍disabled；状态诊断selected为空/勾选false/全部按钮disabled。修为真正申购候选且等保存完成，不改产品门禁。subscription/opening-diagnostic日志：旧夹具申购申请时间在期初之前，正常期初返回unconfirmed_order_at_cutoff、基金份额10/NAV2/价值20但总额Unknown；改为明确期初后1ms的申请，不将期初移到结算之后、不放宽Unknown。view首红由cwd不对，final从桌面目录运行通过；最初Cargo参数分隔与Decimal私有接口编译红保留于first日志。

赎回、正常合并/拆分、晚到NAV/回执与现金修订后旧冻结继续精确读取、复杂FX及完整混合因果归因仍未验；真实基金/银行原件缺失，整体G10/G01–G24不放行。G06新Release及安装升级实际交付仍缺，受保护Release不自动发布。

固定D缓存/临时目录，构建前空闲504535662592字节；临时Rust8388608、Node2048/finally恢复。Release129372，标题南枫智投/响应，SHA4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA不变；最终无Debug残留。workflow audit HARD_ERRORS none，已有全局AGENTS软超限/Skill元数据软警告不在本范围。

阶段上下文预警，仅完成本闭环后停止本聊天源码/测试/构建，更新交接并唯一串行同模型接续；不重跑已绿申购两范围或旧24/20USD/G14/G07/G13/G18/G17。
