# 研究证据来源中文摘要（2026-09-12）

对应MC-06/12/13。核心已有原报告canonical_source归组和字节相同原报告防重，没有新增去重规则。ResearchEvidenceSummary只消费ResearchReport.evidence_sets与pending_evidence_ids，显示精确发布ID、证据引用数、登记原报告组数、支持／反证／中性条数与待重评ID；不在页面重新计数来源或推断独立可信度。

接入已有“支持／反证／中性与待重评证据”折叠区，保留原始JSON；功能审阅同步说明建议保留原因，不新增常驻按键。按南枫UI技能沿原白卡、中文层级与桌面折叠结构，不新增皮肤。原发布事实、来源、指纹及金融数据不变，无存储迁移。

## 工程证据

- 当前研究核心`research_contract`：8 passed、0 failed，包括三条同源引用只算一来源、立场/类型分离、同字节原报告换ID/URL不能防重绕过，以及旧发布不被新证据改写。日志`.runtime/validation/research-evidence-summary-core.log`。
- 公开React组件渲染合同：2 passed、0 failed，验证3条引用/1来源、三种立场、精确发布与待重评ID、输入未修改、空状态不声称查全资料。复用现有Vite middleware/SSR及react-dom，无新依赖或服务监听；finally关闭服务器。命令`pnpm --filter @nanfeng/desktop-mobile test:research-evidence-summary`，日志`research-evidence-summary-component.log`。
- TypeScript与Windows debug/no-bundle构建通过，日志`research-evidence-summary-check.log`、`research-evidence-summary-build.log`；未将旧存储40/Native44计入本段新证据。

## Windows验收状态

扩展`output/playwright/v06-meeting-contribution-20260912/run.cjs`，在原研究合成夹具正常／重启／恢复只读检查新摘要，保留既有会议/贡献/只读合同。a轮失败是QA错误假定模板为support；实际模板明确neutral，页面正确显示中性1。核对源码后仅修正独立预期，未改产品或样本立场，失败根`.runtime/v06evidence-a-20260912`保留。

b轮`.runtime/v06evidence-b-20260912`在重启时失败：研究证券默认未选，读取按钮正常禁用，QA仅恢复估值选择而遗漏研究选择。已在断言入口显式选择原selection.entity，未解除按钮保护。

c轮`.runtime/v06evidence-c-20260912`最终退出0，日志`.runtime/validation/research-evidence-summary-desktop-c.log`，result.json的11项检查通过并匹配当前EXE哈希。正常／重启／恢复只读均显示原1条引用、1组登记来源、中性1和无待重评；原归档／贡献／只读写入拒绝仍通过。research-evidence-summary.png已目视检查，原ID与正文完整，白卡及层级清晰。页面错误0，Native/服务stderr空，受控进程存活0、9467/17365监听0。真实DOM仅覆盖单来源中性样本，三种立场和待重评/空态由上面的组件合同覆盖，不混称多来源全GUI。

只覆盖合成资料，不代表外部来源核验、完整研究体验、V06或总控完成。未用真实账户/API/Android或发布。
