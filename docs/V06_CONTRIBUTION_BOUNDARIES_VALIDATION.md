# V06 冻结收益账户金额贡献维度边界验证（2026-09-14）

对应 MC-04/06/12/13、ADR-103/111/135。此增量只扩展既有精确收益冻结 ID 的只读贡献响应；不创建或修改收益冻结、复盘、账本、现金、成交、费税或 FX 事实。

## 领域边界

唯一计算所有者为 `core::contribution_attribution`。账户金额贡献继续是：

```text
期末冻结报告币值 - 期初冻结报告币值 - 区间内已归属外部资金流
```

v2 `frozen-money-contribution-v2-boundaries` 只在完整冻结收益上输出同一冻结中外部资金流的精确总额。已实现、未实现、价格、分红、费用、税费和汇率在该输入没有逐维、可加总、可重放来源，均返回无金额的 `frozen_return_dimension_not_preserved`。这不是证券、行业、因子、基准或决定因果归因。

身份范围收益若未形成 `money_pnl`，即使持有期初、期末或部分资金流，`portfolio_return_contribution` 也将整份金额输出清空为 `NotAvailable`，并标为 `frozen_return_not_certified`；不会把当前数据或部分冻结资料重算为认证结果。旧前端响应若无 `details`，同样显示分类边界未知而不补零。

## 红绿与回归证据

1. 先增加 v2 维度契约，核心在缺版本常量、明细枚举和响应字段时编译失败；实现后执行：

   ```powershell
   $env:CARGO_BUILD_JOBS='1'; $env:RUST_TEST_THREADS='1'
   cargo test -p nanfeng-core --test contribution_attribution_contract --offline
   ```

   结果：**5 passed, 0 failed**。覆盖精确外部资金流、七项不保留维度未知、来源缺失/错位、重复资金流和 owner 使整份结果不可用。

2. 身份范围收益合同先冻结一条 `money_pnl=None` 的已审阅收益；旧实现读取后错误返回 `Certified`，作为红灯。修复后执行：

   ```powershell
   $env:CARGO_BUILD_JOBS='1'; $env:RUST_TEST_THREADS='1'
   cargo test -p nanfeng-storage --test identity_workspace_contract identity_scoped_returns_user_boundary_freeze_and_recovery --offline
   ```

   结果：**1 passed, 0 failed**。认证夹具的金额贡献为 31、外部资金流为 100；未认证冻结所有金额为未知；关闭重开与加密恢复均返回相同响应。链接仅出现既有 OpenSSL `LNK4099` 缺 PDB 警告。

3. 前端公共读取/SSR 合同：

   ```powershell
   pnpm --filter @nanfeng/desktop-mobile run test:contribution-read
   pnpm --filter @nanfeng/desktop-mobile run check
   pnpm --filter @nanfeng/desktop-mobile run build
   ```

   结果：读取合同 **6 passed**，SSR 断言外部资金流为精确 `10 USD`、七项维度显示“未知”且不显示 `已实现：0`；TypeScript 与 Vite production build 通过。Vite 仍有既有单包大于 500 kB 警告。

## 交付边界

未签名 NSIS 由 UTF-8 PowerShell 包装器以 `CARGO_BUILD_JOBS=1`、`--bundles nsis --no-sign --features foundation-probe` 生成，退出 **0**。产物为 `target/release/bundle/nsis/南枫智投_0.1.0_x64-setup.exe`，9,778,572 bytes，修改时间 `2026-09-14T23:16:25.4338976+08:00`，Authenticode 为 `NotSigned`。未启动、安装、签名或发布该文件；没有真实资料、账户、网络、设备或 GUI 验收。本轮专用临时目录仅含经核验的 `exit-code.txt`、`stdout.log`、`stderr.log`，已逐个精确删除，空目录也已删除。

后续若要做逐证券／行业／因子／决策或已实现／未实现／价格／分红／费税／FX 的金额归因，必须先定义并冻结各维度的唯一领域事实、时点、报告币换算和可回放证明；本增量不授权或伪造该能力。
