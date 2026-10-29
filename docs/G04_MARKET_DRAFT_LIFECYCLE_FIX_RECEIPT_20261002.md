# G04 市场草稿保护修复与普通 Release 收据

2026-10-02；MC-00/06/09/12/13。领域负责人为市场表单，退出保护由既有 Ledger → InvestmentWorkspace 生命周期负责。本轮修复产品接线，未新增 Schema、常驻导航、真实来源或金融事实；G01–G24 未整体完成。

## 已实现与边界

MarketToolRegistry、MarketInsightPanel、MarketReviewPanel 使用既有 useJournalDraft/useId 注册，随挂载清理，隐藏模块不卸载；市场工具及线索恢复入口为 market，市场证据审阅为 holdings。身份与资料库 key 保持既有边界，没有跨人恢复草稿或新增公共 owner。

工具备注一般重读保留原输入，切页读回不能清除未知；保存时冻结原草稿与 prior，只有 owner/revision/五字段/时间/健康字段精确回执才解除未知并清草稿。未知时输入及取消、重复提交锁定，重读不吻合保持保护。脏备注不能直接切换至另一个工具覆盖输入。

线索与状态修订包括观察时间的全部可编辑字段登记为草稿；默认观察时间不产生假脏状态。写入时冻结原 draft 与已知 owner，精确字段、唯一 ID、owner、时间以及创建记录 observing 状态缺一不可。丢回包后目录无法匹配仍保留未知并禁止盲重提；一般读取不覆盖原输入，匹配后才清理。修订编辑期间不能静默切换到另一条线索。

市场证据 reason/preview/accepted 与未知结果登记到公共保护；取消预览保留 reason，精确 decision 回执或原证据历史确认才清理。未知时仅原预览的条件核对入口可读，未新增常驻按键。设置功能审阅已同步策略、入口建议与理由。A 无 positions，正常此面板挂载验收暂跳，不造持仓行情；该分支仅组件交互证据。

## 验证证据

- `MarketDraftLifecycle.interaction.mjs` 初始三项红：编辑后公共 dirty 仍 false。最终 5/5、零 skip，809.85ms，exit 0；包含保留原输入、未知切页、wrong owner/字段/状态/缺状态拒绝解除、精确读回清理、取消与证据未知保护。`.runtime/g04-market-draft-lifecycle-red.log`、`g04-market-draft-lifecycle-final.log`。
- 既有 MarketToolRegistry.contract exit 0，含 owner/revision/字段保存合同；日志 `.runtime/g04-market-tool-regression-final.log`。独立 TypeScript 检查显式 exit 0；普通构建也运行完整前端类型检查。
- InvestmentWorkspace.interaction 全量实际 95/100，5 fail，零 skip，3969.0948ms/exit 1；不能称全回归绿。失败为新基金账户选择、基金手录来源确认、account-only 组合范围、研究保存发布、冻结研究转日志。两个研究失败出现 ResearchPublicationSources undefined.map；其余断言见 `.runtime/g04-market-workspace-regression.log`。尚未定位产品与夹具责任，不称历史红或陈旧夹具，下一阶段按公开响应与最小基线定位。
- 最终普通 Native `.runtime/g04-ordinary-market-draft-final-native.log`，1/1、零 skip、22.3167477s/总22.4181209s，exit 0。普通 non-probe、11 模块、正常登录设置、同本人重登、响应窗口与服务停机确认；不是 probe/SSR 的软件替代。

Native 复用 A `.runtime/g06-candidate-native-gZQYlJ/data`，port5962，本人73afa16fa57bc14536fa39203b377ee2；normalActivation=false。密码仅读取同根受保护合成文件，不输出。B 不动。备注5、线索11、原状态修订2共18控件逐字段跨十模块相同；ownPID CloseMainWindow 弹保护→继续编辑保持；注销→保护→继续编辑准确返市场并等正常读取完成，18输入相同；正常取消备注仅卸载备注且其余保持，正常取消修订仅卸载修订且线索保持；明确注销丢弃→访客→正常关闭→同本人重登。全部11线索默认值除既有动态观察时间外精确恢复，两个编辑器无残留。前后及重登完整保存事实 deepEqual，confirmedWrites=false。

第一轮18.3463421s红在返回市场时未等 active 读取结束，value 相同、disabled 暂 true；第二轮18.3003074s红为驱动取消表单后 controls() 对 null 仍 querySelectorAll。只修驱动时序及已明确取消的空表单采样，未放松跨页18项和取消后的其余字段断言。第三轮旧构建804938AA绿24.6509191s；收口新增缺状态严格校验后重编并以最终构建再绿，旧日志保留。

## 构建与保护

仅既有 D:/CodexBuildCache/nanfeng-zhitou-target 的 Release profile，scripts/app.ps1 -Mode release；开始 C 余约87GB/D余482GB，目标输出无运行 App；临时 RUST_MIN_STACK=8388608、每 Node/子进程2048，finally 恢复。最终16.29s Finished。普通 schema2 EXE SHA93FF05BBCF174C4B654BA3B7CABEC6AF6D2C23D1DB24A484104EC94A7A2081A1，资源530FA0602FEE5556C5FD4292447E31C30AF31C3460AFCB27E20E43494B502700；收据 `.runtime/windows-release-build.json`，最终独立重新算指纹吻合。HEAD53fa319892676a462533cde44be0b2b1c0b68fde/dirty，如实注入全部 probe false。不称现有旧 NSIS 为新构建安装包，没有安装或外发。

`.runtime/g04-market-draft-independent-final-verification.json` 独立 Python 对比本轮 before 与旧市场诊断 before：account/securities/files/research/valuation/journal/review/meeting/market 九域全部逐字段相同；只使用既有读取时钟排除合同，不冒称全库所有表。

跨日现场 PID129372、Node2244 和17365监听均不存在，前后保护收据为 observedAbsent=true，未重新启动旧正式环境。正式默认目录当前重新取基线330/metadata5526ca84f32b4fa50a95bbfb25a9b4c1693f9ac6999252507f5dfde185273f96，与结束精确一致；仅 size/mtime元数据，不读取正式 DB 正文。候选 App/其 Node 残留0，serviceStopped=true。全部既有WIP保留，开始795汇总/860-uall，收口前798/863；计数差异不当作丢失。

原主线01a08ba0-6c5c-7be1-939c-23b22d970eac与本线程01a0fb0d-f05d-7681-a8fc-102a079662da，SQLite只读实际均gpt-6.1-sol/medium。单编码链，无子代理/worktree/reset/clean/缓存复制。

## 下一步与回滚

本族限定放行，不整体放行G04/G01–G24。下一主要增量先定位上述5个工作区回归红，优先新基金账户选择的精确回执；先核真实公开合同/fixture/最小基线，不能吞未知字段、放宽断言或制造来源。已有普通市场/来源/金融/会议/研究/估值保存主链不重复，不扩通知/恢复边角。

B/新密钥CredWriteW8、G15/G20真实Endpoint凭据、有效成交/卖后/基金/行情/FX来源不足暂跳；OS鼠键/对话框/多DPI/安装/生产身份/长期及全未知矩阵仍未验。禁止真实资料凭据设备变更、connectedAndroidTest、外发和全局规则/记忆修改。

回滚只逆补本轮市场三个组件、JournalDraftState.page、功能审阅条目及新增测试/Native模式，不回滚已有WIP或金融事实。动态文档原字节快照 `.runtime/g04-market-draft-final-doc-before`；历史诊断模块未改。

阶段交接：最终799汇总/864-uall WIP保留；workflow hard_errors=[]，精确context_gate58.58%OK。主要目标由本市场修复转工作区5红定位，非raw tokens触发。唯一后继01a0fb20-3365-7bc1-9c00-dd2f13ca6dfb显式gpt-6.1-sol/medium创建，SQLite原主线/本线程/后继实际一致，wait_threads确认active/inProgress且已开始新基金账户回执核验。前继停止源码/测试/构建，仅交接回核；整体G01–G24开发继续。
