# G11 普通 Release 研究分支与冻结来源独立核查

2026-10-01；MC-00/03/06/09/12/13。Research拥有版本、证据、分支和冻结来源；本轮仅只读核源码/合同/已有收据、独立重算文件与对象指纹、同步交接。没有产品源码修改、新编译、Native旅程、研究发布、金融事实写入或身份/凭据操作。没有把离线审计称作新的普通Release运行验收。

## 结论

1. **支持/反证、正式版本的来源追溯已有普通Release绿证据，复用且不重跑。** 权威运行收据为[G11原件、证据与两版研究重登](G11_ORDINARY_RELEASE_RESEARCH_REOPEN_RECEIPT_20261001.md)。该轮普通EXE为BD8CE31D、资源6193DE99，不冒称来自当前6327D497。独立读取关窗前与重登后完整archives和账户baseline，二者逐字段相同；PDF/DOCX原件字节SHA、派生正文UTF-8 SHA、证据正文SHA、候选领域指纹及冻结证据指纹均重新计算吻合。两组各自v1为support、v2为counter，纠错supersedes首证据，v2的base_publication精确指向v1。冻结来源与原件scope、ID、SHA、提取器版本、页/段位置和选区一致。原生收据中来源文本非空、无未核对status，出版物ID按结构化metadata核对，不要求它存在于子区域textContent。
2. **普通Release不同冻结分支对照暂跳，未通过。** 当前[G04市场快照](G04_ORDINARY_RELEASE_MARKET_DRAFT_GAP_RECEIPT_20261001.md)的PDF研究八事实中，已有两候选/两发布均同一Thesis的main分支；旧G11 DOCX收据同样只有main的v1/v2。当前PDF快照的原件、两证据、两候选、两发布共七完整对象与旧G11原生对象deepEqual，另一个原件不当作冻结分支。DOCX不在最新PDF限定快照中，不冒称本轮已复查其当前库状态。上述两个已核范围没有一对不同冻结分支；未扫描全库/其他身份，不声称全库没有分支。

`compare_branches`要求同scope、同Thesis、同知识截止的两个不同request.branch，双方都有latest_publication且冻结branch与请求一致。当前main v1/v2不能代替这个条件。同知识截止是请求条件，不声称两发布的confirmed_ms或候选时间必须相同。`ResearchBranchComparison.contract.mjs`只有SSR展示合同；[旧V06分支收据](V06_RESEARCH_BRANCH_COMPARISON_VALIDATION.md)来自旧foundation-probe隔离base/bull，均不能替代普通Release运行。没有为补绿构造新分支或复跑保存链。

独立脚本`.runtime/g11-ordinary-research-evidence-audit.py`及结果`.runtime/g11-ordinary-research-evidence-audit.json`，记录三个输入收据的完整文件SHA。首次脚本错误把派生text字符串当字节数组；第二次错误把结构化出版物ID当子区域可见文本。先回读实际字段类型和选择器范围后修正；最终exit0，2组档案、7个最新PDF对象匹配，new_native_test=false、new_branch_acceptance_passed=false。这两次是审计驱动假设失败，不归因产品或放宽产品门禁。

## 现场和产物保护

SQLite以mode=ro实际回读原主线01a08ba0-6c5c-7be1-939c-23b22d970eac、前继01a0f5fd-89fe-7e41-9ebd-b73a8351d2ab、本线程01a0f608-f1be-78d3-b40b-f2bc78e71292，均gpt-6.1-sol/medium。起始目录汇总WIP793；`-uall`统计858是展开未跟踪目录的口径差异，不是新增65项。无子代理/worktree/reset/clean；A/B数据未打开或修改，密码未读取。

普通ReleaseEXE独立SHA6327D49786541EE138990D2FB29130721382D87A725B9A7B7072F77871ADA571，runtime-resources完整3184文件摘要E15D49BA1B08D5463F964C8A255C69688AFAE05AA52F14C3EB4FF2A598BCCE34与schema2收据一致。所有probe=false来自上一原生capabilities收据，本轮未重新启动测能力。旧Release129372响应、SHA4F78184B、17365监听2244保留；候选App0。

已有NSIS独立SHA DAD0B4BEDF537BCD8F309280B42A246434D70657E8F3C0A0DDCD8F7A48A1EE92与package收据一致，但source_sha256=4E85F30A，不匹配当前6327D497。该包仍是旧版有效本地包，不称当前普通Release已打包/安装/交付，不更新包或实装。证据`.runtime/g11-ordinary-research-evidence-artifact-audit.json`。默认资料本轮未启动/打开；330/5526ca84只沿用前继收据，不冒称本轮独立重核。

## 主要余项的范围判断

已经有普通绿收据的G11来源、G12确定研究到本人决定/复盘/月会、G13 DCF/机会、G19来源保存、G07多状态，以及已列金融/来源/研究/会议草稿链不重跑。G07早期最小窗口和G14混合恢复是历史限定证据，均不扩成新主要目标。未用SSR小合同或重复保存增加完成项。

| 当前优先缺口 | 当前处置与所缺条件 |
|---|---|
| 普通不同冻结分支对照 | 缺已核A范围内的一对不同冻结分支；暂跳。现有修订版不可冒充分支，不造正式研究或真实资料。 |
| G04市场未保存草稿注销保护 | 运行确证丢失，仍红。具体修复范围见市场缺口收据；需要产品源码修复/Release重建，超出本轮仅验收驱动范围，留缺口，不改产品或合同。 |
| 当前Release本地包/安装升级 | 现存包来自旧EXE；本轮无构建/安装授权，HKCU既有安装键保护。 |
| 有效成交、卖后、行情、FX、基金订单/结算及真实平台口径 | 已核A缺相应有效来源，FX占位不是有效来源；等待授权原件，不造真实账务/报价。未知矩阵及全口径尚未放行。 |
| B、异身份、新密钥/恢复 | CredWriteW8阻断证据沿用；不重激活、重建根目录、清凭据或明文fallback，不扩恢复边角。 |
| G15/G20真实AI能力 | 缺真实Endpoint凭据；暂跳，不外发。 |
| OS鼠键/文件对话框、多DPI、OCR/复杂Office、生产身份、七日/长期、多端 | 现有证据不足；不以小合同或旧截图代替。设备/connected*AndroidTest、浏览器编辑器窗口及生产资料操作仍禁。 |

这是当前优先余项的证据归类，不声称穷尽全部可验能力，也不称G01–G24完成。下一验收必须先核对应来源与普通收据，选择真正未验主要用户结果；仍禁止扩大为市场产品修复或当前包重建，除非获得新的明确范围。当前阶段未创建重复接续线程。

动态文档更新前原字节保存在`.runtime/g11-ordinary-branch-source-before-doc-sync`，旧next归档`docs/archive/next-codex-prompt-before-g11-ordinary-branch-source-20261001.md`。回滚仅撤本轮审计/收据/动态入口，保留全部WIP及A/B。全局规则、Skills、记忆未改。

收尾：795项目录汇总WIP（原793，加本收据与旧next归档）；动态三入口历史后缀与备份原字节、旧next归档与备份原字节分别一致。定向diff --check通过；workflow hard_errors=[]；精确本线程rollout context_gate42.74% OK。SQLite收尾再次核三线程均sol/medium，记录`.runtime/g11-ordinary-branch-source-model-readback.json`。本轮没有产品源码/Native测试/构建；验收缺口如上，不称G01–G24全部完成。
