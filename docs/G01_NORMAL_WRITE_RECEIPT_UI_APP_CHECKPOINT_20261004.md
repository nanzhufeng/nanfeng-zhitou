# G01/G02/G04 正常账户、现金确认与失联原回执

2026-10-04；唯一串行编码者01a1074c-6e1b-7323-9e58-d95cd9ad4a66，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。前任ready=true后接管，启动与App阶段真实env双ID门禁gpt-6.1-sol/medium、exit0/targetVerified。MC-00/05/06/09/12/13，Ledger拥有写入/回执/投影，Workspace只呈现。完整G01–G24未完成；本轮仅本地工程与普通隔离启动证据。

## 已核现场与实际写入

完整读取前任G01_WORKSPACE_ACTUAL、G08_NORMAL_HOLDING_UI_APP、原24行与串行图、MC和三入口byte0窄片段；前任新25证据启动零差。现有正常账户预览/确认、现金预览/确认、回执校验与写后估值失效已存在，不冒首次实现。新增identity_workspace_write_tests.rs及identity_client include，仍为原Runtime/内存Keys/公开send_finance/真实JSON Deserialize。

独立合成期初1000USD→默认未确认账户不进入清单→实际账户确认→现金25.5预览后实际Read仍1000/零现金事件→实际确认1025.5/现金事件1→同token重试already_confirmed且仍1条→原receipt→Read/Summary/Terminal/Scope/Term/Return history→锁后Read拒→Offline重开全对象保持，Snapshot按原公开helper实际时点与完整输入重投影全bytes。不存在真实金融资料/账号写入。native01为1/1、0ignored、0.39s；为原UI空库背景范围补原Scope读取，最终native02同为1/1零failed/ignored、0.39s。actual01/02和两个原log全保；最终g01-normal-write-actual-02.json/binding02提自native02原log，25实际输入与25实际Response wire，不手造DTO、不改输出Keys。

## 原正常UI与真实产品红灯

InvestmentWorkspace.interaction.mjs原正常控件全输入deepEqual最终actual02；本地datetime按真实业务ms填写，Date.now仅测试限原query业务时点/finally恢复。账户期初表单→默认checkbox false/确认禁用→本人勾选确认→首页1000→回原账户事件表单→现金25.5/时间/order/evidence全请求一致→默认false→确认回包合成丢失，实际Runtime已提交。当前/重新mount同源首页/组合/终端1025.5、账户详情1条，原receipt保持同token；未知其他领域显式拒绝，无无条件stub。

ui01所有主要展示已走通，最终证据范围核对红于空库Scope未录制；补真实Native Scope后ui02完整工作区+terminalRead为104/104零skip、12780.5441ms，原现金同token retry可恢复。不能将这份绿冒失联原回读已通。

继续原失联回读发现真实产品红灯：发出确认前未保本次lastToken，预览存在时原receipt入口禁用，取消仍可点击并可能显示“金融记录未改变”；ui-receipt-red-01明确失败于可能提交后取消未禁用。最小修复Ledger.tsx：确认发出前保存精确token；receipt仍核token/committed/完整snapshot，并额外核当前预览account/currency；已尝试预览允许原回执读取，匹配回执后清除待核对预览并采用实际账本；将该状态上报父uncertain/recovery holdings/账务确认，禁止取消及丢弃锁定，不重发写入。原同token重试仍保留。无新按钮、算法、Schema或权限变更。

最终UI改为实际已提交回包丢失→锁定被拒、取消禁用→原receipt启用→回读恢复1025.5，确认调用只有一次/无cash_retry/账户确认一次。ui03为104/104零skip12879.4891ms；加锁定断言和功能审阅后最终ui04为104/104、0failed/0skip、12515.4161ms。Native独立重试断言仍保。tsc01/02/03 exit0；一次只读Python路径错误未影响tsc，不冒产品故障。Node2048/concurrency1，无内存/timeout警告。设置功能审阅新增ledger_uncertain_confirmation_receipt，复用原入口，列去留/理由/实际工程层限制。

## 最终普通App与保护

app01源输入稳定826、Rust33.28s/exit0、源码binding零差、38EB7C73/resourcesD734C9EC、6119/PID150048真实普通窗口/hiddenhelper/cleanup0为修复前证据，全保，不冒最终产品。产品和测试修改后新before-g01-normal-write-02，826inputs稳定再scripts/app.ps1 -Mode release/jobs1/stack8388608/finally，app02 Rust34.62s/exit0，binding02逐项零差。

最终EXE C20F1189C4B94BBDB887C28DBDF8511C8D95DBE9BB013E37ACAD6EAC7B160367；resources8D6EFDA1D2F2CE1C7125ABA400C03244F73D8D2448089F4E23BB1802AE081B17。6120/PID165068/window62001834真实“南枫智投 · 普通候选”、Respondingtrue；helper88584/window0/finallyhelperStoppedtrue/listenersAfter0。仅普通隔离启动，不是本人金融GUI、正常新Key/异机恢复、安装升级、正式签名或生产服务证明。

三入口1024058/194804/186184混CRLF/LF完整bytes零差，禁prepend/全篇重编码。25保护SHA与330正式metadata零差。前任1288WIP路径全保，Native新文件后1289，本doc后最终manifest计数另核。前任25+228链除本轮identity_client include、InvestmentWorkspace测试、featureReviewCatalog声明以及更早holding_tests/term_tests/identity_client/catalog历史声明差异外全部零差；Ledger原未入该旧清单，本轮新manifest纳入。旧唯一g10-reinvestment-v2-adjacent.log原119cefea未恢复/current890DD3A3，historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true只原事故，不改manifest/log、不阻工程。workflow01 hard_errors=[]。

## 下一完整目标与唯一接续

本主要写入/失联回读工程闭环已收口，执行者阶段切换停止产品操作，仅静态检查点/保护/唯一后继。下一优先G24：对完整24与最新检查点建立紧凑当前分层能力/缺口索引，按现代码选真正较大未闭合的本地主能力，避免继续账户/现金单字段微枚举或重复已绿G08/G10/G11/G12/G13/G18/G19/G15HTTP/G21。原串行图20261003许多状态已过时，不能复用“缺代码”旧判断；新索引独立文件、只路由原件，不覆盖原完整24或历史三入口。当前G03新KeyWindows错误8仍P0，现有诊断仅定位写入层，不证明容量/限额；不重跑旧A/B或清910/873，不因该环境层阻断其他工程。

继续完整用户G01–G24直到完成，不以本绿或prompt结束。真实Endpoint/金融资料/许可/准确率/本人GUI/可信锚/newKey异机/生产服务/签名只阻具体层；G23V10独立后置、房产私募保险首版不做、connectedAndroidTest永久禁。每shell显式真实checkout或apps/desktop-mobile；手工apply_patch、禁subagent/并行coder/worktree/reset/clean/缓存复制。原主线只读协调，不回信。后继先等g01-normal-write-handoff-ready-01.json ready=true，再真实env双IDmodel gate、verify本manifest及本doc/前任G01/G08/原24/MC/三入口byte0；context_gate先定位当日真实自己rollout位置参数，60仅静态收口、70前同actual模型唯一后继，不因rawTokens派发。
