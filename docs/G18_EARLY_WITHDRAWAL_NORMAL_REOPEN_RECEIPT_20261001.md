# G18 提前支取：实际现金、原合同与正常重登

阶段切换context60.61%WARN后，本聊天停止源码/测试/构建。唯一后继01a0f43c-16c2-7b40-aaed-c93f7310e8da显式gpt-6.1-sol/medium创建；创建前主线/本聊天、创建后主线/后继均只读SQLite回核一致。旧next3968字节归档docs/archive/next-codex-prompt-20261001-01a0f42b-before-g18.md，SHA256 F18FCE04881B86EF067BAEDB854C5159E696E7798E026AB7FF9D4CD92DE75BA8与原文件相等。归档后714项WIP；无代码重置或第二编码链。

2026-10-01，接续01a0f42b-bcbe-7693-9821-32381bea9b95。原主线01a08ba0-6c5c-7be1-939c-23b22d970eac及本聊天只读SQLite均gpt-6.1-sol/medium。MC-00/03/04/12/13，Ledger/Return Engine拥有正式现金及定存事实，UI只展示与本人确认。同checkout单主代理，711起始WIP全部保留，HEAD53fa319不变。普通Release129372/SHA4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA始终保护且响应。没有真实身份、凭据、银行资料、设备部署或外部发布。

## 结果与实际改动

既有核心合同是已确认现金根与实际金额分配，不自动推算合同利率。复用独立黄金样例本金1000、实际利息1、税额0、扣费5、到账996、净利息-4。合成合同明确利率未提供，不能据此证明真实银行合同利率合法。原合成期初1000，规范人工出资-1000，规范人工回款996，独立整数加法1000-1000+996=996；本金变0，原合同及两端现金根不变，结清时间早于合同到期。本人分别审阅现金预览、开户及结清，未确认按钮禁用。

修复成功提前支取后的假草稿：旧recordSettle清空金额和来源但留下kind=early_withdrawal，关闭被未保存草稿保护拦截；成功时同时恢复kind=matured。失败仍保留本人输入，不改变关闭保护，不杀进程替代正常退出。定存来源折叠区新增已有原合同/结清依据raw的只读正文；缺raw明确文字不可用，不补造。设置功能审阅同步，未新增常驻按钮、迁移或金融计算规则。

## 分层证据

- `.runtime/g18-early-card-contract.log`：原有卡片/只读/开户合同3/3、零skip；补核原正文及缺raw未知。
- `.runtime/g18-early-term-interaction.log`：相邻导入/人工两端纠错、UTC及结清分配7/7、零skip。
- `.runtime/g18-early-core-contract.log`：定存本金、到期精确金额及提前支取3/3、零ignored。
- `.runtime/g18-early-final-debug-build.log`：完整App/TS/Vite/身份资源构建exit0，Rust15.41秒。最终EXE SHA256 `2CF9E8E8A2BE0D94D0B9B285F6E3A791DC65130491D993AF786E4F61996AD57C`。固定D盘缓存，临时8MiB Rust栈与Node2048，finally恢复；未覆盖Release。
- `.runtime/g18-early-native-final.log`：唯一exact测试1/1、零skip，业务18.2334693秒、进程26.3452618秒。缺实际利息和利息2与到账996不符均实际拒绝，输入保留；独立只读复核原terms/settlement null/两现金事件/996不变。正确金额重新人工勾选后结清；正常刷新、可见卡与原正文；CloseMainWindow正常退出，无丢弃或强杀；重新登录同隔离身份/同账户，完整DepositView与两条cash_events精确相等，现金996、原合同及结清正文再次可读。

事实对象由正常刷新之后的独立只读identity_action finance term_deposit_read补证；不是声称全部JSON来自GUI回包捕获。所有业务写入、确认、刷新与正文显示均走正常控件，无内部写请求绕过。隔离WebView2验收窗口不打开普通浏览器/编辑器/黑窗。

## 保留红灯

1. `g18-early-native-initial.log` 26.045秒：开户无存款，显示generic错误。未捕获底层拒绝原因，不能断言原生核心拒绝或宣称已修复这一未知原因。
2. `g18-early-native-diagnostic.log` 21.287秒：DOM已成功开户，__termGui观测钩子没有捕获，属于测试观测失败；没有重复提交该原库。
3. `g18-early-native-read.log` 31.985秒：已走完现金与定存断言，正常关闭被残留kind假草稿拦截，产品缺陷已定位修复。
4. 中间`g18-early-native-fixed.log`17.139秒1/1及中间DebugAD8D538E仅证明修复链；最终新增两个拒绝分支与功能审阅后以上述final日志/2CF9作为权威。

## 未完成与下一主能力

G18整体/G01–G24均未放行。真实银行原件、合法利率/扣费的外部依据、正式账户全来源对账及完整边界仍待授权样本。缺利率未提供，本轮只证明实际金额与同账户现金精确相符；没有合同利率自动校验。初次generic错误原因仍未知。无Debug/helper遗留，保护Release继续响应。

G17卖后收据2026-09-30最新01a0f2e7段已给115.756秒完整重登绿链，矩阵旧行“退出未验”过时，不重跑。下一主要能力优先核G13正常人工DCF候选→公共财务事实及原Thesis来源→程序二维敏感性→本人发布→正常关窗重登精确计算及来源；先核现有多模型Windows证据，若已有完整绿链转其他真正剩余主能力，不能只扩故障回包小测。真实财报/报价缺样本暂跳且不算完成。
