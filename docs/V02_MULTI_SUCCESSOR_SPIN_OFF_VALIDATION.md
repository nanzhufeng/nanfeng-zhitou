# V02 多继受 Spin-off 原子冻结验证

日期：2026-09-13。对应总控方案 MC-02、MC-04、MC-12、MC-13 与 ADR-113。

## 已交付的本地闭环

- 同一 `SpinOff` 可冻结有序、多项继受证券条款；新格式不允许与旧单继受、现金、碎股现金替代或比例字段混用。旧单继受 JSON 继续省略空的新字段并保持重放路径。
- 每项继受权益冻结 Instrument、Listing/版本、正整数数量和精确成本比例；重复 Instrument 或 Listing、数量/比例无效、成本不精确、总分配不为正或吞没母仓成本均拒绝。
- 合成黄金值：母仓 100 股、成本 10,010，一次 Spin-off 生成 25 股/成本 2,002 与 50 股/成本 3,003，母仓保留成本 5,005。后续既有母仓卖出重放为 60 股/成本 3,003。
- 两项继受权益都锚定同一不可变应用，却分别以自身精确 fingerprint 由 Human 交付；只有各自交付事实可使其 `position_booked=true`。不生成或改写现金、成交、卖出、收益或成本根。
- SQLCipher 写入逐项核对目标 Listing 属于冻结 Instrument、同币种、有效期和知识截止；两个目标 Listing 可独立读取精确持仓。缓存刷新后审计与关闭重开一致。

## 验证证据

| 层级 | 证据 |
| --- | --- |
| Core 红灯 | `.runtime/validation/v02-multi-successor-core-red-1.log`：缺少多继受条款、分配及提案字段，按预期编译失败。 |
| Core 合同 | `.runtime/validation/v02-multi-successor-core-green-1.log`：目标合同 1/1；`.runtime/validation/v02-multi-successor-core-action-full-1.log`：34/34。 |
| SQLCipher 存储 | `.runtime/validation/v02-multi-successor-storage-targeted-2.log`：目标合同 1/1；`.runtime/validation/v02-multi-successor-storage-action-full-2.log`：23/23。 |
| 静态检查 | `.runtime/validation/v02-multi-successor-clippy-2.log` 退出 0；仅项目既有 Core 9、Storage 41 项警告，本增量无新增警告。 |
| Windows 构建 | `.runtime/validation/v02-multi-successor-app-build-1.log` 成功。`D:\CodexBuildCache\nanfeng-zhitou-target\debug\nanfeng-zhitou.exe`：12,575,744 字节，SHA-256 `77FC3E21C0551A63F87D3CF8B6C03901C24DB89BD6789FEA665A621851F734E2`。 |

软件未启动；未触及真实账户、资料、设备或发布。构建后 `cargo`、`rustc`、`nanfeng-zhitou` 进程及 1420/5173 监听端口均为 0。

## 未覆盖边界

本增量不放开现金或混合对价、碎股、跨币、税务、自动交付、真实来源或 GUI。多继受换股并购尚未实现；V02 仍不整体放行。
