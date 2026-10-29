# G09 实际现金来源：认证恢复边界、合并与旧配置发现

唯一串行后继 `01a10152-0f2b-7171-a94a-5ba9d30a7584` 已创建；派发前动态主线 `gpt-6.1-sol / medium` 显式双参数，真实ID回读exit0/targetVerified=true，主动wait实际active/inProgress/error=null且已发启动核验说明。前任50.31%已停止全部产品操作，仅文档收口；后继独占Native/UI与后续完整G01–G24。新16SHA capture/verify零差，25protected/330正式元数据零差、workflow hard_errors=[]；三入口旧969596/141495/145656bytes全部suffix保持，WIP1049/deleted0。

2026-10-03；唯一串行编码者 `01a1013f-371f-77c3-bca7-551e61e1126e`，原始只读主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。启动/阶段动态双方 `gpt-6.1-sol / medium`、exit0/targetVerified=true。MC-00/05/09/10/12/13；[基本存储](G09_ACTUAL_SETTLEMENT_SOURCE_STORAGE_CHECKPOINT_20261003.md)、[ADR与可信边界](ADR_G09_ACTUAL_SETTLEMENT_SOURCE_STORAGE_20261003.md)。完整 G09/G01–G24 未完成。

## 实际新增与验证

新增内部 `crates/storage/src/fund_settlement_source_recovery_contract.rs`，使用真实 private financial_migrations catalog、同 Keys 合成加密数据库与 ManagedVault 包。包先通过 VerifiedBackup 认证，再运行金融恢复语义审计；没有扩大公开 API 只为测试。错误比较与七个真实 rowid 前缀截短均重算 ID/SHA；截短用真实 prepare 重算指纹和比较，保留原 publication capsule。八种包恢复拒绝，sentinel 和目标目录不变、完整 ById/业务备份拒绝、Journal 字节不变。**七个前缀这组证明本地独立 capsule 能识别单独 body 改写，不证明 capsule 同时被改时的安全。**

同毫秒全自洽替换攻击：追加前保存合法 preview，同毫秒追加申购订单/确认/终止、第二个 58 元真实现金腿，确认完整 preview，随后同时替换 body 与 capsule 成先前合法 preview。认证通过，金融恢复 prepare **接受**。拒绝期望真实 red 为 1 passed/1 failed、exit101。已在 ADR 记录独立可信锚的缺口；最终把此案例明确作为威胁边界观测，不把测试名/断言调整冒作修复。没有引入第三个同库哈希或改变恢复/认证协议。

新增 `fund_settlement_source_profiles` 只读发现：精确本人基金账户、只列已审计实际来源收据所在配置、计数与最近审阅时间、稳定 configured_ms/profile_id 排序、30 条分页、精确游标与时间范围。旧配置不会因新空配置消失。当前验证了一个旧配置两条来源/新配置无收据不列、早知识时间计数1、错账户/游标/时间拒绝、同Keys readonly恢复及重开；**尚未做31个不同配置跨页专项**，不把旧34条同配置收据分页称为本次配置分页证据。

新增来源 merge 公开合同：同基金及跨基金（同本人精确 profile/account）、40+58 两个独立分配共享一个实际98现金。第一份分配不完整时 Unknown；同毫秒第二份发布后未确认来源 stale，第一份已确认冻结仍 Unknown、当前完整 Matched98。两个分配明细/未知fee保留；现金只增加98，不冒196。完整新来源及旧不完整来源同Keys readonly恢复/reopen保真。金额与完整性继续复用核心 compare/assess/merged_cash_complete，无新增结算/现金写逻辑。

| 本轮实际证据（`.runtime/`） | 结果与边界 |
|---|---|
| `g09-settlement-source-recovery-initial.log` | 夹具 Ledger 未释放导致 InUse，0/2；不是有效产品 red，随后释放独占锁 |
| `g09-settlement-source-recovery-public-red.log` | 1/2、0ignored、11.56s、exit101；八类 body 改写拒绝通过，同毫秒 body+capsule 自洽替换拒绝失败，实际被接受 |
| `g09-settlement-source-recovery-final.log` | 2/2、0ignored、11.63s、exit0；一项八类拒绝、一项接受攻击的威胁边界观测，**不是漏洞已修复** |
| `g09-settlement-source-profiles-red.log` | 缺公开方法 E0599、实际exit101；有效接口red |
| `g09-settlement-source-profiles-green.log` | 1/1、0ignored、1.51s、exit0；旧配置发现/精确计数及同Keys readonly恢复重开 |
| `g09-settlement-source-merge-new.log` | 1/1、0ignored、4.75s、exit0；一个用例顺序验证同基金/跨基金、不完整/完整、same-ms stale/freeze/current及实际恢复重开 |

Rust固定 `D:/CodexBuildCache/nanfeng-zhitou-target`，scripts/cargo.ps1/taskArgs真数组/jobs1/RUST_MIN_STACK8388608/testthreads1/实际LASTEXITCODE/finally恢复，无并行编码/构建。启动C/D56.26/401.74GB可用，目标App进程0；未App构建、guest、本人金融GUI或外发。未重复旧6/旧申购/旧merge/旧核心绿。旧18SHA启动verify零差；本轮合法改源文件/测试/ADR后另建新manifest，不重capture旧manifest冒新层当前。17核心启动verify零差。

## 下一唯一串行纵向与总目标

1. 先动态核原始主线 model/thinking 与真实自身ID，检查全WIP、25保护/330正式元数据及新manifest；当前不是安全完整新增存储验收。读取本 ADR 已实核的自洽替换边界，不能再假定 capsule 是签名。
2. 本地认证 Native：新增实际来源 prepare/confirm/page/ById/original/profiles 真实 DTO、会话隔离、只读恢复精确允许列表；生成真实合成 DTO 后正常 FundPanel 父 UI、dirty 锁定/失联精确完整同内容回读、旧配置原件入口/功能审阅。Native/UI尚未改动；后续层不能隐去可信来源仍未闭合的事实。
3. 配置跨页专项仍缺。若补31+来源配置，先衡量夹具资源和固定缓存，不复跑旧34同配置合同冒配置跨页。已确认未到账独立来源仍缺，不能 confirmed_value 或确认减实际构造余额。不得因独立可信锚缺口无限停在 G09；完整总审计 G01–G24 逐项继续其他已授权本地缺口。
4. 原始包有密钥主体全自洽重写的拒绝须事先可信外部指纹/签名锚及真实发布序列，认证/恢复 ADR 和用户需求决定尚缺。真实许可/抄录OCR准确率、本人金融GUI、旧发行receipt字节/签名发布仍缺授权样本；只列阻塞，不编造验收。

全WIP保留、无删除；手工apply_patch、显式真实checkout/UI workdir，禁父Git/subagent/worktree/reset/clean/整树缓存复制。G01/G03KeyP0/G15/schema5/四探针/910凭据/明文fallback/provider外发/正式金融数据/本人GUI/设备及所有环境connectedAndroidTest门禁保持。阶段转交前停止所有产品操作，仅文档和唯一串行接续。

交接回核：第一次无锚点后继说明误追加末尾，三入口suffix保护失败，capture与verify明确失败；手工apply_patch移除误追加、恢复原suffix全部true，再用首行锚点加在入口。失败未冒绿色证据。最后更新新16SHA manifest，后继后续合法扩展应另立阶段manifest，不覆盖此历史验收范围。
