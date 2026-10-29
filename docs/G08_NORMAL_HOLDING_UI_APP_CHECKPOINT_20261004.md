# G08 正常持仓来源：完整 Native、正常表单、报告来源和当前普通 App

2026-10-04；唯一串行编码者 01a10725-6d84-71b1-835e-5d3a1b98c24f，原主线 01a08ba0-6c5c-7be1-939c-23b22d970eac。前任 ready=true 后接管；启动及构建阶段真实 env 双 ID 门禁均 gpt-6.1-sol/medium、exit0/targetVerified。MC-00/05/06/09/12/13，Import/Ledger 拥有来源、映射和比较，UI 只呈现。完整 G08 真实来源及 G01–G24 未完成；本检查点仅记录本阶段本地工程证据。

## 原红灯、修复与实际全链

完整读取前任 G08_NATIVE_CHECKPOINT、G18 正常 UI/App、原完整24行、串行图、MC和三入口 byte0窄片段，前任22新证据零差。原 native01–09/五单请求栈诊断日志及源码WIP全保。前任证券及持仓路由接既有 narrow 的产品修复保留，未增加栈或绕过公开 Runtime。早期“9输入”交接已纠正：native09实际8输入，最终亦8。

原 Snapshot helper 仅匹配顶层时点不充分。实际 core::position_projection::project_at 的 v2 指纹包括业务时点、known和完整可见输入；storage::read 调 read_at(now,now)，local_ledger_view按原catalog/instrument分组后调用该公开算法。helper以seeded全部原成交按actual当前as_of/known重算所有PositionProjection，再完整Snapshot bytes比较，现金/原成交/来源绑定/证券等全部保持；不删除字段，不复制actual fingerprint，不改生产算法/Read协议或实际wire。native10因命令参数下标错误未运行；native11真正1/1零ignored0.73s，首次完成锁Offline、公开备份材料仅内存、同device/Keys RecoveryPrepare/Confirm只读、拒归档/比较、再次锁Offline/List/Open完整来源与报告恢复。

新增9条窄路由wrong-owner/stalelease/锁/denied/cache revoked门禁，及最小公开证券定义合同，adjacent01为3/3零ignored1.27s。为完整恢复读取补HoldingReports和ActivityCashMapping全对象核对及DefineSecurity拒写：native12编译私有DTO字段E0616，改公开serde值核对；native13真实2/3红于恢复映射查询被遗漏只读分类。曾错误按旧分类改为拒绝预期，native14为中间3/3，不能作为完整映射恢复放行证据。后核financial_files::activity_cash_mapping只读owner约束的已确认映射；最小产品修复仅将其加入既有narrow readonly分类及settlement-context纯读取分类，恢复原完整映射断言，不放宽所有者/lease/锁/撤销/归档/比较/定义证券写权限。

最终 **native15：3/3、0failed、0ignored、1.28s、exit0，release lib29.77s**。同Runtime独立期初1000/规范成交2×100+费1/line8确认存款5，cash804/唯一成交1/数量2/成本201；活动归档原raw/SHA/line10 quantity3，同ID重试、本人完整范围和精确ABC/XNAS/USD映射→真实unknown整体/数量2−3=-1/成本unknown；Flex原SUMMARY Conid123/数量2/成本201→matched。两来源/两个完整报告历史、原FileSource、Snapshot在正常重开/同Keys只读恢复/再次重开全对象核对；四持仓读路由和现金归属映射在恢复可读，DefineSecurity/HoldingArchive/FromFile/Compare全部拒写。g08-holding-actual-02.json/binding02提自native15原log，**36实际Response wire、8原JSON→实际Request Deserialize/send输入**，日志SHA/bytes绑定；不记录Keys或恢复包/材料。actual01/native11和全部旧失败日志保留，最终UI只消费actual02。

## 正常入口与报告展示

新HoldingNormalNative.interaction.mjs用原FileFlow“选择IBKR中文活动报表只读归档”选择actual原字节→精确整个file_archive_activity原JSON→实际原回包→原“使用此归档核对持仓”回调完整FileSummary；原HoldingsFlow交接截止/UTC偏移→完整FromFile原输入、实际现金归属读取、完整范围checkbox默认false/手动确认、原line10精确上市线/TradeDate/成本禁选/本人依据→整个Compare原JSON一致。Flex走真实原CSV选择/摘要→完整Archive原输入，再本人账户/完整范围/line2映射/口径/默认false成本声明/依据→第二整个Compare原输入。正常重复提交禁用，历史保两报告，不无条件stub回包，错请求归集失败。

ui01红于报告身份不可读，ui02行为红明确缺数量/成本差额。原Report最小补差额标签“本地−来源”、后端原account/listing、原报告ID/来源ID、原口径/完整范围/映射/成本声明/本人依据/源截止及known UTC（保毫秒）、解析版本和原来源行/问题；仍用原表格与低频details，不加常驻按钮、不拿大JSON代替业务内容。unknown成本显示未知。前端Row补account/listing为兼容旧对象的可选字段。ui03测试只截秒误对实际known毫秒，修测试期待保持真实精度。ui04实际01与旧HoldingsFlow为19/19；ui05加入实际FileFlow交接和完整原行后55/55；tsc01 exit0。

最终actual02的ui07为54/55，Flex上传仅setTimeout0不足等待真实异步摘要和回执，尚未出现账户控件；不冒旧actual01绿为最终。仅修测试为有界条件等待实际source控件，不增加全局期限/堆上限，不改产品。**最终ui08：55/55、0skip、20682.7662ms**，含原FileFlow/HoldingsFlow全部既有失联、精确分页、归属、时区、迟到/竞态和确认断言；三恢复状态实际完整报告与来源可读、无input/select，actual全对象相等。Node2048单进程concurrency1，无内存/超时警告。设置功能审阅新增持仓来源差额与核对依据独立行，说明去留/原低频入口/理由及真实层限制。

## 当前普通 App 与保护

旧before-g08-holding-01/02均保留，测试源码变动使旧快照不得绑定新EXE。app01虽build成功F7B47AF1但运行期间测试输入变化，**未绑定/未运行验收**。最终稳定before03为824source_inputs；app02固定D/cache scripts/app.ps1 -Mode release/jobs1/stack8388608/finally、Rust32.73s、exit0。binding03逐项零差；最终EXE **84A6FFEBD6D1BFAF320F631353C88939E040579C7B47343FE3F323B2D160D527**，resources **183997EAE6590EEF70760DA27C47E708DD5F1F11EC01145DEF8F3667B1399E2B**。

6117/PID129380/window48578366真实“南枫智投 · 普通候选”、Respondingtrue；直属helper36256/window0，finally关闭自有App/helper、listenersAfter0/helperStoppedtrue。仅普通隔离启动，不是本人金融GUI/安装升级/正式签名或生产服务证据。当前App已包含本G08 Runtime与UI修复，替代前任G18产物收据。

三入口1024058/194804/186184混CRLF/LF全bytes不变，不prepend/全篇重编码。保护25SHA与正式四根330metadata零差；前任22+152链保留，只有本轮identity_holding_normal_tests/identity_client/catalog以及已有term_tests历史快照的声明差异，其他零差。启动原1283 WIP路径全保，新增后1285（此doc及最终capture后以manifest为准）。旧唯一g10-reinvestment-v2-adjacent.log原119cefea未恢复/current890DD3A3，historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true仅原事故，不改历史manifest/log。workflow02 HARD_ERRORS none，软警告为既有AGENTS体积/UI元数据/Skill规模，未越权改全局规则或记忆。

## 回完整24与唯一接续

本阶段G08本地工程链已闭合，下一回原完整24/最新串行图与当前代码选择主要未闭合能力，不再堆G08微枚举。建议优先核G01/G02当前同身份首页/组合摘要/投资终端/账户详情的同源正常读和控件正常路径：已有实现与旧证据先核，不能仅因缺真实金融Endpoint停止；以实际Runtime回包和原正常UI形成一致性与空态/Unknown合同，原App另验。若最新证据已完整，则选择其他较大客户端缺口，勿重复已绿G19来源/研究关联、G15 HTTP/G21转发或G18恢复。当前仅静态建议，未开始下一产品目标。

执行边界不变：所有shell显式真实checkout或apps/desktop-mobile，手工apply_patch；禁subagent/并行coder/worktree/reset/clean/缓存复制。原主线只读协调，不回信。G03新KeyWindows8P0禁旧A/B/清910/明文fallback，922/910与873未归属不冒满或可删。真实来源字段/许可/准确率/本人GUI/可信锚/newKey异机/生产服务/签名只阻具体层，继续其他授权工程。G23V10独立后置，房产/私募/保险首版不做，connectedAndroidTest永久禁。

后继等g08-holding-handoff-ready-02.json ready=true，真实env双ID模型exit0/targetVerified后继续；verify g08-holding-evidence-02.json。先本doc/原G08 Native及主要G18/三入口byte0约5KB分call/原24/MC，不反复长读全部历史。context_gate先rg --files定位当日真实自己rollout位置参数；60仅静态收口、70前同actual模型唯一后继，不因rawTokens派发。完整G01–G24唯一串行目标持续，不能以局部green/prompt结束。
