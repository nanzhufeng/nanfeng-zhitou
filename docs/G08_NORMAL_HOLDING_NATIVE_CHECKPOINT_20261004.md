# G08 正常持仓来源：公开分派栈修复与未通过的原链

2026-10-04；唯一串行编码者01a10710-5801-7b52-84f1-1989d4e9cfb8，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。前任g18-normal ready=true后接管，真实env模型门禁启动及收口均gpt-6.1-sol/medium、exit0/targetVerified。MC-05/06/09/12/13；Import/Ledger拥有来源、映射及比较，UI只呈现。完整G08与G01–G24未完成。实际context59.34后已停止产品源码、测试和构建，以下仅静态收口/唯一接续。

## 已核现有实现与本轮实际链

完整窄读前任三个G18、G17/G20/G12主要checkpoint、原串行图/24行及三入口byte0片段；G18原22证据启动零差。真实checkout C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou，非projectless父容器。现有holding_checks、identity_workspace_contract.rs的活动归档/现金映射/多币持仓比较/恢复，ledger HoldingArchive/FromFile/Compare/Source/ReportsPage，以及HoldingsFlow正常表单和旧interaction合同均已存在，不重建算法。中文活动报表无逐行Conid、成本未验证，整体unknown保留。Mismatch不能自动校准；聚合Order不冒逐笔成交ID。

新identity_holding_normal_tests.rs由原identity_client::tests include。原runtime/纯内存Keys、公开send_finance/Runtime::act：本人合成USD期初1000→公开DefineSecurity ABC/XNAS/USD→本人独立规范成交2×100+费1、已交收→归档中文活动报表原raw→line8合成存款5确认，原券商来源归属U_SYN/USD→现金804、唯一规范成交1、数量2、成本201。活动原raw还含一个聚合Order，仅库存来源，不导入为成交。原归档交接HoldingArchiveFromFile两次返回同一source ID/SHA，来源line10数量3；本人完整范围/证券映射/TradeDate/成本false/依据→实际活动报告整体unknown、数量derived2/stated3/difference-1、成本unknown。直接归档Flex SUMMARY原raw（Conid123/数量2/成本201）→同一账户和ABC精确映射、完整范围/TradeDate/成本可比声明/本人依据→实际matched数量成本。ReportsPage保两份报告，Sources保两份来源，FileSource保原摘要。

测试g08_holding_input原JSON→实际Request Deserialize→同一send，g08_holding_wire直接serde_json::to_string实际Response。仅合成安全输入/回包；不输出Keys、恢复包或材料。最终未有绿灯，因此没有g08-holding-actual/binding最终文件；原logs全部保，不能运行audit native把红log冒成功。native09已实际回包12阶段、原输入9阶段（精确计数由后继核），不得手造/改FrozenDTO。

## 栈红、已验证原因及产品修复

native01无wire栈溢出；native02 entry/runtime/account_before_security打印、security_before_trade未打印，合法DefineSecurity进入宽act_general。第一次仅接DefineSecurity到已有act_narrow_finance，native03越过证券/成交/归档/现金/seeded到HoldingArchiveFromFile原JSON即栈红。另单次已认证DefineSecurity最小测试在暂时移除窄路由时独立security-red01重现同栈红；恢复窄路由，不用DB预植绕开。

仅补已定位FromFile后native04成功原归档/重复ID，在ActivityCashMapping原JSON栈红；接该路由后native05成功读取归属，HoldingCompare实际完整原JSON栈红。随后五个独立已认证单请求诊断分别holding_sources、holding_reports_page、holding_reports、holding_source（缺合成ID应领域拒绝）、holding_archive合法合成Flex，原g08-dispatch-*-red-01.log均打印精确request标记并独立STATUS_STACK_OVERFLOW。仅此已证领域路由接入既有act_narrow_finance；四个读取路由复用原general/special读许可进入narrow readonly列表，写归档/比较仍禁止恢复只读。身份/lease/撤销/离线/execute_context规则未放宽，栈保持8388608。诊断probe已删除，不留下无env直接return的伪通过测试。保留最小正常证券合同但本轮尚未单跑绿。

native06栈红消失、真实报告unknown：夹具误取securities[0]为原runtime已有SYN，ABC来源映到SYN。只改测试按ABC/XNAS/USD精确找listing；单证券合同也改按ABC匹配计数（原runtime确有SYN）。native07得到真实2/3差额-1，但独立常量误写+1；核心cash_reconciliation.rs:104为derived.checked_sub_exact(stated)，只改金标为2−3=-1，不取绝对值。native08两个实际报告均生成，后续完整Snapshot比对失败：顶层as_of_ms正常推进。只改g08_holding_snapshot_unchanged独立核actual.as_of_ms>=seeded，并在expected克隆上只匹配该正常读时点，actual wire不改。native09仍失败，详下一段；此helper尚不充分，不得称通过。

早期外层PowerShell只打印TEST_EXIT会显示命令exit0，实际Rust始终红；从native06起finally恢复env后显式exit $testExit，06–09外层与Rust均101，栈红实际0xc00000fd。原01–05和单请求日志按实际子进程码记录，不冒外层0为通过。固定D缓存、jobs1/stack8388608/testthreads1、真实taskArgs/LASTEXITCODE/finally，C/D空间核足，不复制缓存或扩大栈。

## 当前精确红灯与下一安全动作

native09 release lib32.75s，0/1零ignored、0.38s、exit101，失败在g08_holding_snapshot_unchanged:17首次“比较后金融事实未变”断言；尚未进入锁Offline或Recovery。真实seeded和unchanged_snapshot原wire结构化逐字段比较：只有顶层as_of_ms，以及view.positions[0].as_of_ms和input_fingerprint不同；cash804/cash_fact_balance1005/trade_effect-201、全部其他数量/成本/金融事实字段同。位置时点1791121001827→1791121001856，原指纹609853d0…→ffc6105d…。投影指纹含读时点，不能删除fingerprint/as_of字段或冒全Snapshot bytes保持。尚未证明全部恢复链，不能把已写assert当已执行证据。

后继先核crates/core/src/position_projection.rs::project/project_at/project_versioned及ledger_workflow.rs::read/read_at/project_snapshot实际调用，按原公开Read动态时点合同验证完整投影；建议用seeded完整原成交输入在当前实际as_of/known按同一既有公开core算法重投影作为expected，再核原金融事实和源绑定逐项保持。不要改产品Read协议或生产算法、剔除字段、只断言少量金额。当前helper只改顶层时点不够；下一定位应从原wire结构化差异和实际投影合同出发，不重试猜测。

随后同一原Runtime链完成两来源/两个完整报告历史、锁拒→Offline原件/报告/源/金融事实全保持→公开Backup/RevealRecovery/Prepare/Confirm同device/Keys只读→拒HoldingArchive/FromFile/Compare→再次锁Offline/List/Open。补所有新窄路由wrong-owner/stale-lease/锁/撤销/readonly相邻门禁及最小正常证券绿；恢复包/材料不录制。最终新Native绿才audit native提原wire/input绑定，原失败logs不重采。

正常UI尚未开始。主线已独立指出现有Report只显示derived/stated/status，不呈现Comparison.difference；HoldingReport.rows前端类型漏后端account/listing；request.scopes/mappings/basis/cost_compatible/evidence/known_ms在DTO但结果缺可读呈现。下一先用实际DTO正常HoldingsFlow表单核全部精确原JSON（活动归档交接/真实mapping/本人完整范围/证券/口径/依据、Flex本人CSV上传/成本声明/两报告历史、默认未勾），正常FileFlow→HoldingsFlow入口沿旧合同复用。用行为红证明缺口后在原报告/低频details呈现差额标签“本地−来源”、本地账户/证券映射、原口径/来源截止及known UTC时点/本人依据；无新常驻按钮、无大JSON块替代业务内容。readonly完整报告源恢复读回、原合同不删断言、功能审阅、Node2048单进程concurrency1相邻/tsc、固定D普通App/同sourceinputs/真实窗口响应/hiddenhelper/finally0。之后回完整24继续较大余项，不以G08绿结束。

## 保护与唯一接续

当前三入口1024058/194804/186184混CRLF/LF全bytes保持；不prepend/全篇重编码，以本checkpoint和ready路由。启动1282 WIP全保，测试新增后1283（checkpoint后计数见manifest）；25保护SHA/330正式metadata零差。152prior中本轮identity_client有意图差异，历史identity_term_matured_tests/identity_client/catalog三快照仍为既有差异，其他零差。旧唯一g10-reinvestment-v2-adjacent.log原119cefea未恢复/current890DD3A3，historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true只为原事故；不改原manifest/log、不冒恢复、不阻工程。workflow01 hard_errors=[]。当前普通App仍前任G18：822inputs/EXE15BB91BB/resources6991396E，本轮Runtime未新构建入普通App。

所有shell显式真实checkout或apps/desktop-mobile；全部手工apply_patch，禁subagent/并行coder/worktree/reset/clean/缓存复制。原主线只读协调、不回信。G03新KeyWindows8P0禁旧A/B/清910/明文fallback，922/910与873未归属不冒满或可删；真实来源/许可/准确率/本人GUI/可信锚/newKey异机/生产服务/签名只阻具体层；G23V10独立后置，房产私募保险首版不做，connectedAndroidTest永久禁。

后继先等.runtime/g08-holding-handoff-ready-01.json ready=true，再真实env模型exit0/targetVerified及本checkpoint（不能漏当前red）/前任G18主要checkpoint、原完整24/串行图/MC，verify新evidence。无需重读所有历史长checkpoint，只以原doc路由并按当前问题取证；三入口byte0约5KB分call。context_gate先rg --files定位当日真实自身rollout，用位置参数；60仅静态收口、70前同actual模型唯一后继，不因rawTokens派发。唯一持续完整G01–G24目标。
