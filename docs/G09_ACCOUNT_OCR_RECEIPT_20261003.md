# G09 账户原件 OCR 与逐格式保存收据

2026-10-03；唯一编码者 `01a0ff74-26e1-7aa2-ba19-51633f771fd6`；MC-05/09/10/12/13。[授权决策](ADR_G09_ACCOUNT_OCR_SCOPE_20261003.md)。延续首份账户原件文本阶段；**G09 与 G01–G24 总目标未完整**。

新账户不用确认基金身份即可准备本地 PNG/JPEG、扫描 PDF、DOCX 主文档或 PDF 文字层原件。账户 Native 路由使用完整真实账户 scope，并共用原有 OCR/扫描/方向引擎；旧 ResearchScope、研究事实、账户原件容器与 schema5 保持。账户与研究候选不互串。身份锁定、lease、范围或配置变化拒迟到结果；读取/选择/保存仍重核。保存核对原字节 SHA 和完整 reviewed 候选，拒伪造元数据、错 token、未选择全部扫描页方向及只读恢复写入。

相邻旧 `FundOriginalArchive` 曾缺少本次候选门禁，本轮补上：最新 profile/file 推导真实研究 scope、会话/完整候选/原字节 SHA 均校验。有效研究候选可保存，账户候选、无候选、变 token 与锁定后旧候选拒绝；已保存原件仍可正常读回。表单 building 和候选请求共同锁住父 FundPanel 写操作，覆盖 Native 返回之后的前台完整性校验；不确定保存保持精确重读。

| 本轮证据 | 实际范围 |
|---|---|
| `.runtime/g09-account-ocr-native-final.log` | 5/5、零 ignored、11.72s；认证 facade + 锁外 run；五格式保存/幂等/重开/新空 Keys 只读恢复；方向未决与逐页完整选择；锁定/lease/只读/配置版本/新账户范围失效；异 owner、旧 token、变字节/元数据和跨账户研究候选拒绝；旧基金上传候选门禁相邻 |
| `.runtime/g09-account-ocr-native-snapshot.json` | DOCX、PDF文字层、PNG、JPEG、扫描 PDF 五份完整原件及真实 Native 合成账户 scope/基金 view；五格式保存前后基金 view 不变，零基金来源 |
| `.runtime/g09-account-pdf-direction-native-snapshot.json` | 本轮真实账户授权冻结的 unresolved/第一页选择/完整两页选择/已保存原件，供正常前台候选读取与方向映射验证 |
| `.runtime/g09-account-ocr-dom-final.log` | 29/29、零 skip、40249.3864ms；账户原件正常表单消费 Native 字节/候选，精确回读后解除锁定；账户 PDF 两页方向真实请求映射、换账户丢弃迟到结果；正常 FundPanel 在识别和前台校验时配置/账户/导入写控件全部禁用；相邻原件上传、手工关联、基金草稿、结算恢复、研究草稿/图像/PDF方向保持 |
| `.runtime/g09-account-ocr-ts-final.log` | 最终 tsc --noEmit exit0；每个 Node 子进程2048MiB、单组 concurrency1 |
| `.runtime/g09-account-ocr-check.log` | Native check --tests exit0；最终 Native 测试重新编译本轮 Rust，固定 D 缓存/jobs1/stack8388608/testthreads1 |

格式证据边界：DOCX由现有前台真实解析821字节合成主文档；PDF文字层通过当前打包 parser 的原生隔离进程本轮重新提取并断言独立预期正文；PNG/JPEG本轮直接调用 Windows 本地引擎。扫描与逐页自动方向复用前轮实际 worker 冻结结果，在本轮账户授权链重新校验、换本次 token、本人选择并持久化；不冒本轮重新执行扫描 worker 或完整 Tauri 账号 WebView。没有真实金融资料/本人登录/正式账户操作。

失败日志保留：格式清单脚本的 Node crypto 只读属性/URL中文路径未解码，以及无 Tauri 时直接调用 PDF Native 提取失败，修正测试生成方式，PDF改走真实原生隔离 parser；账户重配测试误改永久别名，保持真实别名后验证配置版本；错 owner 请求已清候选，测试重新识别后继续；DOM首轮提前改UTC撤销未完成读取，第二轮等待封在同一act阻止中间渲染，第三轮缺保存后的精确读取响应触发正确不确定锁定。修正有界逐次act/明确完成状态和完整回读 fixture，不放宽产品门禁；父锁定延伸到整个 building 是产品补强。第四轮10/10与最终含正常父面板29/29才是通过。

普通 Release `.runtime/g09-account-ocr-release.log` exit0，2m07s；当前收据 `.runtime/windows-release-build.json` EXE SHA `4A8F763807409220EE1D24D4BFD70AD3F8B431D49AB3AAA3F61D898EF4217401`，resources SHA `852C6E1974B6474EE2EFC4CCA8056437F7623FDDD9C28C8AE567947E4062E9B5`。仅有 OpenSSL PDB/Cargo 相邻警告，没有构建失败。隔离 GUI 首次失败：`.runtime/g09-account-ocr-guest.log`、`g09-account-ocr-guest-window.json`，新空根 `.runtime/g09-account-ocr-guest-01a0ff74/data`，普通程序进程156872退出、title空/handle0，finally回收后监听0；无登录/激活/probe。**未证明本轮GUI成功**，下一先查候选根所有权校验与启动退出原因，禁止sleep重绿或复开旧身份A。25 protected SHA、四正式根330元数据最终仍零差（`g09-account-ocr-protection.log`）；tracked WIP205、删除0。无 subagent、worktree、reset/clean、整树缓存复制、正式凭据/数据/设备/生产发布。

下一：查明本轮访客启动失败并验证当前普通 EXE 真实窗口；回总审计 G09 声明格式、精度/舍入、导入校准与 G24 逐模块分层证据，继续完整 G01–G24。启动/阶段/接续实时重核原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac` 实际模型，不固定本轮模型或依赖默认。context_gate68.02%停止全部产品源码、测试、构建与GUI，仅文档与唯一串行接续。
