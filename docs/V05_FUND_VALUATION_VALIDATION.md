# V05 身份基金资料时点估值验收

2026-09-09；基线406dd4a，范围提交457f781；ADR-075；MC-01/04/05/12/13。本地合成闭环完成，完整V05未关闭。

## 可见结果与唯一所有者

现有基金资料历史可展开选择单基金声明，查看其业务时点的独立份额价值、确认来源/估算/Unknown、目标净值日期、披露与采集时间、来源原文和输入指纹。FundOrder/Confirmation及fund_position_projection仍唯一拥有确认份额；FundStatementSnapshot保存来源声明，fund_nav复用resolve并新增严格Decimal乘法编排。identity_funds只拼接身份/证据与派生结果，不新增schema、NAV事实表、现金事件或平行账本。

确认值仅指经本地审阅的来源声明口径，外部未验证。基金类型未核验，不能声称完成QDII识别或实时账户估值。选择的声明提供份额截止与NAV日期；只以该目标日期来源调用原resolver，未修改旧resolve语义。resolver采集时间来自规范声明recorded_ms（确认资料收录时点），页面另显示原文件received_ms。估算单列，不能形成确认值。

读取使用当前已保存证据重评历史业务时点，不是当时已知快照。晚到同日期冲突可令重读Unknown，旧收据字节不变。所有规范来源参与冲突检查，UI最近30份显示上限不限制估值证据；不将历史latest当今天。未确认订单、份额差异、无可用投影、身份/币种/日期错误、同目标日期净值冲突和精度溢出不给确定值。未确认完整性门禁保守检查，不承担第二套持仓投影职责。

基金现金归属、与普通资产的身份去重仍待核对，所以独立值继续排除在当前组合总览外，未计入基金现金或在途金额。恢复复用既有只读审阅，没有新写入口。功能审阅已说明保留原折叠入口，不新增常驻导航。

## 实际验证

- 红测：公开fund_view已有10份、来源净值2，却缺少valuation，Null不等于20。
- 最终身份契约19/19：20及10×2.5=25独立字面期望、份额差异、估算无确认值、未确认订单、同日期晚到NAV冲突、日期错误拒绝、旧收据保持、备份恢复读取一致和现金不写入。
- Native实际29/29；TypeScript、前端和固定EXE构建通过。早期PowerShell逗号参数未引用导致29项被过滤及build参数错误，不算通过；权威记录为native-verified-tests.log/build-final.log。
- Windows固定EXE9项通过：UI归档不估值、预览/复选确认、9×3=27、范围排除现金/总览、估算9×3.1=27.9而确认Unknown、原份额差异仍Unknown、重启完整读取一致、独立恢复读取一致与只读控件、旧领域事实保真。两张截图已目视检查。
- Windows有意新增两份合成声明及其确认收据，资料3→5；原文件/收据逐项一致。基金订单事实、FX冻结、研究/估值、AI、监控和同步事实比对不变；三账户现金1093/799/6995及成交8/1/1不变。
- Tauri构建最初引用旧C盘target。仅将固定D缓存内同一tauri-8b7677052d878938的12个元数据文件中旧绝对前缀改为已有D缓存路径，原元数据保存在QA/cache-metadata-backup。没有创建或复制权限TOML，没有改变权限内容，没有删除缓存或数据；之后Native测试与固定EXE成功。
- SQLCipher VirtualLock警告1453仍出现；context_gate因全局codex_thread_token_audit.py缺失无法运行，未修改全局工具。自有EXE和回环服务finally退出。真实账户/API、外部网络与设备分支未执行。

## 产物与后续边界

固定EXE：`D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`；SHA-256 `42b155e4455ba1185fbe68f98b15fb66e8ab36fb1d2f725f0936d2a36d4abdc3`。

源码 492 文件；清单 SHA-256 `86b7252eaf99405d12d12cd8ad226898bdf6018217fd8232ee1adbe32ef97b31`。QA：`.runtime/validation/identity-fund-valuation/`；最终Git/交接绑定见final-binding.json。

确认来源 `1cdc2bc7b1369c569780a06824b185ea`；估算来源 `9e36569c9af4cd9c3182f1a1e810d0e0`；恢复 `4bb332d86f89854dfa70626d79a79321`。

这是当前证据对历史时点的只读重评，没有新冻结报告或当时已知快照。原不可变收据保留原对账语义，不因新增派生字段重写。由于无新schema，撤回本增量只是隐藏新派生读值；新增合成来源仍保留，不为回滚删除资料。独立基金期初/现金桥接/资产去重、真实来源与完整基金中心仍未完成。
