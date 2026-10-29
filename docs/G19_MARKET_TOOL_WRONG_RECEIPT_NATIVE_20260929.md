# G19 市场工具保存错回包隔离原生验收

状态：2026-09-29 限定合成身份与 `foundation-probe`；对应 MC-00/02/08/10/12/13。G19 与 G01–G24 整体均未放行。

## 用户闭环

本人在市场观察台登记六个 Level 0 外部工具之一的版本、状态和关联。原生加密库已保存，但 IPC 回包把同修订记录的状态改错时，页面不声称保存成功，也不允许盲目再次提交。本人点击既有“重新读取本地登记”，看到加密库中的真实备注；正常关窗重登后同一身份仍能读到该备注。此过程不打开网站、不做健康检查、不生成研究或交易。

## 变更和验证

- `identity_client` 仅在 `foundation-probe`、明确隔离资料根和 `NANFENG_NATIVE_G19_MARKET_TOOL_RECEIPT_FAULT=1` 同时满足时，对第一次 `MarketToolSave` 成功后的回包把 `multi-asset` 状态改为 `Unknown`；持久记录保持原值。普通构建不包含该故障分支。
- 既有 Windows WebView2 合成身份链新增本场景。旧探针 EXE 上先红 **0/1**：页面直接显示保存成功，未进入待核对。固定 D 盘 `tauri build --debug --features foundation-probe --no-bundle --no-sign` 后，错回包→锁定提交→本人显式重读→正常关窗重登专项 **1/1**；正常保存→重登相邻原生链 **1/1**。最终探针 EXE SHA-256 `7DA587C8049E5654F7E8FDA589039BCD8B43951919B442524B8118B51B97E78D`。
- 前台 `MarketToolRegistry.contract.mjs` 定向通过；加密库 `market_tool_notes_are_identity_bound_persistent_and_revision_checked` **1/1**；探针构建包含 TypeScript、Vite 和 Rust 编译。Node 交互子进程限 2048 MiB。
- 初次绿灯尝试误用无 `foundation-probe` 的普通 debug 构建，被隔离资料根门禁挡住；改用正确探针后，重登测试两处过早点击的等待条件已改为等待访客设置和已登录导航就绪。最终结果以 `.runtime/g19-native-final.log`、`.runtime/g19-native-adjacent.log` 和 `.runtime/g19-probe-build.log` 为准。
- 两次被门禁挡住的合成临时根 `nanfeng-native-compact-ui-cVjP0c`、`nanfeng-native-compact-ui-cpN7t4` 尚留在用户 Temp；测试清理器报告 Windows 拒绝，随后针对这两个精确目录的手动递归清理被自动执行审查拒绝，未绕过。合成凭据清理流程仍已执行；这两处不作为业务数据或验收证据。
- 设置“功能审阅”的市场工具行同步注明错回包锁定、显式重读和低频入口，不增加常驻按键。

普通 Windows GUI PID `141844`、Release SHA-256 `D203284F4AC50D2DD5555E307233E9C29A0113530A3258CFFE515E988853AD6A` 仍响应，未关闭或覆盖；本轮源码未进入该普通程序。六网站真实可用性、外链打开、来源许可、真实身份资料及正式发布均未验。
