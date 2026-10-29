# V05 显式本地基金账户身份验收（2026-09-10）

账户身份前置已完成本地闭环；组合总览v3、完整V05及总控未完成，接续目标仍为基金有效值真正进入显式范围组合总额。范围提交30a8d96、ADR-080。

迁移29仅新增不可变identity_fund_accounts元数据，复用Profile.account_reference、Statement.account及现有订单/确认/结算所有者。当前Profile按账户解析；旧平台逻辑槽按原字节审计且在界面标记归属待核实。创建账户与配置同事务；配置失败账户不残留；跨身份、平台和别名错配拒绝。账户清单在主库与恢复只读都可见，不依赖已有资料或编辑下拉。

验证证据位于`.runtime/validation/identity-fund-accounts/`：

- red.log：旧实现同平台A/B得到相同账户ID的真实断言失败；green.log初步通过；storage.log最终身份工作区24项通过，包含同平台同基金同原文分账户导入、订单确认及结算、分别价值20/现金80、A停用不影响B、错误订单确认、跨身份、失败回滚、重开与恢复只读。
- native-lib-tests.log：`--lib identity_client::tests`17项通过；新FundAccountConfigure清旧声明预览，旧token拒绝，A不受B配置影响，恢复拒绝及身份关闭后拒绝。native-tests.log曾误选main二进制运行0项，保留但不算通过。
- TS无错误，frontend.log、固定EXE构建通过。ui.cjs通过真实WebView2界面创建和选择两账户、分别导入完全相同原文；其后复用Native规范订单/确认/结算路径。ui-resume.log完成旧事实保真、关开程序及独立恢复；final-ui.log在最终重建EXE下重验主库和原恢复副本、账户清单及创建/更新只读拒绝。两张最终PNG已目视，未为补截图新增恢复副本。

ui.log保留一次过严当前重算断言失败。已定位core/fund_position_projection：先以完整订单/确认集合计算input_count与指纹，再严格按owner/account/catalog/fund与业务截止过滤参与金融计算的行；identity_funds估值指纹也包含完整输入。dynamic-replay-diff.json递归核对旧9份资料，差异仅current.input_fingerprint、current.projection.projection.input_count、current.projection.projection.input_fingerprint、valuation.input_fingerprint四路径，所有当前份额、成本、已实现盈亏、净值、状态和其他字段相等；旧File和Receipt完整对象逐一相等。不是用删除断言掩盖串账，不改既有算法指纹语义。

真实合成新增基金`ACC_1789008357501`，同平台账户A `18f99d836a4d570fba9d0809c0f19ba0`和B `dd8344e801cdc9c9ae6b1a74ae192f9b`；各10份、确认价值20。独立现金账户`43c52efffd2c4eac2bbfc25dc55adc49`与`d5016a38cc9f9b1f68c67b04ada9273e`各100扣20余80，分别绑定结算。两声明/两订单/两确认/两结算均保留，ID明细见result.json。旧3+1现金账户仍1093/799/6995/898，原成交8/1/1/0，SET及其他基金原始事实、冻结收据及其他领域数据保持。未清理失败后的真实合成成果，也未重复新建账户。

独立恢复ID`435dd50999495853cd14f750449a8c25`，实读恢复位置见result.json；已返回主库，自有EXE和身份服务进程退出，9349/17365无监听。

最终EXE SHA-256：`bd6c88555e983bbb5309ccc65080ad50291f91a94c81493202f2a6c146485deb`。503源码manifest：`7b3043f7748e981e46b145437c2d0d918ffab39b015461e051cbbed0cab77b04`。构建后账户清单和身份关闭断言调整均已重新测试、构建并验证最终EXE，未仅换manifest。最终提交/clean/handoff绑定见final-binding.json。Bible53原字节核验、定向diff检查通过；context_gate仍因全局codex_thread_token_audit.py缺失失败，本轮未修全局。

边界：本地显式声明不等于平台身份已验证；本轮不认领或拆分旧逻辑槽，不自动合并同名账户/同基金不同账户，不增加第二持仓或现金账本，不承诺TWR/XIRR，不做真实账户/API/设备/外部发布。下一步financial_summary v3需独立来源前缀、显式现金与持仓范围、时点与结算对齐、完整来源读取和旧v1/v2冻结保真；尚未实现，不能以本前置替代。
