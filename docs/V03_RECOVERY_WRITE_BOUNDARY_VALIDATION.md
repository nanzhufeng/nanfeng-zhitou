# V03 身份导入恢复边界验收

## 结果与范围

本地合成增量完成；对应 MC-04/05/12/13、ADR-071。已有导入→逐行预览→整文件确认→账本→现金/持仓对账→备份恢复链继续复用。本次修复恢复 Ledger 公共财务写入口缺失的只读门禁，不新增 schema、金融算法、页面或常驻入口；完整 V02/V03/V00–V10 不关闭。

`Ledger::financial_writable` 在证券定义、账本预览/取消/确认、文件归档/预览/取消/确认、现金对账、持仓归档/比较、备份及旧恢复派生入口拒绝恢复写入。Native 原白名单保留。只读资料读取继续可用。

关联修复：ActiveControl 在验证身份、刷新当前主库记录后，经 `open_main` 打开的当前主库可写；同一 generation 经 recovery::open 审阅仍只读。不得通过恢复界面隐式提升。旧行情契约原本在恢复副本追加新审阅，现改为验证恢复读取后回原主库追加，保持原行情预期；不修改行情算法。

## 实际证据

- 红测 `red.log`：独立恢复后的 Ledger 接受现金对账写入，明确失败 `recovered Ledger accepted a financial write`。
- 初轮完整契约 12/14，暴露已提升主库只读标志与旧行情测试写恢复副本的问题。保留 `storage.log`。
- 修复后身份契约 **14/14**，包含合成文件原子确认/取消、独立恢复、13 类财务门禁、恢复前后来源/对账一致、重新打开拒绝、主库提升可写与分叉回退，以及既有基金/FX/研究/估值/AI/观察/双物理同步契约。
- Native **29/29**；固定 EXE 构建通过。无 UI 源码变化。链接器库创建信息和 SQLCipher VirtualLock 1453 警告保留在日志；不声称本轮证明内存页锁定成功。
- 实际 Windows 固定 EXE **7 组**：读取已有合成来源/冻结回执；重复预览取消不新增交易或对账；新独立备份恢复后来源/回执/对账一致；Native 恢复写请求拒绝；可见只读界面及无备份创建入口；重启重新打开仍只读；回当前主库后原事实一致。
- Windows 本轮复用已归档合成文件并重做重复预览，未重新验收文件选择器或新增成交；新文件→正常成交的原子链由本轮身份契约验证。恢复所有者门禁红绿证据来自隔离存储契约，Windows 证据验证原生公共入口和界面。
- 原三个账户现金 **1093 / 799 / 6995**，成交 **2 / 1 / 1**；基金、冻结FX、研究、估值、AI、观察和A端同步操作逐项比较不变。原现金对账 **3**、持仓对账 **5** 份，恢复一致。
- 新恢复工作区 `C:\Users\Administrator\AppData\Local\com.nanzhufeng.zhitou.poc\identity-finance-v1\recovered\bcc205ee0074f3e906dc54efc84d2a04-fcec56f282fc31a5d9afe3f5262771f8\8c64e709666fcb2bec6e8a6aad05b7ed`。既有主库、备份和恢复目录保留；本轮拥有的服务/EXE已退出，17365/9349监听为0。

## 产物与绑定

- 固定 EXE：`D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`
- SHA-256：`5ae00b51a0bfd5c32358370b434267479fdcc668915b5d0f6c2c706a30a6b6c9`
- 构建源码 **492** 文件清单 SHA-256：`c8a08d35e35d115c3000caea245c420b34f4163ed570f5db6aa008dd234a3170`
- 证据：`.runtime/validation/identity-recovery-boundary/`，含红绿日志、Native测试、构建、Windows result.json、截图、build-source.json与final-binding.json。runtime不提交。
- context_gate 因全局缺失 `codex_thread_token_audit.py` 失败，未改全局配置。

## 边界和回退

未接真实 CSV/券商/API/外部网络/Android；没有新云同步、研究、AI或财务规则。没有更新旧表/历史事实。可回退本次本地提交并按旧源构建；保留现有加密数据、备份及恢复副本，不通过删除恢复数据回退。回退会重新暴露本次修复的底层只读缺口。
