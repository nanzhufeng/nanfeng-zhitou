# V02 继受证券目标 Listing 成交与比例动作时序验证（2026-09-13）

## 本增量的结论

已确认交付的继受目标 Listing 现在可以按严格时间线重放目标成交与后续比例公司行为。当前覆盖的动作仍限于拆股、反向拆股、股票股利和 ADR 比例变更；不生成任何合成买卖、现金、费用、税或收益事实。

黄金链路为：父仓 100 股以 99 的成本取得，经 3:2 纯换股并确认交付为目标 150 股/成本 9,900；目标卖出 60 股@80（费、税各1）后为90股/5,940/收益838；2:1 拆股后为180股/5,940；其后买入30股@69，最终为210股/成本8,010/平均成本38.1428571428571429/已实现收益838。SQLCipher关闭重开后完全一致。

## 严格排序和失败关闭

- 每笔目标成交、每个比例动作均绑定同一目标 Listing ID/版本、账户、目录、币种和知识截止；交付来源仍须可重放。
- 比例动作必须严格晚于所有来源继受交付；比例动作之间不得同毫秒。每笔目标成交也必须严格晚于首个交付，且同一混合时间线中不接受两笔成交同毫秒。
- 目标成交与比例动作同毫秒，或成交开始于动作前而交收不晚于动作时点（即未结算跨动作），均明确拒绝。来源交付同样保留同毫秒/未结算跨越拒绝。
- 每次比例变化只缩放当时已经结算的目标数量，账面成本不变；若缩放出零股则拒绝。动作之后的成交按动作后的真实单位处理。
- 所有持仓不足卖出、重复效果 ID/时点、非整数/零/负/等比比例、无效成交、现金/混合对价、跨币、碎股和配股生命周期继续 fail closed。

## 保存与读取

比例动作仍须由 Human 以精确交付指纹和精确公司行为观察保存，自动化 actor 被拒绝。不可变 `successor_position_effects` 事实会在写入及读取时重新核对动作类别、时点、比例和来源。金融库迁移 v46/v47 已安装动作事实及缓存表；并非只在测试夹具可用。

## 验证证据

| 检查 | 结果 | 日志 |
|---|---:|---|
| Core 公司行为/交付/成交/动作时序合同 | 26/26 | `.runtime/validation/v02-successor-position-trade-effect-core-full-final.log` |
| SQLCipher 保存、交织重放及关闭重开合同 | 15/15 | `.runtime/validation/v02-successor-position-trade-effect-storage-full-final.log` |
| Core Clippy | 退出0；新增范围无提示 | `.runtime/validation/v02-successor-position-trade-effect-core-clippy.log` |
| Storage Clippy | 退出0；新增范围无提示 | `.runtime/validation/v02-successor-position-trade-effect-storage-clippy.log` |
| Windows debug/no-bundle 构建 | 退出0 | `.runtime/validation/v02-successor-position-trade-effect-windows-build-final.log` |

构建产物 `target/debug/nanfeng-zhitou.exe` 为57,154,560字节，SHA-256：`5F6061D99229224EC36C18090533D88E2F15D33E50AFB824B82BCD01F7F8C057`。仅构建，未启动；构建后应用进程为0，1420/5173监听端口为0。既有 OpenSSL PDB 链接提示和前端单包体积提示不影响构建成功。

## 保留的范围

这不是所有后续公司行为的放行：现金或混合并购、碎股处置、跨币成本/税、配股行权/放弃/出售、多继受证券的复杂交错、真实资料对账和实际 GUI 均未验证。V02 整体仍未放行。
