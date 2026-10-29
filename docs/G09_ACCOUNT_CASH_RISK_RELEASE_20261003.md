# G09 账户现金风险合同与普通候选收据

2026-10-03；唯一编码者 `01a1000f-a9e3-7ae0-9d59-e7227e5c0eff`；MC-00/05/09/10/12/13。继承 [正常界面与认证 Native 检查点](G09_ACCOUNT_CASH_UI_CHECKPOINT_20261003.md)、[存储检查点](G09_ACCOUNT_CASH_CHECKPOINT_20261003.md) 和 [账户现金 ADR](ADR_G09_ACCOUNT_CASH_20261003.md)。**本轮现金有限工程链有新普通 Release 与隔离 guest 证据；G09、在途、本人真实业务 GUI 和完整 G01–G24 仍未完成。**

## 本轮实际验证

仅增加现金存储公开合同及轻量验证脚本，没有改变金融产品语义或现金记账路径。`crates/storage/tests/modules/fund_account_cash_contract.rs` 通过公开 Ledger/备份恢复 seam 使用隔离合成身份；SQL 篡改只发生于该测试自己的加密临时库，修改后恢复 append-only trigger，绝不触及正式根。

- `g09-account-cash-risk-third.log` exit0：现金合同 **6/6、零 ignored、4.39s**，编译12.13s，固定 D 盘缓存、jobs1、8MiB Rust 栈、testthreads1。已有完整合同与新增五项一起通过。`risk-first/second` 为夹具编译错误（使用私有 grant accessor；部分 move 后借用），修正夹具后编译通过，不能称产品断言红灯或产品修复。
- 同毫秒成交：零和非零成交 rowid 前缀均冻结旧 receipt/Preview；同毫秒后来成交不进入当时核对；当前独立比较准确变为990/-9.75及989/-10.75。实际提前 prepare 的未确认预览被新成交判 stale；重开后旧 receipt/当时 Preview 保真，当前保留两笔成交。
- 晚录早业务截止跨页：34条原记录按既有 effective/recorded/id 排序，晚录 cutoff201 正确进入旧游标后的早页；本轮35条完整合集不丢不重。本人独立现金事实晚录、effective205，当前比较仅影响相应业务截止；所有旧 receipt/frozen 不改。没有强加整页字节恒定，也没有改成第二套历史排序或账本。
- 分字段持久化伪造：分别只改 comparison 或 ledger_fingerprint，重算 preview ID、receipt自然键、payload与SHA；跨两次重开后 page/by-ID/backup 全拒绝，现金事件字节不变。既有组合篡改合同保留。
- 损坏加密包：密文末字节损坏、截断分别拒绝 prepare；已有目标 sentinel 保留，失败暂存清理，原包/来源receipt/现金事件字节不变。**这是包完整性拒绝证据，不是重新认证加密后的语义伪造包 restore 验证。**正常同Keys实际恢复、恢复只读与重开沿前检查点既有通过证据。

`g09-cash-risk-evidence.json` 单独绑定6项测试与本轮测试源码：22818 bytes，SHA256 `1FB18803969A195EC43CADBBA3994801DBDC4A272A2B40F4B1C217CBE00EB913`。不把生产源码清单冒成测试全树冻结。

## 当前普通 Windows Release 与隔离 guest

唯一 `scripts/app.ps1 -Mode release` exit0、2m07s。`g09-cash-source-before-build.json` 冻结734项生产源码/配置：全部本地crates src含market-data、Cash组件、frontend/public、Tauri源码/配置/图标、identity src及stage脚本、项目scripts、Cargo/前端锁和固定缓存配置。`g09-cash-source-binding.json` 回核全部所列文件零差，EXE SHA与当前真实收据一致。未声称 node_modules、外部依赖二进制或所有测试文件均进入该清单。

EXE：`D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe`，SHA256 `8F60D3D88CCF8D7E9F4653F29BF6A4BE9660103813841DB0C03DBAC529DA8F04`。资源指纹 `FF98840C9FA51671BF17B434939D9D88721FE7DF7904C339C5EC91776F146475`；收据 `.runtime/windows-release-build.json`。旧成本FB1D77B1/FC5F0546不能绑定现金源码。构建有既有bin/lib同名产物warning及OpenSSL缺PDB链接warning，未阻断构建；本轮未扩张修复它们。

`g09-cash-guest-run.log` exit0；全新且先检查不存在的 `.runtime/g09-cash-guest-01a1000f/data`，未登录/激活。真实窗口标题“南枫智投 · 普通候选”、非零handle、Responding=true；960×760、11项导航、设置、Probe=false、guest不展示本人功能审阅。PID144024和所属隐藏helper163516已关闭，5967/14594监听0，helperWindow0。`g09-cash-guest-window.json`、`g09-cash-guest-page.json` 保留实证。guest启动不等于本人现金业务GUI、不等于安装升级或正式发布。

25 protected SHA/bytes 与四正式根330元信息在本轮前后均零差（`.runtime/g09-account-cash-protection-after.json`）；全部WIP保留，未reset/clean/建worktree/复制缓存。主线与自身真实ID动态模型门禁在启动和构建阶段exit0/targetVerified=true，本轮均gpt-6.1-sol/medium，下一阶段仍重新读取。

## 下一唯一主能力

账户原件在途来源审阅/差异解释及本人校准，沿 MC-05、FundOrder/FundSettlement/唯一现金账本负责边界。现有 FundOrder 明确 requested_amount/shares/estimated_value 不等于确认和实际到账；官方确认与独立settlement来源/现金绑定分别审计。`identity_fund_orders::View` 和 `fund_settlements::View` 已有事实，但没有账户原件在途声明/冻结比较/历史 seam；不能以订单页面或当前现金收据冒在途完成。

先明确来源在途口径、币种/业务截止/知识截止、缺失或冲突的Unknown、订单和结算的精确映射及本人确认边界，再通过公开失败合同推进来源→预览→明确确认→不可变当时比较/当前差异→正常父入口/恢复。没有来源确认不得自动记账、抵销、覆盖历史；未确认申请量不得当实际结算。所有真实资料格式/许可/准确率、本人GUI、历史实际发行receipt字节仍待授权样本。完整 G01–G24/G24 按总审计逐层继续，不改变总体未完成状态。
