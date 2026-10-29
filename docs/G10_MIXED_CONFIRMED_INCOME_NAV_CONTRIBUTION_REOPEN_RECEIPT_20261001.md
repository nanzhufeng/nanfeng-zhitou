# G10 已确认定存净利息、基金 NAV 变化与混合贡献冻结重登

唯一串行后继01a0f4a4-c36a-7aa1-aa04-0d8dfb81766c已使用软件开发项目local环境显式model=gpt-6.1-sol/thinking=medium创建；创建后SQLite回核原主线与后继均gpt-6.1-sol/medium、后继cwd为软件开发父目录（执行仍需实际checkout绝对workdir），wait_threads确认active/inProgress。阶段context_gate70.29%HANDOFF，本聊天停止源码/测试/构建，仅此交接登记。workflow audit HARD_ERRORS none，既有全局AGENTS软超限与Skill元数据警告不在此范围。旧next原字节归档docs/archive/next-codex-prompt-20261001-01a0f48b-before-mixed-income.md，SHA D53E56DF4772F972DA08BD01662CDBC96B699CFC4AD9B3B6E2B770C9F7ECFC5B。

2026-10-01，聊天01a0f48b-3a7f-71f1-a16c-a994f10c9af9；原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。只读SQLite核双方实际gpt-6.1-sol/medium。实际checkout C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou，单主代理，HEAD53fa319/codex/v00-foundation。起始792逐文件WIP（normal口径728），全部保留，不以计数口径差异当覆盖。MC-00/03/04/12/13，ADR见 ADR_G10_MIXED_FROZEN_MONEY_CONTRIBUTION_20261001.md。

## 修复与边界

旧范围收益包含基金，贡献适配却只取账本账户。基金NAV不变时漏项被零差值掩盖。本轮从同一冻结 opening/closing.fund_portfolio 按稳定group加入基金分项，包含范围声明中的缺端点组；沿用核心精确Decimal，所有贡献之和必须对回 frozen money_pnl。缺两端/FX或总额不符拒绝认证。基金结算资金流分项归属尚未证明时明确不可用，不泛化申购赎回支持。只读适配不改旧冻结格式、原字节、审计、金融事实、收益率求解或迁移。

正常原低频按钮显示账本账户与基金分项；设置功能审阅同步范围及去留/入口建议，未新增常驻按钮。已到账定存净利息包含在账户价值变化，独立利息来源小计不能再次相加。完整混合价格/利息/费税/FX归因仍Unknown，不放行整体G10。

## 独立样例与正常路径

正常合成身份、CSV确认证券2股成本201USD，初始现金1000USD。正常现金支出100与无利率定存合同→本人正常确认现金到账102、实际利息3/税1/罚金0、提前结清本金100、净利息2USD；不从缺利率估算收益。正常基金抄录及独立期初确认10份/成本18CNY；正常追加下一日声明10份、NAV2→3CNY，均本人声明、外部未验证，没有虚构申购。

正常报价与本地FX归档→本人选择精确证券现金账户和独立基金范围→正常汇总/收益审阅与冻结→CloseMainWindow正常关窗→同身份同资料库重登。所有业务写入均正常控件；独立公开只读接口只作补证，没有内部写/SQL代替正常确认。DOM控件激活不是OSmouse，无截图视觉QA。

- 期初2026-09-19T00:00Z：现金799+证券2×110=220+基金10×2×0.2=4，1023USD。
- 期末2026-09-20T00:00Z：现金1000−201−100+102=801+证券2×120=240+未收回定存本金0+基金10×3×0.2=6，1047USD。
- 本人正常核对定存出资与结清两现金流按该范围为内部流，外部0；金额收益1047−1023=24USD。
- 账户贡献22（证券端点变化20+已到账净息2），基金贡献2（30−20CNY按0.2换算）。正常界面可见总贡献24、账户22、基金2、净息来源3−1−0=2；净息不重复加到总贡献。
- 认证TWR8/341等于24/1023，1子期间，独立整数核区间[0.023460410557,0.023460410558]夹真值。XIRR沿用固定act365与上限100，no_root_in_range；原1043^365>101×1023^365亦为本1047更高增长的下界证明。不扩搜索、不补数。
- FX为合成CNY/USD0.2、本人声明official且外部未验证；证券报价为合成derived_estimate及本人声明trading。来源不是真实市场/银行/基金外部认证。

先缺FX总值Unknown，先缺期初来源另冻Unknown收益；补合法合成端点后另冻正向收益，原Unknown完整对象及正文不变。

## 验收证据

`.runtime/g10-mixed-income-native-final.log`：exact主能力1/1、0fail、0skip；业务70827.1529ms（含明确45000ms阶段停顿），总77361.2397ms。范围bf722f6e525d41166dd8612fc8369e2c；汇总9385de05e237956f2492104c272a57f5；Unknown收益d726e4f79e0c4b60102ff4bf5a5f85c5；正向收益69c0c0cae4dfa38b78c835d8094c1ca1。

完整汇总Frozen、两收益Frozen、贡献响应、净利息响应、定存合同与结清/现金/成交/来源/证券目录、基金账户/配置/两声明原资料/独立期初facts重登deepEqual。可见两历史收益正文、贡献与净利息正文逐字相同。实时汇总只规范化明确动态知识截止显示时间，冻结全部时间/来源/指纹保持；不泛称全金融域、密文、真实账户已验。

`.runtime/g10-mixed-income-storage-final.log`：旧冻结/audit/reopen合同1/1、零ignored、0.29秒；内含独立冻结基金4→6贡献2、原bytes保持、缺FX、缺单端/两端范围行与总额不符Unknown的适配合同。这是合成适配合同，正常来源证据以上述GUI为准。前台contributionRead9/9与FrozenContribution展示合同通过。完整App final verified build exit0/Rust20.57秒（含TS/Vite及资源staging），`.runtime/g10-mixed-income-debug-verified-build.log`；Debug SHA0402734952F6C9A49392F38C31A1E49C95B62F907C8AFCAD368E761DEE4D0728。

## 红灯与运行边界

first.log缺FoundationProbe显式验收env而skip1，绝不计通过。enabled/account.log正常基金账户选择及busy期间控件被禁用导致驱动失败；form-state及settled诊断确证输入disabled、两确认框false，修为等待原正常可编辑控件，不改产品门禁。form-state范围勾选假设错误，修为等目录就绪且只勾未选项；ready.log结清本金0栏省略导致驱动旧文案断言失败，改由定存投影验证本金0。editable.log已过金额/贡献/利息但重登补读RATE_LIMITED；最终在冻结与正常关窗阶段间停45秒，通过且明确时间，不改生产120POST/60秒、清表、写重试或扩就绪超时。各红日志保留。

首轮候选测试曾在构建session未明确结束时开始，不用其结果放行；最终verified build已明确完成后才运行上述final GUI，最终唯一绿链来源明确。固定D缓存与tmp，核空闲约470.73GiB；临时Rust8388608/每Node2048/finally恢复。最终仅普通Release PID129372，标题南枫智投、Responding=true，SHA4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA未覆盖，无Debug残留。

## 真正主余项

补充最小guard验收：`.runtime/g10-mixed-income-flow-guard.log` 1/1、0ignored、0.30秒。在端点贡献总额仍相等的合成基金结算流下，实际guard返回fund_contribution_flow_allocation_unproven且所有分项拒绝认证；不是仅以总额对账替代资金流归属证明。只追加测试分支，未改最终App源码，未重跑已绿GUI。

下一优先核基金真实规范结算的贡献分项资金流归属：已确认范围内现金↔基金份额变化的资金不能当收益，fund-only外部流也不能挂到未选账本账户；以Fund settlement唯一owner和冻结前缀来源推进最小正常闭环。先核已有绿链，不重复本24USD或本金20USD、G14/G07/G13/G18/G17、小XIRR边角。缺真实资料/凭据暂跳不计完成；完整混合细归因与整体G10/G01–G24、G06新Release及安装升级实际交付仍缺，受保护Release不自动发布。阶段context预警，停止本聊天源码/测试/构建，只紧凑交接唯一显式同模型后继。
