# V05 基金披露重叠产品路径验证

2026-09-13。MC-05/12/13、ADR-038。本轮把既有“基金披露与直接持仓重叠”核心/存储能力接入当前身份账本、恢复/主库切换、Native JSON 和既有基金资料页面，完成本地合成产品路径。旧版 [repository 合同记录](V05_FUND_OVERLAP_VALIDATION.md)仍是 2026-09-03 的历史基线，本页只记录后续增量。

> 2026-09-14 后续已将显式子基金映射扩展为有限深度递归链。当前递归边界、v4 缓存刷新、循环/超深拒绝及三层身份恢复证据见 [递归显式穿透验证](V05_FUND_RECURSIVE_LOOKTHROUGH_VALIDATION_20260914.md) 和 ADR-133；本页保留产品入口的一层历史基线，不把旧测试数冒充当前递归回归。

## 已完成范围

- `identity_fund_overlap` 统一提供事实预览、报告预览、确认和读取；调用者不能传 owner、数据库路径或任意账户上下文，只能使用当前认证身份与账本中的精确 account/catalog/instrument ID。
- Ledger 与 Native 提供 `fund_overlap_view`、`fund_overlap_fact_prepare`、`fund_overlap_report_prepare`、`fund_overlap_finish`。事实和报告共用一次性预览令牌，但负载类型、发布复选和响应字段严格区分。
- 身份账本迁移 v44 保存不可变披露/直接持仓事实，v45 保存可重建报告缓存；通用事件审计 v62/v63、本人备份恢复和活动主库事实指纹均已纳入三类对象。
- 新事实提交会在同一写事务内刷新全部既有报告缓存；若重算或 checkpoint 失败，事实与缓存一起回滚，避免“事实已提交、产品读取立即因旧缓存失败”的半完成状态。证券身份目录变化仍按保守策略使缓存过期，须显式重新预览报告。
- 恢复预览明确显示披露、直接持仓和报告计数；恢复工作区只能读取，不能新增事实或重算/发布报告。主库切换前后摘要与事实指纹会反映精确数量和内容差异。
- `FundOverlapPanel` 接在现有基金资料相邻折叠区，不新增导航或常驻按键。界面只按精确身份匹配；不猜名称、代码、发行人、ADR/A-H。既有披露文本框可选填写 `证券ID,权重,子基金目录,子基金ID`；每一份披露可独立给出下一层显式映射，v4 才会在同日、完整、确认、无冲突且未超过八层时递归读取。输入不表达实时性，也不写现金、成交或基金份额。
- 现有“设置与功能审阅”已同步列出该功能的保留理由、入口建议和限制。

## Windows 原生稳定性修复

接入新响应后，既有巨大身份总分发器在 Windows 测试线程上暴露栈溢出；同时并行编译曾触发系统 1455 页面文件不足。处理方式不是放大线程栈或跳过测试：

- Finance 请求负载、Ledger 运行时及大响应字段改为堆分配，JSON 结构保持不变。
- 估值、研究、基金、行情、会议、收益、恢复和主库切换等公开入口路由到小型专用处理器；身份、恢复只读、预览失效和跨域撤销规则保持原语义。
- Windows 验证固定 `CARGO_BUILD_JOBS=1`、`RUST_TEST_THREADS=1`，降低链接阶段页面文件压力。

最终 Native 全量为 **46 passed、0 failed、0 ignored**，没有再出现栈溢出。

## 实际验证

| 验证面 | 结果 |
|---|---|
| 身份产品合同 | **历史基线 1 passed**：事实/报告两阶段预览、精确身份、零现金/成交/基金份额写入、重启、备份恢复 1/1/1、恢复拒写和活动主库切换前后指纹差异；当前递归链的定向身份产品合同 1/1 见上方递归记录 |
| repository 合同 | **5 passed**：不可变/幂等、规范字节、篡改拒绝、身份目录保守失效，以及新增事实同事务刷新已有缓存 |
| 独立进程故障合同 | **1 passed**：事实/缓存提交前回滚、提交后读回；新增事实的缓存刷新同样遵循原子边界 |
| 活动主库回归 | **1 passed**：旧库兼容与切换合同保持通过 |
| Native JSON 定向 | **1 passed**：事实、报告和确认负载/响应形状互不混淆 |
| Native 全量 | **46 passed、0 failed、0 ignored**，串行运行 |
| 前端 | TypeScript、财务审计摘要合同 **1 passed**、基金重叠面板合同通过 |
| 静态检查 | storage Clippy 与 Native Clippy 均 **0 error**；分别保留 63/66 条既有警告，未对无关 WIP 自动修复 |
| Windows 构建 | `scripts/app.ps1 build` 退出 0；只构建，未启动 GUI |

关键日志：

- `.runtime/validation/v05-fund-overlap-product-recovery-and-switch-final.log`
- `.runtime/validation/v05-fund-overlap-storage-contract-regression.log`
- `.runtime/validation/v05-fund-overlap-process-regression.log`
- `.runtime/validation/v05-fund-overlap-active-finance-regression.log`
- `.runtime/validation/v05-fund-overlap-product-native-clean.log`
- `.runtime/validation/v05-fund-overlap-product-native-full-serial-10.log`
- `.runtime/validation/v05-fund-overlap-product-frontend-final.log`
- `.runtime/validation/v05-fund-overlap-storage-clippy-final.log`
- `.runtime/validation/v05-fund-overlap-native-clippy-final.log`
- `.runtime/validation/v05-fund-overlap-product-windows-build.log`

本页闭环时 EXE：`target/debug/nanfeng-zhitou.exe`，56,628,224 字节，SHA-256 `9439f73e7431f24007ee3b64b2d9f5a65c5de77e95ca4e8ef6b19921706d46e3`。后续“本人重叠金额”进行中增量已产生更新构建，见[金额验证](V05_FUND_OVERLAP_VALUE_VALIDATION.md)；不得把本页旧哈希当当前源码产物。构建后没有启动软件、真实账户、网络、Android 设备或发布操作。

## 仍未完成

本轮关闭的是本地身份产品入口，不是 V05 整体放行。五个平台的真实文件/接口适配、真实账户数据验收、基金持有金额与统一时点价格结合的完整个人资产暴露，以及自动更新仍未完成；有限深度递归显式穿透的本地证据由上方后续记录覆盖，真实资料缺失项继续按总控暂跳。
