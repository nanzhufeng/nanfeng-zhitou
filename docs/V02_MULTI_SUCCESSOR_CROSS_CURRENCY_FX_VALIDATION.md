# V02 多继受纯换股跨币 FX 冻结验证（2026-09-13）

同币种母仓的多继受纯换股并购现以 v14 支持单一目标币种的只读成本投影。每项继受先按自身精确成本比例冻结 USD 源成本，再以同一已保存、直接、Official/Human Trading 的 USD→EUR 证明换算为 EUR；不创建现金、成交、卖出、收益或外汇事实。

黄金链：母仓 100 股／USD 成本 10,010，3:2 与 1:2 两项 EUR 继受按 4/5、1/5 分配，冻结为 150／EUR 7,207.2（源成本 USD 8,008）和 50／EUR 1,801.8（源成本 USD 2,002），目标成本合计 EUR 9,009。两项仍须 Human 独立交付；撤销第一项交付后仅该 EUR 目标恢复 Unknown，第二项保持有效；SQLCipher 关闭重开与审计一致。

仅允许纯换股、同一目标币种与一条直接 FX 证明；现金、CIL、预扣税、混合目标币种、逆向/多跳 FX 和未交付目标均拒绝。交付本身绝不创建现金、成交、卖出、收益或外汇事实。

## 2026-09-13：已交付 EUR 目标的真实成交重放

owner 显式注册并启用 EUR 后，另行保存的真实 EUR 目标 Listing 成交可叠加至多继受的只读开仓，不需要也不产生 USD 现金、额外 FX 或合成买入。黄金链中第一项 150／EUR 7,207.2 卖出 150 @ EUR 80 后重放为 0／EUR 0／已实现收益 EUR 4,792.8；第二项仍为 50／EUR 1,801.8／收益 EUR 0。两项不串扰，SQLCipher 关闭重开与现金审计一致；撤销第一项交付仍只使第一目标 Unknown。

初次红灯证明测试夹具若未启用 EUR，`trade_executions::save` 会正确拒绝该成交；修复仅补夹具的 EUR 注册／启用，没有放宽生产门禁。定点 1/1 和完整 Storage action contract 30/30 通过：`.runtime/validation/v02-multi-successor-fx-trades-storage-{red,green,full}-20260913.log`。

## 2026-09-13：严格目标比例动作与后续成交

第一 EUR 目标的 Human 确认 2:1 分拆后，另行保存的 EUR 卖出 60 @80 按严格时序重放为 240／EUR 5,765.76／平均 EUR 24.024／收益 EUR 3,358.56；第二目标继续为 50／EUR 1,801.8／收益 EUR 0。所有交付必须先于动作和成交，成交不得同毫秒或以未结算区间跨越动作；关闭重开、现金审计及第一项交付撤销隔离均通过。该读取不创建账户现金、外汇、报告币收益或合成买入。

验证：Core action contract 44/44 与 SQLCipher Storage action contract 32/32 通过，专项日志为 `.runtime/validation/v02-multi-successor-cross-currency-mixed-timeline-storage-{target,full}-20260913.log`；未构建或启动 EXE。

验证：Core 红灯/全量 43/43：`.runtime/validation/v02-multi-successor-fx-core-{red-1,full-1}.log`；SQLCipher 定点/全量 30/30（含单项交付撤销隔离）：`.runtime/validation/v02-multi-successor-fx-storage-{targeted-1,targeted-2,full-2}.log`；受影响 Clippy 退出 0（既有 core 9、storage 41 警告）：`.runtime/validation/v02-multi-successor-fx-{core-clippy-1,storage-clippy-1}.log`；Windows debug 构建：`.runtime/validation/v02-multi-successor-fx-windows-build-1.log`，未运行 EXE。
