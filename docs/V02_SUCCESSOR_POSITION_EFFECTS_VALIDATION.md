# V02 继受证券目标 Listing 后续比例公司行为验证（2026-09-13）

## 本增量的结论

已确认交付的 Spin-off 或纯换股并购继受仓位，现在能在目标 Listing 上安全重放一笔后续的精确比例公司行为：拆股、反向拆股、股票股利或 ADR 比例变更。它只改变已结算数量和平均成本，不改变总账面成本，不伪造买入、卖出、现金、费用、税或已实现盈亏。

这是本增量完成时刻意收窄的本地、非 GUI 闭环：当时只接受“已确认交付 + 一笔或多笔比例动作、没有目标 Listing 成交”的序列。后续增量已把严格成交/动作时序接入，见 [成交与比例动作严格时序](V02_SUCCESSOR_POSITION_TRADE_EFFECT_TIMELINE_VALIDATION.md)；其余不支持范围仍不得扩大解释。

## 事实与门禁

- `SuccessorPositionEffect` 冻结动作 ID、生效时点、正整数分子/分母；不接受零、负数、等比或重复动作/时点。
- `ApplySuccessorPositionEffect` 必须由 Human 保存，绑定目标 Listing ID/版本、精确已交付指纹和原始公司行为观察 ID；自动化 actor 拒绝。
- 存储写入口重新重放继受交付，并核对交付指纹；动作观察必须属于同一目标 Listing/版本，生效时点及比例必须完全一致，且类别限于 `Split`、`ReverseSplit`、`StockDividend` 或 `AdrRatio`。
- 效果必须严格晚于首个来源继受动作，且不晚于查询业务时点；查询会重新验证冻结来源，不能以缓存或旧交付状态越过事实变化。
- `successor_position_effects` 是哈希存储的不可变事实表，禁止更新、删除和替换。金融库迁移 v46 安装动作事实，v47 安装投影缓存，因此不再只存在于测试夹具。

## 黄金行为与失败关闭

父仓 100 股、成本 10,010 经 3:2 纯换股并购并确认交付后，目标 Listing 初始为 150 股、成本 10,010。其后 2:1 目标拆股重放为：

| 项目 | 结果 |
|---|---:|
| 已结算数量 | 300 |
| 账面成本 | 10,010 |
| 平均成本 | 33.3666666666666667 |
| 合成成交 / 现金 / 已实现盈亏 | 0 / 0 / 0 |

同一请求若混入目标 Listing 买入成交，重放拒绝；错 actor、错动作来源、比例不一致、未确认交付或动作时点非法同样拒绝。SQLCipher 关闭重开后读取结果与保存前一致。

## 验证证据

| 检查 | 结果 | 日志 |
|---|---:|---|
| 核心公司行为合同 | 25/25 | `.runtime/validation/v02-successor-position-effect-core-full-final.log` |
| SQLCipher 动作/交付/关闭重开合同 | 15/15 | `.runtime/validation/v02-successor-position-effect-storage-full-final.log` |
| 真实身份金融库迁移路径 | 1/1 | `.runtime/validation/v02-successor-position-effects-financial-migration.log` |
| Core Clippy | 退出 0；新增范围无提示 | `.runtime/validation/v02-successor-position-effect-core-clippy-clean.log` |
| Storage Clippy | 退出 0；新增范围无提示 | `.runtime/validation/v02-successor-position-effect-storage-clippy-clean.log` |
| Windows debug/no-bundle 构建 | 退出 0 | `.runtime/validation/v02-successor-position-effects-windows-build-final.log` |

构建产物为 `target/debug/nanfeng-zhitou.exe`，57,154,560 字节，SHA-256：`EC789C9FCBAAFD3F88ADABF43278A3594C736B7DE3DA9F7AC77C7726ACC966CD`。仅构建，未运行；构建后 `nanfeng-zhitou` 进程为 0，1420/5173 监听端口为 0。构建仍有既有 OpenSSL PDB 链接提示及前端单包体积提示，均未导致失败。

## 明确保留的缺口

- 目标 Listing 成交与后续比例动作的时间线交织、同毫秒优先级、未结算跨动作和动作后的成交冲销/费税/收益尚未实现；当前统一 fail closed。
- 现金或混合并购、碎股、跨币成本/税务、配股行权/放弃/出售、多继受证券和真实资料对账仍不在本增量。
- 未启动应用，未做 GUI 点击或真实数据/设备/发布验证；这些均不是本地合同的替代证据。
