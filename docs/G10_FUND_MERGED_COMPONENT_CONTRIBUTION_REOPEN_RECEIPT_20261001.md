# G10 同一基金组两订单合并扣款的分项贡献与正常重登

阶段结束WIP all806，全保留；workflow audit HARD_ERRORS none，最终context_gate62.49%/WARN，阶段变化交接，不以累计原始Token触发。旧next原字节归档docs/archive/next-codex-prompt-20261001-01a0f4c8-before-fund-merged.md，SHA7DE3682746D418EAE5CABE0996ABB25ADE0066CAFE45FDA7C9E9DF3F86F9941A。动态三个首段下历史原字节均与回滚副本一致，next已转G06普通交付；未创建重复编码聊天。

2026-10-01，聊天01a0f4c8-763f-7653-967b-d46e621a4aee，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。只读SQLite核双方gpt-6.1-sol/medium。实际checkout C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou；HEAD53fa319/codex/v00-foundation，起始WIP all802，全部保留。对应MC-00/03/04/12/13及ADR_G10_FUND_SETTLEMENT_COMPONENT_FLOWS_20261001.md。Fund settlement为唯一事实owner，Portfolio Returns只读适配冻结。G10子阶段仅测试驱动和文档，无产品源码/schema/算法变更或新Rust/App编译；随后G06普通非probe构建另见G06_ORDINARY_DEBUG_BUILD_ISOLATION_BOUNDARY_20261001.md。

## 独立正常样例

隔离合成身份，正常页面控件及明确确认写入；同一基金组独立期初10份/NAV2CNY/成本18，期初后分别1ms、2ms申请两订单各10CNY，各独立JSON确认5份/NAV2/价值10。两结算JSON各分配11/费1，allocation_index分别1/2、count2、共同现金来源及total_actual22/total_fee2；两规范回执关联同一正常现金事件−22、顺序1。最终基金10→20份、20→40CNY。

| 范围 | 期初→期末 | 组合外部流 | 分项资金流 | 金额贡献 |
| --- | --- | --- | --- | --- |
| 现金＋基金 | 1020→1018 | 0 | 唯一现金−22；基金两腿各+11 | 现金0，基金−2，总−2 |
| 仅基金 | 20→40 | 22 | 唯一组合流22；基金两腿各+11 | 唯一基金−2，无未选现金分项 |

独立核两候选/两确认的金额、份额、NAV，确认及结算原文逐字字节与SHA，唯一订单/确认/回执、owner/context/account/currency、分配序号及共同现金根、实际11/费1/未解释差额0、现金−22/时点/顺序。两冻结都只有一条组合flow，完整source对象分别与唯一现金record或规范receipt相同；基金分项通过精确`:receipt:<id>:fund:<group>`归属段核各11。完整冻结source字符串在重登deepEqual中逐字保持。

## 正常关闭重登及最终证据

正常CloseMainWindow，同身份同隔离库重新登录；两份完整Frozen、Contribution、fund_orders_view.facts、fund_settlement_view deepEqual，两份可见贡献正文逐字相同。公共只读IPC仅作独立补证；DOM正常控件激活不是OSmouse，无截图视觉QA或真实外部基金/银行认证。

- 最终`.runtime/g10-fund-merged-contribution-native-state-final.log`：1/1，零skip，业务113644.5468ms，总117120.0663ms，exit0。冻结前/重登前各45000ms明确停顿；生产120POST/60秒不改，无清表、自动写重试或扩大就绪timeout。
- 完整范围冻结35103ff927565b4911e7e4a6320980dd；基金单独84f96cd21b419e13bc1d05eab3bf0a89；group5d556d207821e7b7a3d8331d8f5ad8d1；回执664e694e7888bd834a5ec4f4ab7850d9、472463c4f20aee9fda7514785d8e09e1。
- `.runtime/g10-fund-merged-contribution-receipt.json`保存最终三个测试文件及原始日志SHA；主驱动b7b9051fd0dcff23cc19479f6725f8f74c3003f2a7fc6f020941b50b850a2cb3，贡献模块e0a31d155cf0a7fb35ff077b39e1b2ef71c5c282747b0af4e15349d0a6d05ada，独立来源模块08a276fd7c1d3fa7ed25142174a747513116766f0588844a7ed9eb8827bccb68；最终日志20cbeda2d021f4d5b97a8414c9dc8c4b45677433e3243deac8aadf436cbdf753。
- ready-final此前也1/1零skip，115409.611ms/总118990.1397ms；之后按正常状态统一按钮及祖先fieldset可用、目标原文SHA、保存预览消失等待，形成以上最终源码版收据；不再重复本绿链。
- first红：两确认展开时全局文字按钮选第一份原文，第二订单未获独立确认；改为对应SHA的唯一按钮。exact-confirmation红：fund-only公共flow ID含首回执，任意substring把两腿都匹配首笔；改为精确归属段，不放宽唯一性。final红：首份归档节点出现早于按钮恢复，click返回false；统一就绪等待。全部日志保留，不把这些驱动红灯归因于产品计算或修改门禁。
- 三测试文件Node2048语法检查通过；每Node临时2048、固定D:/CodexBuildCache/nanfeng-zhitou-tmp、finally恢复。复用前继完整Debug SHA60C051FE74D2744C5C6343CF41ADAA62FBE9F88695B885C7018DA0C1DC894CA9，运行前回核相同；不冒称本轮重新执行storage/前台合同或构建。
- 最终仅受保护普通Release129372，标题南枫智投、响应，SHA4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA不变，无Debug残留。运行前C/D空闲105375100928/503751479296字节，无第二构建缓存。

## 下一主要阶段与范围限制

本例是同一基金组两订单合并，不证明跨不同基金组、部分组范围、正常拆分、晚到NAV/回执或现金修订后旧冻结、复杂FX/完整细归因。只有fee_amount，无独立tax_amount；不声称税款分解。真实凭据原件缺失，G10/G01–G24整体未放行。

重新核原差距审计G06为P0、G10为P1，下一主阶段优先最新源码的普通Windows交付差异，停止继续本合并合成边角。已只读核scripts/app.ps1：普通Release唯一输出是受保护PID129372当前文件，运行门禁先于任何构建/staging；无候选输出参数。package-windows.ps1仅按已有Release收据复制EXE/资源并打包，不编译最新源码；不能把旧包或Debug/probe算最新普通Release。当前收据修改时间2026-09-30T00:11:00.8625459Z、hash4F78184B。开始菜单“南枫智投本机提醒 Debug.lnk”指固定Debug，无参数，未启动；普通桌面入口本次限定清单未发现，不能泛化所有机器位置。main.rs Windows GUI子系统已明确，最新普通启动/版本/身份能力仍需实际普通EXE证据。

不关闭/覆盖受保护程序、不临时改缓存或增加整套候选profile、不擅自外部发布。下一先设计或核项目支持的安全候选交付入口，并证明复用现有依赖缓存与独立成品/资源路径；若仍不支持，明确该阻断事实，再凭当前源码选择实际P0产品缺口，不以旧审计中的历史结论充当当前缺陷。动态回滚副本`.runtime/g10-fund-merged-contribution-before-handoff`，旧next原字节另行归档；阶段切换由主能力变化触发，非累计原始Token。
