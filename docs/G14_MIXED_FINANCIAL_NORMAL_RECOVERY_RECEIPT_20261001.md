# G14 混合金融事实：同包正常备份、只读恢复、重登与返回

唯一串行后继01a0f477-8f03-7083-87b2-42dd5d524927已显式model=gpt-6.1-sol/thinking=medium创建；只读SQLite回核后继与原主线均gpt-6.1-sol/medium，wait_threads确认active/inProgress并已开始模型/交接/G10只读核验。本聊天此前停止源码/测试/构建，只补本文档回核。创建前725项WIP；最终阶段context67.69%WARN，工作流审计HARD_ERRORS none，既有全局AGENTS软超限与Skill元数据警告在本轮范围外。旧next3667B原字节归档docs/archive/next-codex-prompt-20261001-01a0f461-before-g14-mixed.md，SHA63DC4838F4F41283C74F0CAB259F2B9FB62008DE13282C52F49FECE9FCE82D02。

2026-10-01，任务01a0f461-f1be-7773-a471-b73142d5c034。原主线01a08ba0-6c5c-7be1-939c-23b22d970eac与本聊天只读SQLite核实际均gpt-6.1-sol/medium。HEAD53fa319/codex/v00-foundation不变，722项起始WIP保留。本阶段完成限定合成主能力，不放行整体G14或G01–G24。

MC-00/03/04/09/12/13：Security拥有备份与恢复身份门禁，Ledger拥有现金/成交/定存，Fund拥有声明与期初确认，Research/Valuation拥有事实与正式版本。只用新隔离身份和现有正常控件；研究原件/证据/候选前置沿用显式合成模板，非真实原件或凭据。无新常驻按钮、金融算法、迁移、正式库变更或发布。

## 用户结果与产品修复

同一账本含正常合成CSV确认的AAPL成交、人工现金、定存、基金抄录与独立期初确认、正式Thesis和正常DCF发布。正常设置创建一份加密包，选择该包、输入仅内存持有的合成恢复材料、预检、本人勾选确认，打开随机新目录的只读恢复库。随后完整读回受测核心对象及正常页面来源，CloseMainWindow正常关窗、同身份重登、从列表重新打开同一个恢复location再精确读回，最后返回原可写location并读回。

首次产品红灯证明恢复库的`term_deposit_read`被身份门禁误判为写操作。`ledger.rs`处理只调用`term_deposits`及`read`，无事实写入。`identity_client.rs`仅将`TermDepositRead`加入两个恢复只读分类及待确认上下文的读取分类。没有放宽全enum、登记、修订、结清或身份验证。设置功能审阅同步说明定存读取入口与写入限制。

## 独立基线与读回范围

- 证券一笔2股、账面成本201 USD（正常合成CSV）；期初1000 USD，定存出资现金-100，计算现金独立`1000-201-100=699`，现金事实余额900。定存本金100，原合同正文无提供利率，保持原始含义，不估算利息。
- 独立基金账户一条已确认抄录声明，10份、NAV2 CNY；本人另确认期初10份、账面成本18 CNY。完整平台/账户/原声明及来源、期初候选/确认事实、生命周期和投影逐字段比较，不把声明份额冒称持仓。
- 完整现金事件、成交、账户、证券目录、导入来源位置与来源字节、定存合同与现金引用、研究facts/问题/正式Thesis、估值facts/计算/正式发布/冻结引用完整比较。DCF完整九格、净现金20、稀释股数10、可见冻结来源全文/quote/原件及证据独立SHA继承正常DCF读取验证；第一次、重登恢复、返回原库均读取同一正式版本。
- 备份后原库正常追加一条+7 USD、同业务时点明确顺序2的现金事实。恢复库始终等于备份时699/900基线；原库返回后等于显式新增后的706/907基线，其余受测对象保持。此区分证明没有以活动原库冒充所选包或只读恢复库。
- 精确比较仅排除代码明确生成的查询时间：Snapshot.as_of_ms、fund_orders_view.at_ms；证券持仓与基金持仓投影的as_of_ms及纳入该时间的input_fingerprint；研究即时report.request.as_of_ms及依此生成的report.input_fingerprint。每个被排除时钟仍核合法整数，投影/报告指纹核64位十六进制；其他字段完整比较。保存事实的时间/指纹、正式版本/冻结指纹及全文全部保留，不递归删除同名字段。依据`position_projection.rs`、`fund_position_projection.rs`和`research.rs`的指纹输入合同。

恢复后及重登后各执行一次公开`term_deposit_open`写请求，均得到精确只读拒绝；随即全对象读取相等。正常组合“刷新存款与现金”、定存原合同正文、基金只读页面、估值正式来源可读；恢复基金配置输入不存在，返回原库后重新存在。写入拒绝没有代替正常读取。

## 实际证据

- `.runtime/g14-mixed-native-final.log`：exact主能力1/1、0skip、0fail；业务75327.4798ms，总79476.7556ms。含明确固定45秒节奏停顿，不能表述成未停顿性能结果。
- 身份服务生产门禁保持每60秒120个POST；在线金融请求仍核身份。密集验收在旧`g14-mixed-native-dcf-read.log`返回原库时触发RATE_LIMITED并失效锁定，不宣称该红灯已修复限流策略。最终驱动仅在首次恢复读取后固定停45秒，再正常关闭/登录，不自动重试业务请求、不扩大就绪超时、不清rate表/改生产limit。最终运行中只读SQLite抽查global窗口计数3，服务自行按原窗口换周期。
- 完整App `.runtime/g14-mixed-debug-final-build.log` exit0，Rust15.41秒；SHA256 `0566E71B78060F61D7FA600CB722B86B4AD1EC4F8570F5C4837183070A512C94`，包含TS/Vite和完整Debug EXE。前中间构建`g14-mixed-debug-build.log`Rust18.15秒，非最终证据。固定D缓存/tmp，构建与GUI串行，环境finally恢复，Rust8388608，每Node2048。
- `.runtime/g14-mixed-term-frontend.log`3/3、`.runtime/g14-mixed-recovery-frontend.log`1/1，零skip。首次邻项命令日志路径多写一层，重定向失败且测试未启动，已纠正路径；不是测试红灯。
- `mixed-recovery-native-probe.mjs`、主驱动语法核验通过。复用DCF公开只读验证，驱动在只读页面等待正式版本而非不存在的候选选择器。

失败日志全部保留：initial为独立research_view漏thesis_id；selection为两现金事件同时间顺序1冲突；order为真实定存只读读取被拒；readonly为上述即时投影查询时间/时间相关指纹比较误报；projections为DCF驱动等只读页不存在的候选字段；dcf-read为密集验收触发真实身份限流。各按具体边界修复，未更改金融算法或增超时。

DOM正常控件激活不是OS鼠标/键盘，文件change注入合成File不是OS文件对话框。无截图视觉QA、真实资料、原库缺失、异机、真实恢复材料/遗失、正式安装升级或发布证据。`original_library_unchanged`含义仅为返回原location后受测语义对象符合备份后明确新增基线，不是全库密文逐字相等或全金融域放行。

## 接续

主要能力完成后本聊天停止源码/测试/构建，仅完成文档与唯一串行同模型接续。下一优先核G10基金/定存与证券现金混合组合范围正常汇总/来源/冻结主链，先核旧G10完整收据；若已完整绿则转真正主要余项。不得重跑本G14或已绿G07/G13/G18/G17及简单两端XIRR边角。缺真实行情/凭据/原件分支暂跳不算完成，Unknown保持，不用合成证据宣称真实账本验收。
