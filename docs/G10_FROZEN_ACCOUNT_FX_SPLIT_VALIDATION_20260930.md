# G10 冻结账户原币与汇率拆分验收

对应 [ADR](ADR_G10_FROZEN_ACCOUNT_FX_SPLIT_20260930.md) 与 MC-00/04/06/10/12/13。正常组合 → 收益冻结历史 → 读取账户金额贡献，在原区域显示期末汇率口径的原币变化与汇率变化，复用既有只读 IPC；无新常驻按键。功能审阅已同步。

core `account_fx_split` 唯一计算：期末汇率口径原币变化 `(V1−V0−ΣFi)×r1`，汇率变化 `V0×(r1−r0)+Σ(Fi×r1−Ci)`，逐账户及总计精确对回既有贡献。storage 从当前身份精确冻结及原来源审计读取原币值、冻结 FX 观察/上下文、外部流及转换；原币/报告币、所有者、时点和每个资产转换需匹配，同账户汇率必须一致。缺证明/重复/不精确/无法对账保持 Unknown，无新迁移，历史收益字节不变，未使用当下行情回填。

实际验证：

- 核心独立黄金与拒绝合同 **2/2**。跨币原币 100→130 USD、外部流20 USD、期初 FX7/期末8/流FX7.5：既有190 CNY = 原币变化80 + 汇率变化110；同币 FX0。空/空白证明、重复账户/外部流、错误转换、对账不符及溢出拒绝。日志 `.runtime/g10-fx-split-core-final.log`。
- 身份加密存储同币冻结、现金后改、关库重开、备份恢复合同 **1/1**；跨币新黄金、后来的FX报价不改冻结结果及关库重开 **1/1**；相邻跨币转账费税 **1/1**。日志 `g10-fx-split-storage-same-currency.log`、`g10-fx-split-storage-cross-currency.log`、`g10-fx-split-storage-adjacent.log`。广域 SQLCipher 测试未重跑。
- 前台只读来源合同 **7/7**，新拆分拒绝错冻结 ID、版本及报告币；正常展示80/110和缺证明 Unknown 的视图合同通过，TypeScript/Vite通过。日志 `g10-fx-split-frontend.log`、`g10-fx-split-view.log`。
- 固定 `D:/CodexBuildCache/nanfeng-zhitou-target` debug `foundation-probe` 最终构建及普通配置 Rust check通过；日志 `g10-fx-split-probe-build-final.log`、`g10-fx-split-production-check-final.log`。最终 debug EXE SHA-256 `DAE2F619345C436F050C65D130E459CDE0E8475E4F8C3D093C71551D282780D0`。
- 隔离 Windows WebView2 正常合成账户→本人费用现金分类→冻结收益→精确 ID账户贡献读取原币变化 **−3 USD / FX0 USD**→正常关窗重登→同精确冻结复读，专项 **1/1**；日志 `g10-fx-split-native-final.log`。本原生链为同币，跨币逐键尚未验。

边界：账户层会计拆分，原币变化仍含价格、分红、费税和内部资金流，不能称证券价格/因果归因。交叉项归汇率变化是显式口径，旧“完整收益维度”未知保持不变；已有独立费税/分红子集不相加，也不再次加到盈亏。完整证券归因、真实账户来源、跨币原生、普通 Release和正式发布均未放行，G10/G01–G24未完成。

普通 Release 磁盘 SHA-256仍 `D203284F4AC50D2DD5555E307233E9C29A0113530A3258CFFE515E988853AD6A`，本轮未重建/启动/覆盖；验收结束无同名 GUI 进程。未碰真实账户、主设备、凭据或外部发布；保留同 checkout所有既有 WIP。回滚新增 core模块、ContributionReport可选只读字段、storage派生读取与前台显示/定向测试即可，无数据迁移或历史重写。
