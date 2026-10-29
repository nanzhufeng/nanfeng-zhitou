# V01 全球主要市场时区选项

## 完成边界

证券映射确认表单现在提供 19 个明确的 IANA 时区：UTC、纽约、芝加哥、多伦多、墨西哥城、圣保罗、伦敦、巴黎、苏黎世、约翰内斯堡、迪拜、印度、上海、香港、新加坡、东京、首尔、悉尼和奥克兰。

- 表单默认保持未选择，使用者必须根据来源人工确认；选项只携带中文标签和 IANA 时区，不绑定或推断 MIC、证券代码或交易所。
- 后端继续以通用 IANA 校验为权威；代表性离线合同在同一 UTC 时点核对 19 个时区的本地日期和偏移，覆盖美洲前一日、夏令时以及印度半小时偏移。
- 19 个时区逐个作为证券身份事实写入加密数据库，关闭并用原密钥重开后按原字符串读回；未知 IANA 时区仍在持久化前拒绝。
- 交互仍位于现有证券映射折叠表单内，没有新增导航或常驻按键；功能审阅明确记录“人工确认、不按 MIC 猜测”。

## 验证证据

- `v01-global-timezones-core.log`：core 离线时区矩阵 1 passed、0 failed。
- `v01-global-timezones-storage.log`：storage 定向合同 1 passed、0 failed；完成 19 项加密保存、关闭、重开与逐值核对。
- `v01-global-timezones-ui-contracts.log`：选项合同与 React 服务端呈现合同各 1 passed；共 19 个唯一选项、空白初始值、无 MIC 自动映射属性。
- `v01-global-timezones-check.log`：TypeScript `tsc --noEmit` 退出 0。
- `v01-global-timezones-build.log`：Vite 与 Windows debug/no-bundle 构建退出 0；EXE SHA-256 为 `8a128f77283c2049baaa432443da74983382a8822482dea08aabb359031646e1`。
- 构建后仓库相关 `nanfeng-zhitou`、Cargo、Rustc、Node 进程为 0；验收端口 9467/17365 监听为 0。

本增量没有联网访问交易所，也没有声称 MIC 到时区存在自动权威映射。交易所身份、假日日历、历史规则来源与真实行情仍需权威资料，因此 V01 仍是“部分，未放行”。
