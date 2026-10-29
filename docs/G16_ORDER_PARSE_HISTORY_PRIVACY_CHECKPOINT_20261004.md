# G16订单解析及旧历史反馈隐私检查点

2026-10-04；唯一串行编码者01a1077f-6f62-7551-be8b-1647cce0da39，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac。前任ready=true后接管，启动/最终Native/App门禁均gpt-6.1-sol/medium、exit0/targetVerified。完整G01–G24仍未完成；前任基金持仓解析文案修复见[G16普通解析](G16_ORDINARY_PARSE_PRIVACY_CHECKPOINT_20261004.md)。MC-00/05/06/09/10/12/13，Storage拥有解析和历史校验，Identity保留门禁，正常页面只呈现。

## 原公开路径与最小修复

接管前python -X utf8 .runtime/g16-parser-audit.py verify核前任25文件零差。原1298WIP路径保留；原三入口1024058/194804/186184混CRLF/LF全bytes保持，不prepend、不重编码。完整读取前任普通解析/最新24索引/数据库健康检查点、原24第7节、MC条款及三入口字节起点片段。旧资料只作路由，未冒当前结果。

identity_parser_privacy_tests.rs沿用原Runtime/内存Keys/公开send_finance/JSON Deserialize，已确认合成基金身份后通过原公开订单预览→确认保存，再归档类型错误JSON。native-red01实际订单确认和结算错误回显合成私密字符串；native-red02实际确认与终止均回显，0/1失败0.36s。只修identity_fund_orders的parse/parse_termination、fund_settlements::parse原责任分支：固定说明+行列，禁止serde Display进入默认issues。原JSON仍加密归档，坏资料wire=None、原确认/终止/结算预览拒绝，无金融算法/schema/迁移/权限/凭据变动。

## 旧历史与只读呈现

发现原历史校验会重算issues与已存历史比对；文案变化会使合法旧归档拒读。新parser_history_privacy_tests.rs在原Storage身份库测试内使用IdentityCache/真实LocalGrant/内存Keys/公开Ledger；只插入全新合成的规范旧记录，不替换任何既有记录、不禁用触发器。历史red01误选App lib导致0测试，仅记录无验收价值；red02工程fixture缺financial_identity，属于夹具错误；改为原身份库后history-red03真实4/4失败于旧归档一致性，非环境阻断。

新Storage私有parser_feedback只对类型解析失败精确重算原旧错误文本进行历史比对；不是前缀/模糊接受，不放宽正文/原文/hash/owner/时间/wire校验。公有持仓历史/精确查找/订单facts/结算view及重复归档在原审计后只读生成安全issues副本，原内部审计仍使用未改历史正文。有效资料及正式金融收据沿用原行为。

history01为4/4零ignored0.91s；最终history02追加重开、四类重复归档与拒坏资料/持仓历史页，为4/4零ignored0.92s。逐项直接查加密库证明存储body和hash全bytes不变、原raw完全保留。legacy-match01为1/1零ignored，明确拒伪造说明和正常JSON冒旧错误。此证据只覆盖四类类型解析错误旧归档，不代表任意坏schema/readback错误已脱敏。

## 最终Native→正常UI→普通App

native01和最终native02均3/3零ignored1.02s；native02在历史兼容代码最终状态运行。原订单预览/取消/锁/readonly相邻1/1零ignored0.59s；结算复选和跨领域失效相邻1/1零ignored0.44s。NF_G16_ORDER_PARSER_WIRE=1仅显式合成测试输出完整实际Response，actual02/binding来自原日志提取，不能把含合成raw的工程日志当生产泄漏或已脱敏原件。

FundOrderParserPrivacy.interaction.mjs直接消费actual02原完整回包，逐请求deepEqual原只读action，确认/终止/结算默认说明不含私密值、显示行列，原始证据pre与raw逐字节一致，坏资料不出现相应预览/选择入口。最终与原FundParserPrivacy/DatabaseHealth/LocalDiagnostics共7/7零skip14980.2779ms；tsc01 exit0。新审阅项复用原fund_parse_feedback_privacy，更新去留/入口/理由与仍未验层，无常驻新按钮。正常组件证据不冒本人金融GUI或视觉QA。

源码稳定后全新before-g16-order-parser-01绑定834inputs，目标EXE无运行进程，C39,412,539,392/D414,381,195,264bytes余量。scripts/app.ps1 -Mode release成功，Rust42.47s、exit0；binding834逐项零差。EXE3022565BAD6D451C3DA67820CB56F08DF6B4F8FE88BB88D255855EE319897705，resourcesCAA6391C4EC6C1F36B1CF6C9289CCAD1CD3E53737F33B33BB2BF6F8E0C3D0EED。6123/PID157896/window133433938实际“南枫智投 · 普通候选”Responding=true；helper114604/window0，finally helperStopped=true/listenersAfter0。只证明普通隔离启动，不是本人金融GUI/newKey/异机/安装升级/签名/生产服务。

Rust均固定D缓存/scripts/cargo.ps1/jobs1/stack8388608/testthreads1/实际args/LASTEXITCODE/finally；Node2048单进程concurrency1，无内存/timeout。保留所有红灯/夹具/零测试和构建日志。workflow01 hard_errors=[]，无规则/记忆变更。

## 保护与下一完整目标

protect01原三入口全bytes零差、25保护SHA/330正式metadata零差，1298原WIP全保、1301当前WIP；本doc后最终manifest另核。旧342证据链仅本轮identity_parser_privacy_tests/identity_funds/ledger_workflow/catalog与之前已声明源码/索引差异，其他零差；订单与结算源码此前未纳入该旧manifest，本轮补入新manifest。旧唯一g10-reinvestment-v2-adjacent.log事故仍historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true，不改旧manifest/log、不冒恢复。

普通App闭环后阶段变化停止产品操作，仅静态文档/保护/同actual模型唯一后继；不是累计rawTokens触发。先等.runtime/g16-order-parser-handoff-ready-01.json ready=true，再真实env核双ID模型与python -X utf8 .runtime/g16-order-parser-audit.py verify后继续。保留三入口全bytes，不为新交接扩写它们；本doc与最新索引为当前指针。

下一主要G16仍未全闭合：其他serde from_slice.map_err(err)历史对象读回和普通UI String(error)可能复制输入，尚未实际public red；全部crate、跨进程worker、panic和既有日志尚待计数限定审计。Rust-only初步文件计数src-tauri emitter42/panic10、storage emitter1/panic4包含测试，不是普通运行审计结论；identity-service的JS/TS另核，不因Rust0冒无输出。先分test/NF/CLI显式工程输出和普通运行，再选真实错误来源公开行为red，由原责任模块最小修复，保原不可变金融历史和明确原始证据。不得重复本轮三解析器/四历史或前数据库健康的green微枚举。

继续完整G01–G24；若G16工程证据已覆盖，回[当前24能力索引](G01_G24_CURRENT_CAPABILITY_INDEX_20261004.md)选择真正较大未闭合正常客户端能力。真实Endpoint/授权金融来源/许可/准确率/本人GUI/可信独立锚/newKey异机/生产/签名只阻具体层。G03Windows新Key错误8仍P0，禁旧A/B四探针循环、清910/明文fallback；922/910与873归属未证。G23V10独立后置、房产私募保险首版不做、所有connected*AndroidTest永久禁。

每shell显式真实checkout C:/Users/Administrator/Documents/软件开发/nanfeng-zhitou或apps/desktop-mobile；手工apply_patch。禁projectless父Git/subagent/并行coder/worktree/reset/clean/缓存复制。原主线只读协调，任务消息不授权回信。context_gate按当日真实自身rollout，60仅静态收口、70前同actual模型唯一后继，每阶段/派发核主线actual模型与thinking。
