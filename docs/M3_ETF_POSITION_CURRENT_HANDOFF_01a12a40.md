# M3 ETF 数量/成本与覆盖审阅：限定工程及QA构建闭环

2026-10-11 17:42 +08:00；唯一writer01a12a40，ROOT01a08ba0只读协调。以完整MASTER MC00–18、11模块、G01–24、M0–M5、MC17为准，完整M3前不跳M4。原G03历史不作为当前方案。实际业务turn_context01a12a43-dfa8-72a2-9784-87dc0bcc4e94为gpt-6.1-sol/medium/never/danger-full-access，ROOT/self完整模型/权限指纹一致。

## 用户结果与实现

治理见[ETF策略ADR](ADR_M3_ETF_POSITION_POLICY_20261011.md)。原parser只接受的STK/SUMMARY/Long/单位乘数，经本人明确登记Etf、精确Conid/币种/时点及原Trade/Cash确认账户关系映射，新单条v3与覆盖比较复用原Ledger/PositionProjection数量和原账面成本，分别呈现；缺失/差异/不支持继续保留。STK或symbol不认定ETF；根本不扩parser、FundUnit、Short、非单位乘数、杠杆或交易能力。没有新账本、Schema、金融算法、校准或来源覆盖认证，完整Query仍partial。

旧无proof/v2保Stock-only审计语义；当前Stock回执继续v2，新Etf回执v3，未知版本拒绝。旧回执返回的幂等分支不改，不用parser版本冒充新历史事实。覆盖报告显式comparison_policy_version=3；单条、覆盖、恢复消费者均拒未知版本。中文数量/成本、原技术明细折叠；恢复页标明历史v2 ETF Unknown，不将其解释为当前支持失败。恢复blocked进入epoch及渲染门禁。功能审阅沿ibkr_month_parsed_source，无新常驻导航。

## 可定位分层证据

轻量总收据：`.runtime/android-identity-qa/m3-etf-01a12a40-closure.json`；全部合成DTO/日志在原受控service目录，不读取真实IBKR/凭据/金融库。

- red **21.56秒/exit101**，原公开Runtime独立ETF买入2×100+fee1，broker匹配数量2/成本201，原数量返回unknown而非matched。生产代码修改前生成真实v2 Unknown与原认证恢复包，保存 `.runtime/android-identity-qa/service/m3-etf-legacy-01a12a40`，old.json原receipt字节/sha及old.nfz/recovery.txt均为本轮合成材料，禁止外发；未手工预置旧Receipt。
- 初匹配green **43.15秒/exit0/complete/sourceStable**。最终扩展Native **17.29秒/exit0/complete**，final4收据：匹配、数量独立差异/成本独立差异、缺本地、缺来源、未映射、Short/非单位乘数、幂等冲突与伪造证券类型拒绝、新v3冷启动同命令精确回执。来源7条、本地4项、覆盖8卡六状态。
- 同一已编译EXE published-final **1.25秒/exit0/complete**，42声明输入当前匹配、依赖/特征guard及共享原bin核实；EXE **b49e6256ae46a0fb53216c7e3a1a35181a12db0fdc8f77bfbe862b8806bf4e40**，DTO **1f6eb7b1c3b2cc033719a87dcb3e06c8ca510357851693408cbc5f9248c28fe3**。清单不是完整依赖图，非手机IPC。
- 原认证旧v2恢复最终legacy-bound **1.25秒/exit0/complete/sourceStable**、42输入全匹配，同一EXE，不重复编译。原RecoveryPrepare/Confirm→冷重启明确RecoveryOpen→原Receipt/List，原字节/sha、金额/Unknown精确不变，原只读写拒绝。初legacy2虽exit0/业务断言绿，监控complete=false因缺DTO，不列为最终完整绿；补实际read/list响应后legacy-final及legacy-bound均complete=true。
- 实际DTO消费者 **10/10、0 skip，5.782235秒**：6个单条数量/成本组合、正常月档覆盖六状态/partial/折叠、三入口未知版本、owner与锁/晚回复，恢复旧v2语义精确呈现。UI使用published DTO与legacy-final实际原List响应，后续legacy-bound只补当前声明绑定，不冒称UI消费了另一个未记录文件。原单条入口相邻 **1/1、0 skip，2.5198184秒**，最终TypeScript exit0。Node每子2048、串行。
- 新ARM QA App **100.95秒**，APK **db92cf4b80c27bdd6e8ff52529575577c156238e90c50e44ee29c8e27af73eb7**／563756396字节，SO **0adaf7bcb5da20f269186a630173dbc2fca9f3c99cce4af7aaa1afa5f07ec211**。x86 **73.30秒**，APK **f72d01eab2af48568b05961a0dfd166eff3fe8e83e43e09e53cfa5579cc3edce**，SO **fa0556e2ce0eb34af57af0a18ff89e56527f2bb37c425613cab92fcbcadc61ea**。两ABIexit0/complete/sourceStable、APK内SO全SHA精确、Vite/Cargo实际观察。
- 原apksigner实际验签均 **Android Debug**／SHA **0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3**，匹配前包。这是原foundation-probe QA路径，无正式签名用户交付；旧两APK原wrapper受控保留。新binder `m3-etf-app-binding-01a12a40.json`核两ABI真实depfile，各3项dist前端编译输入一致；不称独立提取SO压缩前端字节或GUI。

## 已知红灯与资源

全部失败日志收据保留：初restore冷重启回主库而非恢复库，显式RecoveryOpen修正；FundUnit枚举驱动误大写，按原snake_case修正；同命令变mapping正确先报COMMAND_CONFLICT，驱动分别断言冲突与新命令mapping拒绝；新增DTO读取的嵌套可变借用E0499用局部变量修正。一次只读取行脚本多括号语法错，未影响产品。没有为驱动绿灯放宽生产门禁或成本算法。

ARM/x86 Tauri symlink中间错误由原脚本已有复制校验/Gradle回退成功，不改系统权限。原资源门槛Native/App6.5GiB开始/3.5停止/600秒、自有树限定，固定D缓存/offline/jobs1，Rust栈8388608仅子环境，Node2048。ARM最低可用commit9654661120、x8610657513472字节，最终Native残留[]；不控制外树、不扩heap/pagefile。

绑定时可用commit **12.81GiB**，AVD门槛12.5GiB已满足，记录avdEligible=true；本轮未启动/安装设备，不把旧资源不足当当前结论。手机正常呈现/8owner资料保真/折叠连续性/实际服务端撤销仍待ROOT安排受控实测。无connected*AndroidTest、主手机、真实IBKR/Query、旧真实v1实物、正式发行/发布或长期试用。

## 交接与未验

原1743WIP全保，新增ETF Native断言/DTO消费者/ADR/本交接4项，预计1747（以最终计数为准）；无reset/clean/stash/commit/push/新任务/子代理/外发或安全设置修改。PROJECT_STATUS短摘要修改前快照 `.runtime/android-identity-qa/m3-etf-01a12a40-project-status-before.md`。workflow HARD_ERRORS none，AGENTS长度软警告保留；最终预算以原JS门禁收据为准。

旧v2在原认证只读恢复库完成实际冷读；没有把它提升成可写主库。旧可写主库升级同命令与真实v1实物不冒称已实测；旧无proof审核路径保持原规则，新v3同命令冷读和旧2字节保真已分别证明。完整Query字段/过滤、其他资产/NAV/公司行为仍缺，完整M3/MASTER仍Active。

本主能力限定工程/QA构建收口后停止源码/测试/构建；等待ROOT官方completed/idle再协调唯一后继，不自建任务。下一优先当前新App正常手机、8owner与折叠连续性（启动前重新测量资源、按原AVD所有权/生命周期规则），或真正Query完整证明/其他资产缺口，不重复本ETF绿例。回滚见ADR，保留原账务、旧冻结与认证包。

## ROOT 下一阶段可靠入口（只路由，本轮未执行）

- 最新GlobalMemoryStatusEx：**2026-10-11 17:48:09.567344 +08:00**，可用commit **13501911040字节／12.57GiB**，门槛13421772800字节／12.5GiB，eligible=true；轻量收据 `.runtime/android-identity-qa/m3-etf-01a12a40-resource-close.json`。这是瞬时样本，启动前必须再测；binder较早样本12.81GiB同样只代表当时。没有设备操作。
- AVD权威规则 `docs/ANDROID_QA_RUNTIME_POLICY.md`：既有 **NanfengZhitou_Fold_API35 / emulator-5580 / D:/CodexBuildCache/nanfeng-zhitou-avd**，RAM4096、heap576，明确 `-no-snapshot-load -no-snapshot-save`；不得新建/wipe/迁移/切系统镜像或默认Quick Boot。名称与路径由当前规则和原启动驱动交叉核实，不冒称本轮新qemu参数验收。
- 原可复用资源/安装资格：`.runtime/android-identity-qa/m3-current-app-avd-preflight-01a12996.py`（只读preflight，当前硬编码旧App收据需沿原编排绑定本轮x86收据）；原启动 `m3-market-start-avd-01a1238e.ps1`；正常App单次启动/冷启/inner/outer折叠 `m3-market-device-01a1238e.py`。只列路径，没有运行或新写整套设备驱动；原先固定收据标签已占用，下一owner复用时必须唯一标签，不覆盖旧证据。
- 八owner连续性：`m3-market-owner-01a1238e.py`→原 `m3-owner-baseline-01a12129.py`，类别 **collections / finance / private / ordinary / broker / guest / ai / configuration**，阶段before/installed/cold；原比较 `m3-owner-compare-01a1238e.py`、允许差异分类 `m3-owner-classify-01a1238e.py`。金融投影观察时钟的允许差异不替代其余owner精确保真；不能把空资料当新基线。
- 历史路径说明 `docs/M3_PDF_DEVICE_CURRENT_HANDOFF_01a12129.md`；其中历史PID/内屏/安装状态不当当前事实。当前两ABI产物、签名及前端实际编译输入以本交接前段和 `m3-etf-app-binding-01a12a40.json` 为准，不能借旧App运行证明新源码。

最终现场 **1747 WIP**，PROJECT_STATUS **5986字节**，原1743全部保留；cargo/rustc/原合同EXE/qemu当前计数0。最终原JS门禁 **52.06%／有效283602／2轮／OK**；workflow最终HARD_ERRORS none。轻量收据与状态/ADR/交接已回核，之后停止源码/测试/构建，不开启下一业务或设备。
