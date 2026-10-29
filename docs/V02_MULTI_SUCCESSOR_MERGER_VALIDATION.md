# V02 多继受纯换股并购：限定本地验证记录

日期：2026-09-13

## 本次闭环

同一账户、同一币种的纯换股并购现在可在一个不可变应用内冻结多个继受证券。母仓 100 股、成本 10,010 的验证链按 3:2 和 1:2 分别得到：

- 继受 Listing 19,996：150 股、成本 8,008；
- 继受 Listing 19,995：50 股、成本 2,002；
- 母仓：0 股、成本 0。

每一项继受仓位都必须由 Human 以它自己的 entitlement 指纹独立交付。交付只标记该项已入账；不创建或改写现金、成交、卖出、收益、税费或外汇事实。

## 收窄与拒绝规则

- 只接受同币种、无现金、无零股替代、无预扣/应收/付款日的纯换股；不把汇率默认为 1，也不创建外汇事实。
- 每项数量必须由冻结比例精确得到正整数；每项成本必须为正且精确；所有继受成本之和必须恰好等于母仓成本。
- 继受 Instrument/Listing 不得重复，旧单继受字段、现金字段和多继受字段不得混用。
- SQLCipher 重放逐项复核目标 Instrument、Listing/版本、币种、有效期和知识截止；任一身份或根事实被修订/冲正时，读取和审计继续 fail closed。

## 验证证据

| 层级 | 命令/证据 | 结果 |
| --- | --- | --- |
| 红灯 | `v02-multi-successor-merger-core-red-1.log` | 旧验证器不生成候选，目标合同如预期失败。 |
| Core | `v02-multi-successor-merger-core-green-1.log`、`...-core-action-full-1.log` | 新增目标 1/1；公司行为合同 35/35。 |
| SQLCipher Storage | `...-storage-targeted-1.log`、`...-storage-action-full-1.log` | 新增关闭重开目标 1/1；存储公司行为合同 24/24。 |
| Clippy | `...-clippy-1.log` | 退出 0；仅既有 Core/Storage 警告。 |
| Windows 构建 | `...-app-build-1.log` | `debug/no-bundle` 构建退出 0。 |

构建产物为 `D:\CodexBuildCache\nanfeng-zhitou-target\debug\nanfeng-zhitou.exe`，12,575,744 字节，SHA-256：`834C86F167B7C63CF8612AB91BAB0C63485ED8D0ED9B81F4F2D8085C86D5E20F`。按用户要求只构建、未启动；构建后 `nanfeng-zhitou`、`cargo`、`rustc` 进程以及 1420/5173 监听端口均为 0。

## 明确未放行范围

跨币、现金/混合对价、碎股、税务辖区与预扣、真实公司行为来源、真实到账、GUI 操作及真实数据均不在本次闭环内。V02 不因本记录整体放行。
