# M3 已解析来源全体持仓覆盖审阅：限定闭环完成，完整账户与手机仍待验

2026-10-11；ROOT01a08ba0只读协调，writer01a12a22唯一业务执行。实际turn_context01a12a23-01ae-7712-8e5b-036bcb22c513为gpt-6.1-sol/medium/never/danger-full-access；ROOT/self完整权限指纹一致。原1738WIP保留；不reset/clean/stash/commit/push/外发/真实资料或凭据操作。完整MASTER MC00–18、11模块、G01–24、M0–M5、MC17保持，M3前不跳M4。

## 用户结果与责任

治理见[覆盖审阅ADR](ADR_M3_POSITION_COVERAGE_REVIEW_20261011.md)。原单条matched不能发现漏来源/漏本地。新公开Finance broker_position_coverage经原source/owner/grant，核原Trade/Cash确认账户关系、原币和报告时点；从原Raw/解析枚举来源，原Ledger.read_at/PositionProjection枚举本地非零持仓。逐卡保留数量和成本分别状态，以及已匹配、差异、缺本地、缺来源覆盖、未映射、暂不支持与原因。

同一Conid/同币不能重复映射，多个映射不能指向同一本地catalog/instrument；稳定证券必须是本人已登记原件，不能按symbol猜测。跨币来源计数明确排除；历史已经清零的数量/成本不算遗漏。交易日与已交收数量分开，未交收时已交收成本保持待补。

原parser只接受的STK/SUMMARY范围没有扩大：Short/乘数等已解析行诚实标不支持；非STK/非SUMMARY整段解析拒绝保持，不能声称逐条呈现被拒绝基金等。没有可信Query完整字段/过滤证据，source_scope_complete始终false、总体partial。包括全部可比行一致或空段仍不能认证完整账户；缺来源覆盖只指此原件未覆盖，不断言真实漏报/零仓位。

正常月档解析入口增加低频“来源全体持仓与本地覆盖审阅”，空段仍可进入；保留单条/历史/恢复。主文案“部分核对／账户范围待认证”，数量/成本显示已一致、有差异、待补，口径中文；完整原结果默认折叠。owner/source/Raw或范围变化清空，资产锁立即隐藏，epoch丢晚回复；当前消费者拒绝complete及伪造complete+true。功能审阅沿ibkr_month_parsed_source同步，无常驻新导航。

不新增Schema、账本或第二金融模型，不持久化覆盖事实，不校准任何现金/交易/持仓，不改旧回执序列化。

## 分层验证与真实产物

总收据 `.runtime/android-identity-qa/m3-coverage-01a12a22-closure.json`。

- 公开Native业务red2：原Finance反序列化没有broker_position_coverage，24.57秒真实缺能力红灯；red首轮6.43秒私有测试辅助函数E0603只是编译红灯。修正驱动后公开原Runtime绿。
- final-native **18.21秒/exit0/complete/sourceStable**，原28声明输入，实际多证券来源→本地全部覆盖、6类状态、重复映射拒绝、历史清零、settled/trade_date、错误owner/grant、跨币排除、空段partial、原账务不变且未新增单条回执（本合成表仍0）。它不是手机IPC，也不把28项冒称包含新前台。
- 为补充当前声明绑定，用同一已编译EXE经原有界监控器运行published **1.66秒**，未重编译Rust；**38声明输入全部当前匹配**，包括新组件/消费者、正常来源入口和功能审阅。EXE SHA **831d81ff4d3ec6818b42a30931221091cad78958f041300c438604ff84bbef21**；实际DTO SHA **b6bd711be0ecf861737c56e3bee618ef2cb2927bb6dcd1c2b2485d05ab648c08**。声明清单不是完整依赖图。
- 来源所选USD5条、本地3项，另EUR1条明示范围外；新空原件实际DTO来源0条、本地3项全为缺来源覆盖，仍partial。两个口径的实际Native响应另保留于DTO，未手造Finance结果。
- published DTO正常月档入口消费者 **7/7、0 skip，5.3331441秒**：六状态、错误owner/漏行/伪造完整旗标拒绝、实际空段、资产锁及owner变化丢晚回复。原入口相邻 **1/1、0 skip，2.6862149秒**，最终TS exit0。每Node2048、test-concurrency1、串行。前台四文件hash单独在closure，正式App源码清单也含新组件/正常入口/功能审阅。
- 原serial Android QA App监控器：ARM **149.25秒**，APK **bea8d47c4c63819670bd04da82afe9c277fb8ec1bc408acdd4de4836bbb7db67**，563795220字节；SO **0ecc20fa85ac05d397c73308b7a88413a44a47d4f450693f199d63d3086f3781**。x86 **147.36秒**，APK **f73fb271573ee01f7be477d42dd13cac00de8e18ee1cdc3f8f815fb1d029b60a**，571573694字节；SO **dc0ea7cad31c496d6a6128dd6a0f5b37abd47a525a103f335e21c8d6091ca5b8**。
- 两ABI均exit0/complete/sourceStable、APK内SO全SHA精确、实际Vite/Cargo；原apksigner实际验签均 **Android Debug**，SHA **0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3**，匹配各自前包。这是原QA foundation-probe构建路径，不是普通非probeRelease或正式签名交付。旧两APK已由原wrapper在本轮受控路径保留。
- `m3-coverage-app-binding-01a12a22.json`核实际两ABI编译depfile，各index.html/JS/CSS三项一致，源码清单含新前台；不冒称独立提取SO内压缩前端字节或实际GUI。

## 红灯、资源与边界

全部失败收据保留：green2重复映射驱动用了关闭/reopen之前的旧source，原门禁正确报BROKER_MONTH_SOURCE_MISMATCH；green3驱动给同证券买卖同trade_ms，原active_at明确拒绝同时买卖不明顺序，随后只改新增合成交易为两个独立事实时点，不改生产规则/原金融事件/靠sleep。UI初次运行误用cwd取DTO，随后显式绝对路径；首轮HappyDOM控件赋值没有用原生setter，ready保持false，按原同类驱动修正；产品门禁未放宽。

ARM/x86原Tauri均报告系统不允许symlink，原android-build.ps1既有校验复制fallback后正常Gradle exit0；不改开发者模式/权限/安全配置，不把中间错误称最终失败。原监控器Native/App均6.5GiB开始/3.5停止/600秒，自有树限定，固定D缓存/offline/jobs1，Rust栈8388608临时子环境；没有第二cache/profile，Node2048。ARM最低可用commit8117981184、x86最低8030629888字节；published最低10440093696、自有峰10932224、残留[]。

App绑定时可用commit **10.96GiB**，低于原AVD **12.5GiB**。没有AVD启动/安装、主手机或connected测试；手机GUI、8owner资料保真、折叠连续性和实际服务端设备撤销均未验。没有真实IBKR Query/资料、旧v1库实物认证恢复、正式发行签名身份验签/交付、外部发布或长期试用；全账户/全资产仍不能泛化。完整M3/MASTER仍Active，未complete。

## 收口与下一步

阶段门禁 **51.84% / 有效276367 / 2轮，OK**，原JS官方父终态与只读归档哈希刷新通过；ROOT/self权限模型完整一致，workflow HARD_ERRORS none，AGENTS长度软警告保留。短状态更新在PROJECT_STATUS，修改前快照 `.runtime/android-identity-qa/m3-coverage-01a12a22-project-status-before.md`。

本主能力限定工程/QA构建收口后停止源码/构建/测试，待ROOT官方completed/idle再安排唯一后续owner；不自建任务。下一优先本界面正常手机/8owner/连续性（资源门槛达标才做）及真正Query完整范围证明/支持资产缺口；不能继续循环单条绿枚举。可靠旧v1包缺材料层暂跳，完整M3前不转M4。

最终现场1743项WIP（原1738加本轮新组件/消费者/Native断言/ADR/交接5项）全保。源码/Native EXE/DTO/前台及两ABI App编译绑定回核通过，cargo/rustc/合同EXE/qemu当前进程数0；未控制外树。PROJECT_STATUS 5621字节，workflow复核HARD_ERRORS none；之后仅返回本轮结果，不开启新业务。

回滚只撤新CoverageScope/Report用例、Native路由、来源组件/消费者及功能审阅增量；旧单条/恢复/Raw/账务全部保留。旧APK是回滚保护产物而非第二编译缓存，不清未知目录或凭据。
