# G11 扫描 PDF 逐页透视与增强：领域 / Native 收据

唯一串行前台后继 `01a0fd87-1ab8-7142-83df-05291390af87` 已创建并实际 active/inProgress，已开始模型/项目核对。创建前实时读dispatchArguments并同时显式传sol/high，创建后真实ID核验targetVerified=true；`.runtime/g11-pdf-rectification-successor-model.json` 保留读核证据。父线程停止产品编码/测试/构建，仅交接记录，禁止并行coder/子代理。

最终context70.12% HANDOFF，仅应原主线只读复核同步两份遗漏入口 `MASTER_PLAN_IMPLEMENTATION_GAP_AUDIT_20260919.md` / `G01_G24_MAIN_FUNCTION_REMAINDER_20260930.md`：追加同最新4664B阶段及派发前缀，两份原全部字节suffix保留，extra-entry-check.json；此前五份不重复。总共7份透明更新，前五份原/派发前suffix两级核验5/5保留。没有重复派发或再次编码/测试/构建。

2026-10-03；MC-06/07/09/12/13、Bible10 §6–8；研究领域负责，方案见 [ADR](ADR_G11_PDF_RECTIFICATION_20261003.md)。唯一编码执行者 `01a0fd6e-7b83-7313-b67b-a3094af7db8c`；原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac` 只读，前任停编，无子代理。启动及阶段实时双方 sol/high、targetVerified=true，不固定未来设置。起始 all970/tracked205、零删除，全保。

**扫描 PDF v4 领域、Native 处理/精确保存/加密重开与旧 Native 兼容已验证。前台逐页透视闭环尚未实现，G11 与 G01–G24 尚未完成。** 旧前台仍只支持扫描 v1/v2/crop-v3，当前普通 EXE 有 v4 worker，但不能据此宣称用户前台可用。本人登录Canvas/DPI、真实来源/识别准确率、OCR中取消、人为超时、安装/正式发布及新EXE GUI未验。

新 `PdfPageRectification` 与 optional `rectification_processing`，None不序列化；独立 `windows-pdf-scan-rectification-v4` / worker-v4。严格覆盖全部扫描页，逐页原渲染四角、本人输出尺寸、三增强、q/d冻结；旧版本拒新字段及v5子快照，v4拒旧裁切混参，无Schema迁移。处理词框→原完整渲染保守框→原PDF毫点框、真实页号/UTF-8位置保留，历史不调用OCR。空扫描合法零字仍保完整参数；文字层/真正空页不处理。

新early flag `--research-pdf-scan-rectification-worker-v4` 保原Job256MiB/CPU5秒/墙钟15秒、原输入输出/64页/PNG累计512KiB/像素限，所有页同start/12秒软截止，三管道并读和回收。`recognize_rectified_optional` 复用单图同处理管线且接受同start，避免空OCR报错与逐页续期。现有锁前授权/锁外worker/锁后owner-key-lease-scope-job、精确Read与Save保持。

| 验证 | 证据与范围 |
|---|---|
| 首红与领域 | domain-red缺版本/逐页API，exit101；first新2/2。domain28新2+旧26共28/28、零ignored；独立H=(110u+30v+10,10u+100v+10)/(1+u+v)，本人4q/d2与PDF4Rotate、非零CropBox、三增强、12类篡改、空扫描/文字层/真空页与旧版拒新参数。PNG封套是合成历史，不冒解码/OCR |
| 编译与协议 | Native check --tests 30.83秒通过；protocol-first新1+旧1共2/2，另2项旧实际worker测试明确ignored。请求10类拒、两扫描独立参数/成功空OCR历史、完整4页/文字与空页、页缺失/精确参数改动/错版本拒、65页/PNG超限/无Job拒 |
| 普通Release | app.ps1固定D缓存，Rust2m02s；EXE `123BE75E025A9989AE8DBB74DC3D96FC6FEAB45E0F14DD62F796EEFCBA2E2885`、59690496B；resources `04CD974E8BABF61C48E497E6D3FED0E101444CA23C2DC22DDF54E5644D025C2E`；实hash两true。构建前C71.50GiB/D424.50GiB，app脚本核目标未运行，jobs1/stack8388608/临时Node2048/finally恢复，无探针 |
| 真实新Native | native-first 1/1零ignored、3.82秒；五页实际预览→两不同透视/增强/q/d扫描页+白色扫描零字+真空+文字层。两页中文“本地裁切合成资料”及123/456，页1灰度q0/d2输出700×170，页2二值q3/d1输出1401×341，页3原色q1/d2输出73×93且零字；同一worker整批完整返回。精确Read/review/Save、6tamper/无授权/跨owner拒、SQLCipher重开两fact精确相等、Evidence第2页与误第5页拒、late4拒 |
| 无Job | nojob.json：新flag 5秒内exit2，未启动GUI/身份服务 |
| 同EXE旧Native兼容 | 全新日志/快照，旧夹具不改：方向单图2+PDF1=3/3、12.83秒；scan_archive2/2、8.91秒，绑定旧final.bin；单图crop+PDFcrop共2/2、10.39秒。旧共7/7零ignored，连同新PDF1合计8/8；helper实核当前EXE/资源，不覆盖任何旧快照 |
| 保护及治理 | 25受保护path/bytes/SHA零差；正式四根完整330path/bytes/UTC ticks零差，明确沿既存PDFcrop基线、非本轮启动新基线。workflow hard_errors=[]；receipt/artifact/protection分别有独立可读证据 |

独立PDF `.runtime/g11-pdf-rectification-mixed.pdf` 五页123269B，SHA `0a5ac41344ba2236920d82e835e7d3df7eb7ba38d7fb4ec1b7ae01d36929c45e`。复用已有独立Fraction八方程/PIL扭曲PNG（SHA a60b22ea…），非零CropBox与PDFq0/q1；第二显示图为顺时针旋转，本人q3纠正。原PNG在扭曲前已裁掉OMIT/999999，不能把这些词缺失当新透视主动裁外域。fixture脚本拒覆盖旧PDF；旧夹具与快照保留。

完整实际快照 `.runtime/g11-pdf-rectification-native-first-snapshots.json` 含 Original/Evidence/preview，仅提取字段，禁止全文读。轻量artifact/nojob/protection/workflow收据与domain-red/first/final/domain28、native-check/protocol-first/release-first/native-first日志同前缀保留。核心测试不要盲重跑未变已绿。

本次另补单图最终PNG前台历史绑定：可选 `NANFENG_RECTIFICATION_PNG_SNAPSHOTS` 保旧默认，显式最终PNG+原最终JPEG，3/3零skip、5497.3525ms；日志 `g11-rectification-ui-final-png-history.log`，单图收据已补。这是42CE88单图产物历史证据，不冒当前123BE75的前台验收。

下一唯一串行阶段：扫描PDF前台完整v4链。先读researchPdfScan.ts/ResearchPdfCropEditor/ResearchPdfScanBody/ResearchOriginalForm/ResearchPanel/原报告读与Evidence/FeatureReview，扩展独立v4严格校验/dispatch，不混旧裁切；每页实际图解码+natural尺寸门禁、四角轮廓/编辑/输出/增强/q/d、参数撤权/迟到拒、review后prepareSave；历史用冻结参数生成处理图和三框而不OCR。用本Native快照验证Original/Evidence真页读。然后普通最终产物实hash绑定，必要新Native回验及旧兼容回归/noJob/获准旧guest GUI，保护和收据。沿G11表格/机构/金额逐项确认至G24总目标；缺Endpoint/金融源仅阻来源验收，不跳客户端。

前台阶段尚未开始。Native→前台且context61.12%预警后完成当前最小新Native验收，在62.41%首次停止产品源码/测试/构建。随后原主线明确要求同EXE旧Native兼容收尾，仅增独立helper/新输出路径并执行上述旧7项，无产品编码或再次构建；最终66.54%停止全部产品源码/测试/构建，仅保护、五入口交接和唯一串行派发。五入口新增4120B最新前缀，旧全部字节suffix5/5保留，entry-check.json；最终all974/tracked205零删除（同起始全部WIP保留）。正式数据/凭据/设备不动；G01/G03新KeyP0、旧A禁复开/B不盲激活/G15首次GUI未证/schema5禁降级删表。禁四探针/清910凭据/换生产根/分页/明文fallback/真实provider/connectedAndroidTest/reset/clean/缓存整树复制/全局记忆修改。手工apply_patch源码、明确真实local workdir、固定D缓存，模型与上下文启动/阶段/接续实时再核。
