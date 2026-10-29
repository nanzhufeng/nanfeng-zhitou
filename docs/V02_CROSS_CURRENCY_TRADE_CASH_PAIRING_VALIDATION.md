# V02 跨币成交现金配对验证（非 GUI）

日期：2026-09-13

## 结论

已在既有“成交现金影响 ↔ 已有现金根事实”的追加式配对上完成严格跨币路径。成交、费用和税金先在成交币种合并为一个精确金额，再使用已确认、可追溯且不晚于预览知识时点的外汇资料换算到账户现金币种；只允许明确的直接路径或用户明确选择的 2–3 段路径。配对不创建、修改、冲正成交、现金或 FX 事实。

该增量已通过核心、SQLCipher 存储、Ledger 工作流、本人身份/备份恢复、Native 路由、前端合同、Clippy 和 Windows 无界面构建。真实账户、券商/银行/FX 接口和实际页面点击未验证，因此不等于 V02 整体放行。

## 契约与边界

- 同币成交沿用既有 `Pair`，保持兼容；跨币成交必须使用 `PairFx`，普通配对不能绕过 FX 证明。
- 路径必须有 2–4 个不重复 ISO 币种；首币种是成交币种，末币种是账户现金币种。
- 2 币种只查直接已确认汇率；3–4 币种只按明确顺序逐段换算。不反推逆向汇率，不搜索替代路径，不接受手工输入汇率。
- 汇率观察、市场日期上下文、来源 ID、路径、最大资料年龄和绑定记录时点全部进入不可变证明。晚于绑定知识时点的修订不会改写已冻结结果。
- FX 缺失、过期、未确认、上下文不匹配或路径不完整时报告不可用，不能保存为精确配对。
- 金额或交收时点不一致继续进入人工复核；系统不借机生成所谓“纠错现金”。
- 预览冻结成交、现金、绑定和 FX 输入。任一相关事实变化都会使一次性确认令牌失效，必须重新预览。
- SQL 表结构不扩张：`PairFx` 仍以现有追加式配对事件保存，旧事件可原样读取；UPDATE、DELETE、REPLACE 仍受不可变触发器阻断。

## 独立验证证据

- 核心合同：4 passed，覆盖同币兼容、费用税金、直接 EUR→USD、显式 EUR→GBP→USD、多段精确值、来源冻结和晚到修订隔离。日志：`.runtime/validation/v02-cross-currency-trade-cash-core-green-final.log`。
- 核心全量：通过。日志：`.runtime/validation/v02-cross-currency-trade-cash-core-full.log`。
- 加密存储定向：2 passed；关闭重开后来源、路径和换算金额完全相同，现金事实数量不变。日志：`.runtime/validation/v02-cross-currency-trade-cash-storage-green-2.log`。
- Ledger 工作流定向：1 passed；覆盖普通配对拒绝、FX 预览、预览后 FX 变化导致令牌过期、刷新确认、幂等重试和重开读取。日志：`.runtime/validation/v02-cross-currency-trade-cash-workflow-final.log`。
- 存储库级：15 passed，包含 65,539 条压力边界。日志：`.runtime/validation/v02-cross-currency-trade-cash-storage-lib-full.log`。
- 负债/身份恢复回归：3 passed。日志：`.runtime/validation/v02-cross-currency-trade-cash-identity-recovery-regression-1.log`。
- 本人身份全量：44 passed。日志：`.runtime/validation/v02-cross-currency-trade-cash-storage-identity-full.log`。
- Native 定向路由：1 passed；默认栈经窄路由到达 Ledger 并完成锁清理。日志：`.runtime/validation/v02-cross-currency-trade-cash-native-route-final.log`。
- Native 全量：49 passed。日志：`.runtime/validation/v02-cross-currency-trade-cash-native-full.log`。
- 前端类型检查与两个合同：全部通过。日志：`.runtime/validation/v02-cross-currency-trade-cash-frontend-check-2.log`、`.runtime/validation/v02-cross-currency-trade-cash-frontend-contracts-1.log`。
- Core、Storage、Native Clippy 均退出 0；保留仓库既有非阻断告警。日志：`.runtime/validation/v02-cross-currency-trade-cash-core-clippy.log`、`.runtime/validation/v02-cross-currency-trade-cash-storage-clippy.log`、`.runtime/validation/v02-cross-currency-trade-cash-native-clippy.log`。
- Windows debug/no-bundle 构建退出 0：`target/debug/nanfeng-zhitou.exe`，57,149,440 字节，SHA-256 `FA53E30108B64726B54AA67E6F44765D978D245FF3A724F5ABCA8B841E76A215`。日志：`.runtime/validation/v02-cross-currency-trade-cash-windows-build.log`；产物摘要：`.runtime/validation/v02-cross-currency-trade-cash-build-artifact.json`。
- 构建后 `nanfeng-zhitou` 进程 0，1420/5173 端口 0；按用户要求没有启动软件，也没有进行 GUI 点击。

## 未覆盖与下一步

- 未连接真实券商、银行、账户或外汇来源；没有真实数据写入、网络请求、Android/设备测试或发布。
- 未执行实际 Windows 页面点击；这是用户明确要求的运行边界，不是构建阻塞。
- 配股、分拆、并购等多工具公司行为仍缺。
- “自动现金纠错”继续保持未实现：当前安全契约只报告差异并要求人审，不凭推算写入现金事实。

因此 V02 仍为“部分，未放行”。下一步继续 MC-12 的下一项可本地验证缺口。
