# G09 平台代码与声明精度阶段收据

2026-10-03；唯一编码者 `01a0ff8e-b69d-7b02-a02a-afe7ef985583`；MC-01/05/09/10/12/13；[身份决策](ADR_G09_PLATFORM_LOCAL_SYMBOL_20261003.md)。**G09 与 G01–G24 总目标未完成。**

## 原失败与启动实证

前任访客脚本预建空 `data` 根，但 Native 只接受不存在的新根或带有效归属封印的旧候选。`.runtime/g09-account-ocr-startup-diagnosis.json` 精确复现当前旧 EXE 退出码2，stderr“既有目录不是受支持候选资料”，零文件、零监听。未修改该保护、未删除旧失败根。Native 创建本线程新根后首次普通窗口成功，证据 `g09-account-ocr-guest-native-create-{window,page}.json`。该次 EXE 4A8F7638/resources852C6E19已是历史阶段；本阶段最终产物见下文。

## 新代码结果

旧内部 `FUND` venue 下，五平台 fund ID 按平台区分，但使用相同原代码 symbol，公开确认第二平台时发生证券代码区间冲突。`g09-platform-code-red.log` 是实际业务红灯。新建 Listing 使用明确的 `local:<platform>:<原代码>` 内部来源符号；不猜同代码是否同证券，不削弱唯一性检查。原始文件与前台代码不加前缀，既有 fund/listing ID、schema5、金融快照/订单/现金语义保持。实现唯一在 `crates/storage/src/identity_funds.rs`；旧裸代码 Listing 在精确 profile/account/fund 绑定下继续复用。

## 本轮分层证据

| 层 | 实际结果与证据（`.runtime/`） |
|---|---|
| 五平台声明精度/公开存储 | `g09-declared-input-precision-cash-final.log` 1/1零ignored；五个隔离平台库各验证v1本地JSON与v2本人抄录；共10合法声明、80非法输入。超过JS安全整数、最大Decimal系数及28位小数原值保存/幂等/重开；JSON数值、超系数/精度、负份额、指数/千分位文本和零净值不能确认。订单视图与两订单表为零；独立现金哨兵1000.25、cash_events、trades前后与重开精确相等。最终与身份修复联合复验见下一行。 |
| 平台同代码/旧证券形状 | `g09-platform-code-legacy-reuse-final.log` 最终2/2零ignored，2.22s；同用户五平台SAME001保持5个不同来源fund ID、原代码和6份完整收据重开相等；在空夹具用公开证券仓储预置历史v1裸symbol Listing/证据，正常确认、同平台新来源复用、其他平台同代码新增后，旧Listing/evidence值精确保留。**收据由本轮新confirm生成，不是旧版本已生成收据字节基线；后者仍待历史样本独立核验。** |
| 精度/舍入相邻领域 | `g09-declared-input-precision-neighbor.log` Decimal 2/2、基金成本版本4/4；固定v1字节/版本、v2部分赎回舍入/尾笔消耗与不可表示均价边界；只增加验证，不改算法。 |
| 既有来源/恢复相邻 | `g09-platform-code-neighbor.log` 1/1零ignored，1.35s；公开基金资料确认、冻结、恢复、零订单/现金写入旧合同。本轮没有重跑全仓或Native认证专项。 |
| 普通Release | `g09-platform-code-release.log` exit0，Rust release阶段1m03s，固定D缓存/jobs1。存在原有Cargo产物命名/OpenSSL PDB警告；无构建失败。 |
| 当前产物/源码绑定 | `g09-platform-code-source-before-build.json` → `source-binding.json` 676个所列源码/配置文件构建前至实际运行后SHA零差；当前EXE实际SHA与schema2收据一致。此清单明确按脚本范围采样，未覆盖market-data源码，不冒完整依赖来源冻结。资源指纹由真实候选启动脚本重新核验。 |
| 当前EXE真实访客窗口 | `g09-platform-code-guest-{window,page}.json` / `.log`：PID149204，标题“南枫智投 · 普通候选”、非零句柄201005496/Responding；11模块导航、访客设置、960×760、Probe=false；唯一helper83632窗口0，finally已停止、5966/14593监听0。同本线程已封印guest根保数据重开；无登录/激活，不冒本人基金WebView操作。 |
| 保护/工作流 | `g09-account-ocr-startup-protection-after.json`：25protected SHA/bytes与四正式根330元信息零差；tracked205/deleted0；工作流审计exit0、HARD_ERRORS none，既有全局软警告不扩张整改。 |

当前普通 EXE `D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe` SHA `88DA4B56561D9DDFA6A8B61B9CD1095935F1AB5439713889CE73FB297AD9F499`；resources SHA `F07561EC6732CF497FC0AE887142744DF2E07BC94AB5E0F0011CEAE2CB65653D`；权威 `.runtime/windows-release-build.json`。未安装、签名或发布。

失败日志完整保留：第一版精度夹具在同用户跨平台同代码确认处失败，揭示上述真实身份缺口；第二版同库80条非法原件让早期文件落到 `fund_view` 最近30条外，公开历史读取断言失败。精度验证随后按平台独立小库完成，**隔离夹具不是历史可达性修复**。源码现在仍 `ORDER BY rowid DESC LIMIT 30` 无分页；本轮没有删除/清库/弱化候选、扩大精度或放宽身份校验。

## 唯一下一增量

G09资料历史可达性：>30条合成资料经公开来源入口全部可读、已确认收据精确可达、未确定写入核对不能以第一页“未找到”判不存在。必须采用有界分页/明确截断状态与精确对象读取；分页应在身份、存储、Native、正常FundPanel和功能审阅保持同一合同，不直接取消LIMIT或扩大整页。随后继续真实同步/导入校准主闭环：当前只读报告比较份额/NAV/日期，没有贯通成本/现金/在途差异解释、本人补录/校准、确认快照和旧误差记录；不能以OCR或资料归档代替完成。

真实平台格式/许可/准确性仍待授权原件；本次证明本地协议与合成输入，不称五平台官方格式全覆盖。G01/G03 Key P0、旧A禁复开、B不盲激活、G15首次本人GUI、schema5不可降级删表、四探针/清凭据/明文fallback/provider外发/connectedAndroidTest等门禁保持。新构建须冻结market-data等完整实际源码集合再绑定产物；不重复本轮已绿访客启动或精度边角。启动/阶段/接续重新核原主线实际model/thinking，保持唯一编码链与全WIP。
