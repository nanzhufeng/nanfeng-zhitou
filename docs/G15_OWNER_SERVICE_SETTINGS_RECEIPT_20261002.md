# G15 按身份持久化服务设置与独立入口收据

2026-10-02；MC-07/09/12/13。唯一 checkout `C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou`，本聊天 `01a0fbaf-fd30-7b53-a0f7-cc1082756d3f`，原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。启动与验证阶段 SQLite 只读 actual 双方均 `gpt-6.1-sol/high`。起始825汇总WIP保留，无子代理/reset/clean/整缓存复制。

**当前设置从页面 drafts 变为本人加密工作区中独立版本的长期配置；服务设置不再要求先选择证券或估值，AI关闭可只读回显。客户端合同通过，普通Windows已有隔离身份的只读设置烟测通过；真实系统新Key写入、保存配置完整GUI与真实供应商来源仍未验，G15/G20及G01–G24不能整体放行。**

## 负责层与行为

- `ai_service_settings` 属于身份私有工作区，独立迁移4/Settings revision/CAS，和WorkspacePreferences V4、账本及冻结AI任务分别负责。只保存固定职责/显示模型、provider/HTTPS Endpoint/实际model ID/Configured与凭据引用；原Key、原请求、原响应、绝对文件路径均没有存储字段。旧偏好保存和AI开关变动不覆盖服务设置。旧工作区迁移默认空配置，AI保持关闭。
- 保存与读取先复核当前key/access_id、本人工作区；恢复审阅工作区拒绝当前服务配置操作。保存另外要求AI启用，验证owner/provider/id/version、职责组合、重复职责和HTTPS URL；通过现有Windows凭据库只读加载每个引用后才保存。加载失败用固定安全错误，不能宣称连接已验证；不外发、不生成attempt。设置冲突、未知格式/版本拒绝覆盖；更新不改变既有task/attempt。
- URL复用当前锁文件已有 `url 2.5.8` 的解析器为存储的直接依赖，与Native实际传输边界共同检查。非法authority、空host、无效port、HTTP、userinfo、query等拒绝；配置完整只称Configured，连接状态仍未验证。
- `ServiceSettingsContext` 绑定owner工作区和会话lease。页面回读后按领域route的role/display_model选择配置；模式/风险切换不删除其他职责设置，提交合并并带expected revision。关闭/重开回显，不从旧任务倒推出当前设置。改Key清当前引用与预览，Key请求前清除secret；凭据保存与设置保存有分别说明。
- 设置页中既有AiPanel增加独立的服务设置折叠，零证券/零估值时可达；AI关闭时禁改配置/保存Key但保留当前设置回显与状态。恢复只读状态仍不开放当前设置。任务创建只选当前配置并另行确认冻结，发送另行授权；未配置不能创建external任务。
- AiPanel用mounted/generation/session scope拒绝真正unmount和换会话后的迟到ai_prepare。`AiSendCancel` 支持可选token；迟到/卸载回执按原token取消，不能清除同lease后来创建的新pending。旧无token取消保留兼容及显式全取消行为，没有新增收费attempt。
- 功能审阅同步新增本项现有入口、保留建议和当前未验边界。

## 本轮定向证据

| 层 | 本轮结果与证据 | 边界 |
|---|---|---|
| 前端行为 | `.runtime/g15-settings-ui-final.log`，8/8，零skip，5573.0134ms | HappyDOM/mock；覆盖零证券零估值独立入口、AIoff回显、owner/重挂/职责保留/CAS失败、Key/StrictMode、旧新token竞态、真正unmount与换会话迟到拒绝；不是普通GUI完整旅程 |
| 私有存储 | `.runtime/g15-settings-storage-green.log`，新2/2，0.33s | 内存KeyRepository+隔离SQLCipher；A关库重开、B空配置/拒A引用、旧revision、旧偏好不覆盖、非法URL、未知字段、旧schema3迁移和未知version拒覆盖；不是Windows凭据证明 |
| Native设置 | `.runtime/g15-settings-native.log`，新1/1，0.67s | 内存ProviderKeyRepository；lease/owner/引用不可读/AIoff写门禁、关闭时读回，以及更新后冻结task/facts精确不变；15编译warnings保留 |
| Native取消 | `.runtime/g15-settings-token-cancel.log`，新1/1，0.63s | 同lease两preview，取消旧token仍保留新pending，精确取消新token后无attempt；没有复跑旧5发送或旧9HTTP链 |
| TypeScript | `.runtime/g15-settings-typescript.log` exit0；最终Release再次执行TS/Vite | 只说明编译，不证明真实来源 |

首次storage编译红为专用数据库borrow接口缺mut，已修正；随后全target编译发现旧合成Create夹具缺前轮新增external字段，补显式None，没有改变产品旧任务行为。首次存储行为1/2的红为夹具先切B再取A offline grant，正常switch-out正确拒绝；调整夹具顺序并保留旧授权失效断言，产品权限未放宽。不能将这些编译/夹具红包装为产品存储或身份漏洞。

## 普通 Release 与真实窗口

最终 `.runtime/g15-settings-ordinary-release-final.log`：`scripts/app.ps1 -Mode release` exit0，Rust27.51s，包含前端TS/Vite及同版资源暂存。固定缓存 `D:/CodexBuildCache/nanfeng-zhitou-target`；前次构建前C79.11GiB/D435.33GiB可用、目标进程0。Node各进程2048、Rust临时jobs1/stack8388608/testthreads1均finally恢复。已有PDB/OpenSSL相关警告保留。中间017772C4构建被后续独立入口修正替代，不能用它作最终软件证据。

最终schema2普通收据 `.runtime/windows-release-build.json`：EXE SHA `4CEB4DB5833E9A5A7F9B2F04F63A3A0E0744AD85EDDA2F2DA9DBA62D8E9362BD`；resources SHA `7B1F7695E1F3B4FE73D681F3B5413C85450290DD5F9BB3B3CFB8D36D9C17F699`。实际嵌入commit `53fa319892676a462533cde44be0b2b1c0b68fde`，sourceState dirty，不宣称干净发布。

`.runtime/g15-settings-ordinary-gui.log`、`ordinary-window.json`、`ordinary-page.json`：真实普通EXE PID150828，标题“南枫智投 · 普通候选”、Responding true。复用已存在隔离A `g06-candidate-native-gZQYlJ/data` / 5962正常GUI登录，不建新身份；WebView调试14589，960×760，11导航。点击设置及两个现有summary后，独立配置DOM可见、没有选择证券/估值、没有创建区前提；实际AI关闭，配置未配置/连接未验证，字段禁用、Key为空、零console error/exception。所有probe能力false，普通identity/ledger能力true。

这是DOM/layout烟测；未截图、未做遮挡/视口hit-test，不放行视觉或多DPI。既有A目录有旧证券，实际证明的是“未选择任何证券/估值也可打开”；真正零catalog/零valuation由前端mock合同证明，未改A目录catalog。没有Key写入、配置保存或真实provider外发，不能冒称完整配置保存GUI成功。HTML document.title仍为工程验证标题，真实原生WindowTitle另已核验，不混同两者。

正常CloseMainWindow退出；助手PID105040归属本EXE、WindowHandle0，服务与5962/14589均停止。A金融文件hash不变、正式资料metadata快照不变。受保护进程检查未发现变更；旧PID129372本轮没有存在证明，driver在before不存在时也返回protectedProcessUnchanged=true，不能据此说旧正式进程仍在；本轮未启动正式环境。没有执行凭据四探针、cmdkey清理、B激活、换根或明文fallback。QA驱动位于本聊天outside-repo visualization目录，不含真实凭据；读取的仅是既有A受保护目录中的合成测试密码，不输出它。

## 保留与下一步

Windows新身份系统Key写入error8仍P0；真实Endpoint/权限/金融原件/生产身份/OS多DPI/安装升级/长期/多端/V10未放行。另有G15客户端主代码缺口：当前没有独立connection_test入口，也没有版本绑定的连接能力回执存储；不能将它只写成缺Endpoint的来源验收。缺真实来源只阻断相应来源验收，不阻断未实现的客户端主能力。

下一唯一主要为G15显式授权的安全连接测试与版本绑定能力回执：先核审计47/112、现有配置/凭据/单次HTTP合同，用本人确认的最小合成资料、默认未勾选外发门槛，复核owner/lease/AI启用/readonly/精确配置版本后才允许一次调用。验证实际返回model ID、错误分类及安全元数据回执；配置/ref/会话变动与迟到结果不能套用旧“已验证”。未调用/未知/失败/已核验响应分层，历史响应不等当前可调用性，费用未知不当零。继续用自有loopback和内存ProviderKeyRepository验客户端合同，不请求真实provider或系统写入。不重复已有G15绿链或旧HTTP5/9。

后续G11本地图像/扫描OCR仍有明确客户端代码缺口：当前ResearchOriginalForm、researchPdfNative与ResearchDocumentPreview只支持文字层、扫描/OCR未评估；ocr_probe未接普通研究归档。之后按原件SHA/版本化提取位置/本人核对候选/同owner加密归档与重开推进；不能以缺真实金融来源跳过代码，也不能自动变正式研究。

五入口修改前字节快照 `.runtime/g15-settings-entry-doc-before`。回滚只撤本轮源码/入口增量，保留前任WIP；新schema4已打开的工作区不直接降级旧软件或删表，迁移/恢复另按加密库合同核验。总G01–G24仍未完成。
