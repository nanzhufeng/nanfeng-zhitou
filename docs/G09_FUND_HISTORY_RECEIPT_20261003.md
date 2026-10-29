# G09 基金资料历史阶段收据

2026-10-03；唯一编码者 `01a0ffa5-491d-72f1-a602-a5fd4c1b3697`；MC-01/05/09/10/12/13。目标：全部历史资料与旧确认收据可达，未确定写入不被第一页空匹配误判。架构决定见 [ADR](ADR_G09_FUND_HISTORY_20261003.md)。**G09及完整G01–G24未完成。**

## 原失败与结果

公开存储65份合成资料实际红灯 `.runtime/g09-history-red.log`：只返回30份且无后页标记。正常父FundPanel红灯 `g09-history-dom-red.log`：缺更早资料入口；未确定确认重读第一页时错误解除锁定。失败保留，不弱化断言。

新代码：固定30条、不可变文件ID游标、明确next_cursor；Native两条历史预览改用精确文件读取。确认与归档结果核对独立于可见分页；同配置同原文改名复用原名称并明确提示。功能审阅已同步。没有新表、迁移、算法、正式账户操作或外部连接。

## 实际分层证据

| 层 | 本轮实际证据（`.runtime/`） |
|---|---|
| 公开存储 | `g09-history-storage-final.log` 1/1零ignored，1.49s；65份30/30/5、页间追加资料不漏不重、精确旧完整收据/原文、幂等唯一匹配、无效及跨owner游标/配置拒绝、重开一致。真正加密备份/恢复库能分页与精确读取，拒归档，恢复工作区再次打开可读旧收据；使用原测试KeyRepository，不冒新空Keys本轮证明。 |
| 认证Native | `g09-history-native-final.log` 1/1零ignored，2.61s；实际认证Finance请求30/30/5；深页未确认资料在新文件插入后精确预览并确认；旧完整收据离线复开一致；锁定拒读、非法游标/配置拒绝。`finance_workspace`标识只读段证明门禁，不冒该段已走真实备份恢复。 |
| 正常父面板与相邻 | `g09-history-dom-neighbor.log` 20/20零skip，21827.4373ms；三页往返、无进度保原页、深页confirm失败/错原文锁定/精确一致解除、不重复提交；archive失败/缺完整标记/错配置锁定、完整不存在保输入、同原文异名复用。Native实际首次snapshot绑定正常FundPanel三页/旧收据与原文指纹；原件OCR、草稿、手工关联相邻均绿。Native最终新增深页确认场景另见final snapshot，首次绑定并非本人WebView。 |
| 类型 | `g09-history-types.log` exit0；最终Release也通过TypeScript和前端构建。 |
| 普通Release | `g09-history-release.log` exit0，Rust release 1m03s；固定D缓存/jobs1；旧Cargo同名产物与OpenSSL PDB警告保留。 |
| 当前来源与产物 | `g09-history-source-before-build.json` → `source-binding.json`：729份所列本地实际源码/配置，包括全部本地crates源码、market-data、前端/public、Tauri能力/icons、身份服务、构建脚本与锁文件；构建前至实际启动后零差，实EXE与schema2收据一致。不把该清单称第三方编译器/依赖二进制全来源证明。 |
| 实EXE访客窗口 | `g09-history-guest-{window,page}.json`：PID137596、真实标题“南枫智投 · 普通候选”、句柄144574140、Responding；11导航/设置/960×760/Probe=false。新根由Native创建，未预建data。helper157244窗口0；finally已回收，5967/14594监听0。没有登录激活，不冒本人基金GUI。 |
| 保护与工作流 | `g09-history-protection-{before,after}.json`：25 protected SHA/bytes与四正式根330元信息零差，基线已与前任实核一致。工作流before HARD_ERRORS none；最终审计见after日志。全部旧WIP保留，无删除/reset/clean/worktree/并行coder。 |

当前普通EXE `D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe` SHA `D1CF33FE01DF46FB73AE7995503F04212D13CD3DF34FD1C2813A5CDC74BD89DD`，资源SHA `BDDF282946DF31B62E3AAA24AB80060F32CAA28F521637262A2F88B632BBA928`；权威 `.runtime/windows-release-build.json`。无安装/签名/发布。

## 下一主能力与边界

继续导入校准：当前 `FundReconciliation` 只比较shares/NAV/date，`FundStatementSnapshot`无来源成本/现金/在途字段；期初/成本更正仅既有opening流程。须先沿MC-05与唯一金融写入口建立公开失败合同，再贯通来源差异解释、本人补录／校准审阅、不可变确认快照与历史误差；不得自动账务、不能以资料归档/OCR或最近分页完成替代。继续总审计G01–G24与G24逐模块分层证据。

未覆盖：历史旧版本已生成receipt字节样本仍缺；本轮旧收据是隔离夹具先生成后新增资料再重读，不冒旧版全兼容。真实平台格式/许可/准确率、本人登录基金WebView及金融校准主闭环仍待验。G01/G03KeyP0、旧A禁复开/B不盲激活/G15首次本人GUI、schema5禁降级删表、四探针/清凭据/明文fallback/provider外发/connectedAndroidTest永久门禁保持。下一阶段动态重核原主线实际模型，保留唯一编码链。
