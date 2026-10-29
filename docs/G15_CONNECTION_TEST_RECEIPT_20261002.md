# G15 显式授权连接测试与版本绑定回执：限定收据

2026-10-02；MC-07/09/12/13。唯一 checkout `C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou`，本聊天 `01a0fbd9-1cce-76c3-8b3b-5bdeaaa00427`，原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。启动和验证阶段 SQLite 只读 actual 双方 `gpt-6.1-sol/high`，未硬编码后续设置。起始827项汇总WIP全部保留，无子代理/reset/clean/整缓存复制，源码手工 apply_patch。

**已补齐 G15 普通客户端连接审阅/显式授权、单次传输与独立安全诊断回执。loopback/内存凭据合同通过，普通 Windows 新构建和访客门禁烟测有证据；登录后的连接审阅完整 GUI、系统新 Key 与真实供应商未验，G15/G20及G01–G24仍不能整体完成。** 负责边界见 [ADR](ADR_G15_CONNECTION_TEST_BOUNDARY_20261002.md)，此前设置持久化收据继续有效。

## 实现

- storage `ai_service_settings`：独立 schema5 诊断表、每次 attempt 追加保留、调用前 Unknown、安全状态/用量/Unknown费用；配置快照含 HTTPS/model/immutable ref、revision 和会话 SHA。精确 finish CAS，未知版本/未知字段拒覆盖。旧服务设置、旧偏好及金融 task/facts 独立。
- Native `identity_ai_connection`：独立读/测试 IPC；读取不外发，测试核本人 owner/key/lease、AI启用、非恢复只读、保存配置版本及可读凭据。未知前次同服务另需 retry_ack，新lease不绕过。调用前持久化、锁外I/O、返回复核同会话/配置/凭据及preferences revision；关AI再开启也拒旧成功。
- 共享 HTTP：连接分支只发固定合成 JSON、输出请求上限32、无重试/重定向；严格实际 model ID 与唯一 ok 结构。missing/empty模型明确 ModelIdMissing，mismatch另分层，受影响旧身份合同单独回验。鉴权/402支付/限流/服务端/超时未知/格式/过大分类。失败结构有合法Reported tokens仍保留，费用Unknown。
- UI `AiConnectionTest`：服务设置内低频审阅、默认未勾选授权、另一次未知重试确认、准确版本/第三方/最小资料/可能重复费用。scope/generation/mounted拒旧响应；AIoff保留只读历史，历史成功不保证当前可调用。功能审阅目录同步。

## 定向验证

| 层 | 证据 | 范围 |
|---|---|---|
| UI | `.runtime/g15-connection-ui-final.log` 4/4，零skip，3786.0339ms | HappyDOM/mock：零自动发送、默认off/新授权、未知重试双确认、配置/lease/unmount/开关往返迟到拒绝、AIoff历史 |
| 私有存储 | `.runtime/g15-connection-storage-final.log` 1/1，0.23s | 内存Key+隔离SQLCipher，先Unknown/重开精确/保留多attempt/配置变更拒成功/owner隔离/未知version原文不覆盖 |
| 迁移 | `.runtime/g15-connection-migration.log` 受影响旧1/1，0.15s | 专用旧schema3夹具同步移除4/5后正常追加至5；默认空/off，未知设置version拒覆盖 |
| Native与HTTP | `.runtime/g15-connection-native-closed.log` 5/5，3.84s | 自有loopback十种HTTP/model/结构分支、32请求字段、timeout与流读取上限、durableUnknown/同lease并发拒绝/新lease重试门禁/金融facts不变、实际POST→安全回执→加密重开 |
| 最终迟到加固 | `.runtime/g15-connection-late-closed.log` 受影响1/1，3.33s | 6分支：配置、AIoff、off/on、lease、lock、other-owner；复核原owner时用重新验证的合成authority，生产switch-out/denied未放宽 |
| 原模型身份 | `.runtime/g15-connection-model-regression.log` 旧定向1/1，0.02s | 只重验受影响 missing/empty/mismatch 合同，没有重复旧全部9HTTP/5发送链 |
| TypeScript | `.runtime/g15-connection-typescript-final.log` exit0 | 普通Release再次编译前端 |

首次Native编译失败是新测试夹具误写不存在的 `Request::Lock`；改为既有 `Runtime::lock()`，未改生产权限。后续行为通过，不能把编译红说成产品安全漏洞。Native测试15warnings保留。

## 普通产物与 GUI 边界

`.runtime/g15-connection-ordinary-release.log`：普通 `scripts/app.ps1 -Mode release` exit0，Rust59.15s；构建前C78.05GiB/D433.90GiB，目标运行0，固定 `D:/CodexBuildCache/nanfeng-zhitou-target`。Rust临时jobs1/stack8388608/testthreads1和Node子进程2048均finally恢复，无第二套缓存。PDB/OpenSSL警告保留。

最新schema2 `.runtime/windows-release-build.json`：EXE SHA `712AC5196A4627132BF9AF2EAE0C5D00DDD1E2FD38B6BF1557FB4A3CDB2C8D85`；resources SHA `0AA6BEA0E0F720ACEEF26FCB6DD9B8241CB9F7255F52147E59EBAB45051886C7`。实际嵌入commit `53fa319892676a462533cde44be0b2b1c0b68fde`/dirty，不是干净发布。此前4CEB4DB5仅设置版历史产物。

普通EXE第二次访客烟测 `.runtime/g15-connection-ordinary-gui-final.log` / `ordinary-window.json` / `ordinary-page.json`：真实标题“南枫智投 · 普通候选”、Responding true，PID157756；own助手139860、WindowHandle0。960×760，11个合同模块标签、guest→设置、只读连接回执IPC拒未授权访客；probe全false，console/exception0，未登录/未保存配置/零Key写入/零provider请求。正常CloseMainWindow，own服务停止，5962/14589 listener0。第二次前后私人工作区和金融目录25文件SHA相同、正式330资料仅size/mtime相同，前后明细存 `.runtime/g15-connection-guest-protected-{before,after}.json` 和 `guest-formal-{before,after}.json`。

**首次GUI失败必须保留**：`.runtime/g15-connection-ordinary-gui-first-failed.log` 的13!=11为驱动把全页面aria控件算进导航，未改产品导航；首次 `.runtime/g15-connection-ordinary-window-first-failed.json` 中整个identity-client（含sessions缓存）+finance比较为false，formalMetadata true、own服务停止/listener0。首次没有逐文件before明细，不能证明该次整个内容未变，也不能以第二次新baseline掩盖首次。当前sessions `.db-shm` 的修改时间落在烟测期间，属可能解释但不足以确定首轮差异；不宣称金融/私人库已被修改或首次完全未变。收到主线停止同A后不再启动该候选。第二次绿色仅适用于上述明确25文件范围。

驱动在本聊天outside-repo visualization目录；后续已将导航选择器收窄为真实sidebar/nav及独立settings，并要求完整名称/顺序，但**此最后驱动改动未再执行**，不能冒称顺序额外回验。无截图/viewport hit-test，不放行视觉、多DPI、登录后配置/连接GUI或真实来源。没有创建新身份/系统Key、四探针、清凭据、B激活、换根、fallback或设备测试。

## 下一步与保留

G01/G03 Windows8新身份安全写入仍P0未解决。A/B及正式资料保留；首次GUI整个缓存比较未证保留，不盲重启同A修收据。真实Endpoint/模型权限/金融原件、系统新Key、OS/多DPI/安装/生产身份/长期/多端/V10均未放行。缺真实来源仅阻断来源验收，不能跳客户端实现。

下一唯一主要为G11本地图像/扫描OCR研究输入：ResearchOriginalForm/researchPdfNative/ResearchDocumentPreview仅文字层，ocr_probe尚未接普通归档。按原件SHA、提取版本/位置、本人核对候选、owner加密保存/重开闭环；以合成资料和现有系统能力验证，不自动正式研究、不联网/安装组件。阶段单编码链交接后继续总G01–G24，不因本轮局部通过结束总目标。

五入口新段置byte0，修改前快照 `.runtime/g15-connection-entry-doc-before`，旧字节后缀精确保留。回滚仅撤本轮增量，不重置前任WIP、不删schema5/诊断历史；旧软件不能直接打开已迁移库作回滚。

唯一串行后继 `01a0fbfe-76a1-7700-b8f0-39a5052d36bc` 已显式 gpt-6.1-sol/high 创建；派发前后 SQLite 原主线/前任/后继 actual 双字段一致，wait确认active/inProgress并已开始G11核对。前任停止产品源码/测试/构建，仅交接回核。workflow前/后hard_errors=[]；五入口最终byte0为已核验接续，旧原字节后缀全部PASS（suffix-final收据）。
