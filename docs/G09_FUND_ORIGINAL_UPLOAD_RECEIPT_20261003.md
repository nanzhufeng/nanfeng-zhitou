# G09 基金中心已确认身份原件归档收据

2026-10-03；MC-05/09/10/12/13，总审计 G09/G24；唯一编码者 `01a0ff44-c74e-7f80-a8a3-3bddf72afe41`。[决策及首份账户原件缺口](ADR_G09_FUND_ORIGINAL_UPLOAD_20261003.md)。前一 [原件关联收据](G09_MANUAL_ORIGINAL_LINK_RECEIPT_20261003.md) 保留。本增量不宣称基金正常归档入口、G09或G01–G24完整。

基金中心可在当前独立账户的已确认来源中选择基金归属，准备原件、查阅、授权保存，不转公司研究或搬UUID。复用原有加密不可覆盖 OriginalReport、解析/OCR、正文预览与共享读取；无新表、schema5变更、份额/订单/现金写入。保存后完整候选精确重读；不确定时父基金面板全部非读操作锁定。分页核对不存在才允许保留输入重新授权，存在则完整一致才解除锁定，失败不重发。

| 层级 | `.runtime/`证据 | 本轮结果与边界 |
|---|---|---|
| 存储公开接口 | `g09-upload-storage.log` | 1/1，零ignored，0.79s；无确认来源拒绝、跨账户/未授权/错SHA拒绝、同ID精确重试、基金视图不变；重开与全新空TestKeys恢复精确，恢复只读拒同原件与新ID写入，scope及正文仍可读取 |
| 认证 Native | `g09-upload-native.log`、`g09-upload-native-snapshot.json` | 1/1，零ignored，0.44s；正常认证facade配置账户→来源归档/明确确认→真实基金scope→新入口归档→精确读回、同ID幂等/变字节拒绝→金融视图不变→锁定/Offline重新验证身份后精确重开。合成身份与资料，非本人WebView |
| 本入口及父基金面板 | `g09-upload-dom.log`、`g09-upload-bound-dom.log` | 最终5/5，零skip，6019.9217ms；保存回执丢失→失败保留并锁定→精确恢复无重发；完整分页不存在→输入保留/撤授权；迟到scope无效；父面板旧确认/取消/历史预览均disabled并恢复；本轮Native原件绑定正常正文组件 |
| 相邻基金前台 | `g09-upload-neighbor-dom.log` | 13/13，零skip，12561.9277ms；旧原件选择/查阅、基金草稿和结算恢复 |
| 相邻研究原件 | `g09-upload-research-neighbor.log` | 8/8，零skip，1254.8804ms；原文/来源/UTF-8/范围与读取合同 |
| 类型检查 | `g09-upload-ts.log`、`g09-upload-final-ts.log` | tsc --noEmit exit0 |
| 工作流 | `g09-upload-workflow.log` | HARD_ERRORS none；既有全局软警告未扩张修改 |
| 普通Release | `g09-upload-release.log`、`windows-release-build.json` | exit0，1m06s；固定D缓存/jobs1，D盘可用空间与目标EXE无运行进程门禁；既有OpenSSL PDB链接警告不冒失败 |
| 普通隔离guest | `g09-upload-guest.log`、`guest-window.json`、`guest-page.json` | 真标题“南枫智投 · 普通候选”、PID139164、句柄434185770/Responding、11nav/settings/960×760/Probe=false；helper PID151884隐藏且finally退出；5965/14592监听0。未登录/激活，不冒本人基金WebView |
| 源码/保护/产物 | `g09-upload-before-build.json`、`binding.json`、`resources-binding.json` | 496产品源码构建前→运行后SHA零差；25protected SHA及四正式根330metadata零差；EXE/resources均按真实收据核匹配；tracked205/deleted0，全WIP保留 |

`g09-upload-native-first.log` 是最初编排数组误覆盖 `--` 导致的 cargo unexpected argument，**不是业务红灯，也不是通过**；修正数组后的 `native.log` 实际running1/testresult1pass才是本轮Native证据。失败日志保留。

当前普通EXE `D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe`；SHA `CB80A261DF56E3870F828069E41C9114E7F5BB9F475A7D30F2EE2B0ECD2F0001`，resources SHA `1D52A3497D7BC0DD65D8EE91732EDFC3E6491A517274B1D516C9B320000AC553`。当前收据与文件指纹已核，不使用旧原件关联阶段产物冒本轮。

## 剩余主线

首份账户原件能力仍未实现：本入口目前要求已有确认基金身份。下一增量必须补账户级原件所有权/容器，不能造假基金身份、削弱研究scope或把首次能力退回“未归档”。详见ADR。随后按总审计继续声明格式、精度/舍入、导入校准及G24逐模块分层证据；G24不是单一OCR功能。真实Endpoint/官方格式不足仅阻对应真实来源验收。

原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac` 只读协调，唯一产品编码链；启动/阶段/接续实时重核模型，当前本轮exit0/targetVerified=true，双方gpt-6.1-sol/medium，不固定未来设置。禁止subagent/并行coder/worktree/reset/clean/整树缓存复制；每命令显式真实checkout，产品源码手工apply_patch。正式数据、凭据、设备、生产根及G01/G03/G15门禁保持。

本线程context_gate到61.71%预警，当前阶段已收拢；**已停止全部产品源码、测试、构建和GUI操作，仅文档与单一接续调度**。下一仍先补首次账户原件容器，不改排到低优先级或OCR边角。后继应重新核验模型、当前收据及原件范围合同。原件账户级扩展需新ADR与纵向验收；本ADR未授权假证券或降级schema。

唯一local后继 `01a0ff58-e5c7-7813-97a2-b6ebe7daf3b7` 已创建并开始核验，所属保存项目仍为父软件开发，真实checkout命令须显式workdir。派发前实时读取原主线dispatchArguments并显式model/thinking；真实后继ID回读exit0/targetVerified=true，双方当时gpt-6.1-sol/medium。wait快照active/inProgress/error=null并已说明先核验模型、接首份账户原件主增量。前任派发前已停止全部产品操作，无重叠编码；未来每阶段/接续实时重核，不固定本轮设置。
