# V07 价格与估值情景比较：限定本地验证

日期：2026-09-12。决策正文为 ADR-104；对应 MC-06/12/13 和 Bible 13 固定输出。状态：core、身份读取和 Windows 合成路径已通过，不表示 V07 整体放行。

## 行为与边界

在既有机会报告卡片展示观察价格／时点、Bear/Base/Bull 每股价值、逐情景安全边际与价格变化，以及 Base 安全边际、至 Bull 上涨空间、至 Bear 潜在回撤。计算只由 core 执行，保留精确有理数，百分比显示精度为 6 位。

价格 50 USD、已发布情景 40/60/80 的独立合成期望：Base 安全边际 `16.666667%`（精确 `1/6`），Bull 上涨空间 `60%`，Bear 回撤 `20%`；Bear 价格变化 `-20%`，负号不能裁掉。缺价格或证据、错币、过期、版本待审阅、算术容量不足均显式不可用。其他门禁不因比较可计算而放行。

公共 Evidence 引用仅核对身份和完整性，价格仍由人工提供，不证明真实行情正确。该对照不是发生概率、总收益或买卖建议。不改变历史估值／观察／冻结报告的格式和指纹算法，不新增 Schema、金融写入或常驻导航。

## 已核对证据

- core 新 `valuation_price_comparison_contract`：6 passed；相邻 `valuation_contract`：11 passed。覆盖字面期望、负号／裁零、来源／版本门禁、容量、正负中点一次舍入和跨时点报告绑定。
- storage `identity_valuation_publication_observation_tokens_and_recovery`：1 passed；同一 as-of 下身份读取与加密恢复比较一致。
- Native 全包：44 passed，0 failed。`--bin` 只运行零个测试，未将其计入通过数。测试期存在 SQLCipher `VirtualLock LastError=1453` 警告，不能据此声称操作系统内存锁定成功。
- TypeScript 检查及 `scripts/app.ps1 build` 已通过。该脚本产物是 debug、no-bundle、foundation-probe EXE，不是正式安装包或 Release。
- `output/playwright/v07-price-comparison-20260912/run.cjs` 使用全新隔离根、隐藏控制台的子进程和同一当前 EXE；真实 DOM 保存合成 PE 发布、缺来源观察和有来源观察，核对表格与门禁，重启读取，再加密备份恢复只读读取。`result.json` 为 `passed: true`；Native／服务 stderr 均为 0，只有既有密码表单浏览器提示。

报告指纹包含查询时点：每次比较绑定同次报告；跨时点只要求冻结估值／价格来源／数值一致，不能要求动态报告指纹相同。首轮验收因此纠正了一项错误的测试假设，没有修改生产指纹算法。

## 未覆盖

## 2026-09-14 机会价格证据回看链

前端只读回看新增第二道一致性约束：机会报告的 `request.observation_id` 和 scope、报告/观察的冻结估值 ID+指纹、比较的观察 ID/估值 ID+指纹/价格证据 ID+指纹/报告指纹必须精确一致；同 ID 证据还必须链接同范围的既有 `original_report_id`。任一缺失、错属或不一致不显示证据正文、原报告或比较，不以当前行情、其他证据或其他报告根补写。

领域层仍是 `EvidenceAnchor` 不透明指纹的唯一校验者：`valuation_view` 在返回前由既有已验证研究快照和估值报告规则完成校验；前端只保留该指纹并核验可观察的跨对象关系，未另造不兼容的哈希模型。SSR 合同覆盖有效全链、错请求/估值锚点、缺证据、缺原报告根和比较证据指纹错配；未启动 GUI、未联网或写入任何金融事实。

定向 SSR 合同、TypeScript 检查和 Vite 生产构建已通过；Vite 仅报告既有单包大于 500 kB。按 UTF-8 PowerShell 包装器和 `CARGO_BUILD_JOBS=1` 的未签名 NSIS 构建明确退出 `0`；Setup 为 9,764,941 bytes、`NotSigned`。包装器与退出码标记均已清理；未运行或安装产物。

真实财报或行情核验、分红费税／总收益、概率、完整仓位集成、Android、跨设备及正式发行均不在本证据范围。桌面仅复用现有白卡与账本表格样式；未宣称全产品或多皮肤视觉验收。
