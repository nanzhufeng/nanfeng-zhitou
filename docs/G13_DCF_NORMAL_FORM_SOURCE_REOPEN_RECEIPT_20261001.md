# G13 正常 DCF：独立矩阵、冻结来源阅读与正常重登

阶段切换后，本聊天停止源码/测试/构建，仅交接。唯一后继01a0f44d-81d2-72f1-bc6c-ab7ef80595ea显式gpt-6.1-sol/medium创建；创建前主线/本聊天、创建后主线/后继均只读SQLite一致，wait_threads已确认后继inProgress并开始G07只读核验。旧next3896字节原字节归档docs/archive/next-codex-prompt-20261001-01a0f43c-before-g13.md，SHA A3C7BB38657C5B6F6207E28D32A31272E9A710A09BA95728EF0D1F2DE77EBDB7与原文件相同。归档后719项WIP，HEAD不变，无Debug/helper，仅受保护Release129372响应。workflow audit HARD_ERRORS none；context_gate57.52%OK，因主要能力完成/目标阶段切换串行接续，不以raw_total_tokens误触发。

2026-10-01，接续01a0f43c-16c2-7b40-aaed-c93f7310e8da。只读SQLite核原主线01a08ba0-6c5c-7be1-939c-23b22d970eac与本聊天实际均gpt-6.1-sol/medium。MC-00/03/04/06/12/13，Valuation核心拥有正式计算与追加发布，Research拥有原件、证据和Thesis；UI只读展示、本人确认。同checkout单主代理，起始714项WIP保留，HEAD53fa319/codex/v00-foundation不变。普通Release129372/SHA4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA保护且响应。

## 实际能力与本轮改动

先核V07_MULTIPLE_MODELS_SCOPE、V07_DIRECT_EQUITY_MODELS_WINDOWS_VALIDATION、G11_G13_DOMAIN_REFERENCE_RECEIPTS及G04草稿收据：PE、股权FCF、FCFF倍数及DCF已实现，旧Windows模型证据不改写。本轮新证据为当前正常DCF人工表单，不宣称此前未实现，也不拿旧高级JSON或单测替代当前用户链。

原正式估值折叠区只有计算和引用JSON，新增ValuationPublicationSources：精确核Thesis ID、领域指纹、owner/catalog/entity，展示其冻结可读正文。财务来源只取该估值financial_evidence与原Thesis锚点的精确交集，并核public_fact、同范围及独立领域指纹；复用ResearchPublicationSources、原件及正文定位阅读。缺失、不符、错属或观点类型明确不可用，不代入最新版本或研究级历史并集。估值读取回执新增派生evidence_fingerprints，使用现有核心fingerprint；不迁移数据库或改写历史事实、算法及金融数字。设置功能审阅同步，只使用原低频正式版本折叠区，无常驻新按键。回滚可移除新增只读组件、接线和派生字段，历史库不需回滚。

## 独立合成模型

明确非金融合成样例，原件及研究前置使用既有隔离合成模板/人工发布；这些前置不是本轮新增正常研究表单验收。DCF输入、财务事实选择、候选保存、预览和发布全部正常人工控件，未写高级估值JSON或内部业务写请求。

一年FCFF路径80/100/120，永续增长0，WACC0.1；超额现金30、有息债务10、基础股数8、增量稀释2，金额/股数均基础单位。独立恒定永续式EV=FCFF/WACC，股权每股=(EV+30-10)/(8+2)。净现金20、稀释10，Bear/Base/Bull为82/102/122。原合同每次正数除法六位半入，九格常量由独立Python Decimal ROUND_HALF_UP校核，未用被测核心生成预期：

| FCFF路径 | WACC0.09 | WACC0.1 | WACC0.11 |
|---|---|---|---|
| Bear80 | 90.888889 | 82 | 74.727273 |
| Base100 | 113.111111 | 102 | 92.909091 |
| Bull120 | 135.333333 | 122 | 111.090909 |

理想边际0.2→区间65.6–97.6，吸引力边际0.4→49.2。公式fcff-dcf-v1。样例WACC不是合法市场折现率证明，合成公共事实不是真实财报，缺真实依据不自动推算。

## 分层证据

- `.runtime/g13-dcf-source-frontend.log`：精确财务subset、可读Thesis、缺/错指纹、错属范围、观点类型拒绝合同通过。
- `.runtime/g13-dcf-matrix-presentation.log`：四项模型坐标呈现合同4/4零skip。
- `.runtime/g13-dcf-source-storage-fixed.log`：identity_valuation_publication_observation_tokens_and_recovery精确1/1零ignored，1.99秒，编译20.49秒；新增evidence领域指纹断言，原发布/机会/只读恢复门禁保留。
- `.runtime/g13-dcf-source-debug-build.log`：完整App、TypeScript/Vite及身份/PDF资源构建exit0，Rust27.39秒。最终Debug SHA256 `40C2C35B1D4976A01EF86FFD7A6DB3F692841B5E6FFD36766D2A46E7ED0253CD`。复用D固定缓存，临时Rust8MiB及Node2048在finally恢复，未覆盖Release。
- `.runtime/g13-dcf-normal-native-final.log`：exact唯一主能力1/1零skip，业务18.8816232秒、进程27.1236874秒。正式版本933797531570c37a2cdeb913ad24ab91，原Thesis3c6e9fb0376bb7d37f7ee760bf3a910e，财务证据53cd8c5af97b427cbef736c1db1c82f0。默认未确认→本人明确候选/发布确认，预览完整对象与正式版本deepEqual；九格及桥/区间独立常量相符。正常CloseMainWindow退出、同身份重登、原证券正常读取，完整正式对象、可见矩阵轴/值、来源正文、定位引文及研究正文精确相等；原件/证据字节独立SHA复算，可见全文与字节解码及quote与原locator选区一致。

来源事实JSON由正常GUI之后独立只读identity_action finance valuation_view补证，不冒称GUI回包钩子；正式版本JSON及矩阵/正文来自正常DOM。所有业务写、确认、刷新均正常控件。隔离WebView2不打开普通浏览器、编辑器或黑窗。无Debug/helper遗留，普通Release标题南枫智投、Responding=true且原SHA未变。

## 保留失败与边界

首`.runtime/g13-dcf-normal-native-initial.log`27.222秒失败，停在候选成功文案等待，未发布；状态截断未包含底部具体拒绝提示，原因未知。测试随后加入1200ms，使秒级datetime-local晚于刚发布Thesis的毫秒时点，并直接读取表单status；后续time链18.568秒通过。不能倒推首红必为时间精度问题或宣称产品修复。`.runtime/g13-dcf-source-storage.log`只为PowerShell传参丢失分隔符的CLI失败，不是存储行为红；显式数组参数已修。中间source GUI18.132秒也绿，最终增加正文/选区与独立字节绑定断言后以上述final日志为准，不无限重跑。

真实财报/报价、折现率合法性、模型全部适用性及所有PDF/DOCX来源在估值页的正常GUI未验。本轮仅文本原件+当前DCF正式版本，不能放行整体G13或G01–G24。下一优先核G07_MIN_WINDOW_NATIVE_QA_20260929：旧证据只访客600×500；继续已登录最小窗口真实业务表单/11模块可达与状态保留，先核是否另有完整绿链，已绿即转总控真正余项。不得重复本DCF、已绿G18边角或G17卖后完整重登。真实凭据/原件缺失暂跳但不算完成。
