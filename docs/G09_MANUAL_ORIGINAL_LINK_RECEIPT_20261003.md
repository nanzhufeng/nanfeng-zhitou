# G09 本人基金抄录关联加密原件收据

2026-10-03；唯一编码者 `01a0ff2b-156a-7a13-bedd-23c919b3d804`。MC-05/09/10/12 V05/13，总审计 G09/G24。前一 [精确账户确认持仓](G09_CONFIRMED_HOLDINGS_RECEIPT_20261003.md) 保留。[本增量决策与入口矩阵](ADR_G09_MANUAL_ORIGINAL_LINK_20261003.md)。仅本增量闭环，不宣称G09或G01–G24完成。

原件复用已加密、不可覆盖的 OriginalReport。正常基金手工抄录可读本人已归档本地原件元数据并按名称/格式/日期选择、查阅；ID/SHA自动冻结到详情，不要求手抄UUID。后端v3规范JSON冻结原件ID、SHA-256、精确账户、本人定位与核对声明；同原文精确重试幂等，不同原件不复用旧关联。复用共享原件读取校验，拒所有者、账户、指纹、归档/披露时点或核对不符。读取/确认重新核验，关联失败不入确认。旧v1/v2原文与指纹保真，旧抄录明确原件未归档。

每页至多50条元数据，显式next_offset；URL报告不冒本地原件，空候选页仍可继续分页，超过100份报告仍可找到后页来源。正文按选中原件单读，复用 ResearchDocumentPreview。修改输入撤销旧核对，账户变化丢弃迟到清单/原件，原件读取失败保持未核实并可关闭重读。写入不确定沿既有FundPanel精确重读锁定，不重发。设置功能审阅同步，无常驻新按键。

无新增表、schema5变化、原件复制、基金名称推断、订单/现金写入口或前端金融算法。配置/归档/确认复用financial_writable，恢复只读工作区拒旧同raw重试、新raw、配置与确认，原件和历史保持可读。本地原件关联不证明官方真实性或抄录准确；原件仍从公司研究“原报告”入口归档，本增量未实现直接基金原件上传。

| 层级 | `.runtime/`证据 | 结果 |
|---|---|---|
| 存储公开红绿 | `g09-original-red-storage.log` → `green-storage.log` → `green2-storage.log` | 原协议不识别关联红灯；首次实现暴露v3证券身份分支遗漏，修正后旧/新两用例绿；失败日志保留 |
| 最终存储 | `g09-original-final-storage.log` → `final2-storage.log` → `final3-storage.log` | 最终2/2零ignored，3.55s；精确重试/不同原件/错SHA/缺原件/未核对/跨账户/跨身份；重开原文精确；新空TestKeys恢复原件/全视图精确；只读同raw、新raw、确认/两配置拒绝且视图不变；107份原报告含首50条URL空候选页→后页本地原件。恢复只读最初断言失败已保留，不弱化 |
| 认证Native | `g09-original-native.log` → `native2.log`、`native-snapshot.json` | 最终1/1零ignored，0.43s；正常认证facade选择/读原件/归档/预览令牌保留/明确确认，锁定→Offline重新核验身份→来源与原件精确重读。首个测试未重新激活身份的IDENTITY_MISMATCH日志保留。合成身份与来源，非本人登录WebView |
| 前台及Native绑定 | `g09-original-dom.log`、`dom2.log`、`dom3.log`、`bound-dom.log` | 最终4/4零skip，4608.9279ms；可读分页选择、核对撤销、失败保留输入、跨账户迟到清单拒绝、错原件拒绝、重读/关闭迟到响应；当前Native已确认来源绑定正常原件阅读组件。最初Node crypto只读setter及未展开正文fixture失败日志保留 |
| 相邻前台 | `g09-original-neighbor-dom.log` | 基金草稿/结算恢复10/10零skip，8051.3304ms |
| 类型检查 | `g09-original-final2-ts.log` | tsc --noEmit exit0；初始reference可能undefined错误日志保留，显式检查修复 |
| 普通Release | `g09-original-release.log`、`windows-release-build.json` | exit0，1m01s；固定D缓存/jobs1，运行中EXE检查及D盘空间门禁。既有Cargo文件名碰撞/OpenSSL PDB链接警告不冒构建失败 |
| 普通隔离guest | `g09-original-guest.log`、`guest-window.json`、`guest-page.json` | 真标题“南枫智投 · 普通候选”、句柄/Responding、11导航/settings/960×760/Probe=false。helper隐藏，finally退出并停止，5965/14592监听0；未登录、未激活，不冒本人基金表WebView验收 |
| 源码/保护/产物 | `g09-original-before-build.json`、`binding.json`、`resources-binding.json` | 494产品源码构建前→运行后SHA零差；25protected SHA与四正式根330metadata零差；EXE及resources匹配当前收据。`before-receipt-binding.json`保留构建尚在暂存时误读旧收据的中间诊断，最终匹配才是本轮结论 |
| 工作流/Git | `g09-original-workflow.log` | HARD_ERRORS none；既有全局软警告未扩张修改；tracked205/deleted0 |

普通EXE：`D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe`；SHA `5F6C333D9A65F41BDBBD18D9F23E797D2A0310E0EE46F9749FACE742A4BF1260`，resources SHA `AD4A3E15CE5BFF76A89244AEAAD9154DE1CDAE96354CB86C485D96ADB7F09B4D`。此前G09持仓EXE是历史阶段绑定，新普通构建正常更新。

## 未完成与唯一串行接续

唯一local后继 `01a0ff44-c74e-7f80-a8a3-3bddf72afe41` 已创建，所属父软件开发保存项目，真实checkout仍须显式workdir。派发前实时读取原主线dispatchArguments，显式model/thinking；目标真实ID回读exit0/targetVerified=true，双方当前gpt-6.1-sol/medium。wait确认active/inProgress/error=null并开始模型/总审计核查。前任在派发前已停止全部产品操作，仅文档；未来重核，不固定默认。

本线程已到上下文60%门槛，完成当前验证后停止全部产品源码/测试/构建/GUI，仅文档接续。继续完整总审计G01–G24；缺真实Endpoint或金融格式样本仅阻对应真实来源验收，不跳客户端。下一先核查G09已声明输入的真实缺口：本轮仅关联已有原件，直接基金原件归档仍缺正常入口，既有期初/订单/结算/持仓/组合范围不重写；精度/舍入、导入校准与逐模块分层证据沿G24继续。不要把G24误说成单一OCR功能，其权威定义是文档/验收分层证据表。源格式不足不猜官方CSV，不重复已绿OCR边界。

原始主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac` 只读协调；启动/阶段/接续用真实自身环境CODEX_THREAD_ID重核双方当前设置，exit0/targetVerified=true才继续，不固定旧模型或默认值。无subagent/并行coder/worktree/reset/clean/整树缓存复制。每命令显式真实checkout或apps/desktop-mobile。产品源码手工apply_patch，全WIP与失败证据保留。

正式数据/凭据/设备/生产根、G01/G03 KeyP0/旧A禁复开/B不盲激活/G15首次GUI未证、schema5禁降级删表、四探针/910清凭据/明文fallback/provider外发/connectedAndroidTest/全局记忆修改门禁保持。固定D缓存/jobs1/stack8388608/testthreads1、Node每子进程2048单组。内存限/超时停止排查，不靠sleep或重复绿遮盖。未来60%收当前、70%前紧凑交接唯一接续。
