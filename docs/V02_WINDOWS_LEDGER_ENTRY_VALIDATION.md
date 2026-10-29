# Windows 隔离账本可见入口验收

日期：2026-09-09。对应 MC-03/04/09/12/13、V00 本地解锁与 V02 账本。范围：一个可运行的本地工程闭环，不放行完整 V02、正式身份或 Personal Stable。

## 用户结果与边界

Windows foundation-probe 构建默认展示本地隔离账本。用户可以解锁或创建独立 SQLCipher 库，创建/选择 USD 账户，明确期初金额、时点及来源，录入现金变化或 SYN 虚构证券买卖，查看程序计算的预览，再勾选确认写入。已确认的现金、持仓、成本、费税和来源可读取，关闭进程后仍可重建。

工程范围始终显示在页面上：USD、SYN 虚构证券、人工来源。当前 Windows 用户的系统密钥只能证明本地解锁能力；工程 owner 是库内命名空间，不是认证 principal。没有生成 AuthenticatedSession，没有假适配器、邀请激活、邮箱/密码验证或正式登录。正式邀请链仍见 V00_IDENTITY_PROPOSAL.md。

固定数据根为 `%LOCALAPPDATA%/com.nanzhufeng.zhitou.poc/isolated-ledger-v1`。Rust 从应用路径解析该目录；IPC 不接受路径、owner、catalog 或凭据。现有目录缺密钥、损坏或被另一进程占用时拒绝，`create=true` 也不会覆盖。旧 `foundation-managed-v1` 库及其 catalog 不参与本入口。

## 所有权与数据流

| 概念 | 唯一所有者 / 入口 | 本轮行为 |
|---|---|---|
| 解锁与进程互斥 | storage::ManagedVault / WindowsKeyStore | 整个工程会话持有加密连接和 File::try_lock 独占租约；关闭后释放 |
| 工程会话与预览确认 | storage::engineering_ledger::Ledger | owner 从已解密库加载；单一内存预览；核验 token 和来源基线；确认回执持久恢复 |
| 账户与币种生命周期 | core::accounts / storage::accounts | 使用核心 Draft→Active 规则；账户与明确期初在同一事务写入 |
| 现金事实 | core::events / storage::events | 复用不可变 journal 与命令幂等；显式业务时点和同刻顺序，不推测顺序 |
| 买卖事实与证券身份 | core/storage::trade_executions、securities | 固定明确标注的虚构目录；执行事实与人工来源同事务提交 |
| 读取模型 | core::local_ledger_view | 复用 project_cash、amounts_at、project_at；页面不计算金额或直接 SQL |
| 平台与页面 | ledger_action / Ledger.tsx | 可见输入、错误、取消、勾选确认、锁定和回执查询；金额以字符串跨 IPC |

独立工程 catalog 依次复用 events、accounts、securities、trade_executions 四个 schema 片段，再安装工程元数据。没有把此编号序列追加到旧壳层或既有完整现金恢复 catalog。工程期初只是适配到 core::OpeningCash 的人工明确输入，不是另一个计算余额或校准结果；本 catalog 不安装另一套期初/校准事实，不与正式库合并。未来正式期初、校准或导入接入必须重新评审迁移，不能沿用工程库为正式资料。

原币计算现金 = 期初及现金事实重放余额 + 截止时点已到交收日的交易派生影响。交易影响不写成现金事件，以免双记；总和使用 checked_sum_exact，避免抵消项造成顺序相关的中间溢出。移动平均成本和持仓完全复用 core。这里不证明券商实际可用现金，不进行估值、FX、自动撮合、自动对账或交易建议。

## 失败、取消与恢复

- 新建账户与事件都先预览；取消或进程关闭会丢弃未确认预览，不写入金融事实。
- 未匹配的 token 不会吞掉另一个有效预览。重复确认通过账户/现金命令/交易的持久 ID 查到原结果，不生成新事实。
- ManagedVault 的整个生命周期独占锁阻止第二进程介入基线检查和正式写入之间；Tauri Mutex 仅负责本进程串行化。
- 人工点击确认后，先在加密库保存最小确认意图 token，再执行金融事务。若事务前中断，回执显示未提交；若提交后响应丢失，回执显示已提交，并读取原账本。两种状态都不自动重新写账。
- 重开页面提供“读取上次确认回执”，不依赖 React 内存、localStorage 或前端自行生成的 owner。提交中的页面显示“确认结果待核对”，防止把未知结果标成未写入。
- 期初/事件时间错误、来源空缺、金额无效、同刻顺序冲突和超量卖出均拒绝并显示错误。锁定清除页面账本和当前预览，随后 IPC 访问拒绝。

## 已执行验证

### 领域与存储

`engineering_ledger_contract`：6 条行为契约及 1 个子进程测试入口全部通过，无忽略项。覆盖：

1. 账户与现金取消无写入；`9007199254740993.12345678 + 0.00000001` 精确保真；错误 token、重复确认和重开仍只有一条事实。
2. 期初 1000、现金 +100.25、买入 2×12.5、费 0.1、税 0.05：现金 1075.1，成本 25.15。再卖出 1×20、费 0.2：现金 1094.9，余量 1，余成本 12.575，已实现盈亏 7.225；重开完整读回一致。
3. 未来交收：截止前现金不扣，数量在未交收列；到交收日才体现现金影响，现金 journal 没有重复交易分录。
4. 大额抵消：期初 `79228162514264337593543950330`，交收顺序使 +10 先于 -10，最终值保持原数，不因中间越界而拒绝。
5. 缺失随机测试凭据时不能重新初始化已有库；原密钥恢复读取；额外 owner 字段及未知账户拒绝。
6. 第二独立进程打开被拒绝；确认提交后直接退出码 83、不返回业务响应，另一个新进程按原回执重建 12.5，仅一条现金记录。

测试中的文件凭据仅为临时随机样本。原生 UI 验收使用真实 WindowsKeyStore 解锁独立工程库，不把上述测试凭据视作登录证明。

### Windows 原生可见链路

实际运行 `D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`，通过本机 WebView2 的 CDP 驱动真实页面 `http://tauri.localhost/`。没有 mock Tauri 命令或用浏览器数据库替代 SQLCipher。

最终程序实际完成：解锁 → 新账户预览取消 → 建账户确认 → 现金预览取消 → 现金确认 → SYN 买入确认 → 超量卖出错误 → 合法卖出确认 → 现金 +2.5 确认。最后一步在真实 IPC 响应成功后截住 fetch 返回，使 React 未收到结果；随后停止该验收进程并启动新进程，在 UI 读取上次确认回执。

重开后最终验收账户现金 **1097.4 USD**、现金事实余额 **1102.75 USD**、持仓 **1**、成本 **12.575 USD**、已实现盈亏 **7.225 USD**，金融记录 **4 条**。再次读取同一回执不增加记录。切换账户选择后重新读取一致；锁定后页面账本消失，直接 IPC 读取也拒绝。

页面非空、标题/URL 正确、无框架错误层、捕获的 console/pageerror 为零。查看预览与重开截图：灰白页面、纯白卡片、明确来源/金额、可见确认门槛，无内容重叠。原生内容宽度 960；同一 WebView2 模拟 620×800 时页面无横向溢出，持仓表在自身容器内滚动。没有声称所有 DPI、辅助技术或正式用户长期使用均已验收。

本机证据位于 `.runtime/validation/windows-ledger/`：`ui-check.cjs`、`first-result.json`、`reopen-result.json`、只读封存的 `final-receipt.json`、`preview.png`、`reopened.png` 和原生进程日志。第一次尝试修改只读 invoke 属性未能注入丢失，未计为通过；最终改为截住真实 fetch 响应并重跑完整链路。早期独立验收账户保留，最终核验针对“Windows 最终闭环验收”。

### 构建与静态检查

- `pnpm --dir apps/desktop-mobile build`：TypeScript 与 Vite 通过。
- `scripts/cargo.ps1 build -p nanfeng-zhitou --features 'foundation-probe,tauri/custom-protocol' --offline`：通过。仅有 MSVC 创建 import library 的 linker_messages 提示。
- 复用 D 盘唯一构建缓存。首次构建发现迁移前 Tauri 权限 metadata 指向旧 C 盘；备份两份对应 fingerprint 后重新生成解决，没有放宽权限或修改依赖源码。
- 最终 EXE SHA-256：`dd9dc309f12f61e4580696358d013843c67e036fea59fab8880a0b5623fa4e2a`。
- core/storage/Windows app 的 Clippy（含 tests、`RUSTFLAGS=-D warnings`）通过；fmt 与 git diff --check 通过。原始 Bible 53 个文件 SHA-256 与 IMPORT_MANIFEST 全部一致。
- 全局 context_gate 无法运行：缺少 `C:/Users/Administrator/.codex/bin/codex_thread_token_audit.py`。保留此工具缺失事实，没有改写全局工具或假报通过。

## 未覆盖与下一步

没有正式登录/邀请/远端撤销、真实账户、真实证券目录、文件导入、校准/对账、冲销编辑、公司行为、估值收益、备份 UI、Android、网络/API、安装签名或外部发布。本轮仅贯通手工隔离账本的最小可见闭环；完整 V01/V02/V03 和 Personal Stable 均未放行。

下一增量应沿现有身份/导入领域合同，把真实来源文件的候选预览、人工确认、原币持仓和只读对账接到同一可见入口；正式身份链与工程库到正式库的迁移另行按 D-02 审查，不直接将工程 owner 升格为真实用户。
