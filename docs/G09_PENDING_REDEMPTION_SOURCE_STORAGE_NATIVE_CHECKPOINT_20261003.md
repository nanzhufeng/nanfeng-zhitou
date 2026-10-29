# G09 赎回申请份额来源：存储、恢复与认证 Native 检查点

2026-10-03；唯一编码者 `01a100da-5de7-7952-be43-2d23e5c1d5d6`，原始只读主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。MC-00/05/09/10/12/13，Import/FundOrder保持各自事实所有权。[存储ADR](ADR_G09_PENDING_REDEMPTION_SOURCE_STORAGE_20261003.md)、[核心检查点](G09_PENDING_REDEMPTION_SOURCE_CORE_CHECKPOINT_20261003.md)、[输入矩阵](G09_SUPPORTED_INPUT_EVIDENCE_MATRIX_20261003.md)。正常UI未接入，完整在途、G09和G01–G24未完成。

## 实现与兼容

新增独立 `fund_pending_redemption_source_reviews` 表，在明确确认事务内按需安装不可变触发器，不提升schema5，不改旧申购/裁决序列化。Draft须精确statement_id，审计已确认基金文件及receipt取得catalog/fund；同owner/account/profile/currency与原件ID/SHA、本人定位映射理由绑定，不接受UI任意基金身份或按代码猜映射。份额与现金、申购金额、估算和实际结算保持独立。

复用fund_pending_source原件/账户与四类真实rowid前缀审计，仅将必要内部方法改为crate可见；旧申购指纹/格式不改。预览绑定基金声明、配置、四前缀及完整事实指纹；prepare→明确confirm事务复核→完整同ID同内容幂等→完整ById/30历史/精确原件。冻结比较独立于当前差异，同毫秒后来请求/确认/撤单使未提交预览stale，已提交freeze仍保真。

金融恢复审计追加新来源；无新记录时旧审计字节保持。重算SHA/预览ID仍须真实语义重放，截短四前缀不得遗漏严格早于审阅时刻的身份事实及规范记录。同毫秒后来发布可不进入旧freeze；本地时间/SHA不证明外部签名或同毫秒内部篡改顺序。真实同Keys加密恢复后两次重开只读，旧申购receipt/现金事件字节保持。

六个认证Native操作：fund_pending_redemption_source_prepare/confirm/page/by_id/original/profiles。四个查询加入恢复readonly允许列表，prepare/confirm仍禁；身份/会话/锁定/异主门禁复用真实入口。按精确账户发现只承载赎回收据的历史配置，配置更新后仍可读旧原件；不改变活动配置或决定唯一来源权威。

## 本轮实跑

| 合同 | `.runtime/`证据 |
|---|---|
| 首公开storage red | g09-redemption-storage-public-red.log：缺独立模块/方法E0432/E0599，exit101；真实公开合同，不是路径错误 |
| 首storage green | g09-redemption-storage-first-green.log：1/1零ignored，0.33s，exit0 |
| 最终公开storage | **g09-redemption-storage-public-final.log：5/5零ignored，12.00s，exit0**。精确12.5对12.25差0.25、其他基金/申购隔离、12类身份/单位拒绝、Unknown/integer_text、同毫秒请求/确认/终止stale、34条30+4分页、完整ById/原件、同Keys恢复两次readonly重开、旧receipt/现金字节不变 |
| 语义恢复 | **g09-redemption-recovery-semantic.log：1/1零ignored，4.02s，exit0**。五类合法加密恶意包（错误比较/四前缀截短）VerifiedBackup通过但金融prepare拒绝，不发布工作区、哨兵/现金保持。截短样例用内部prepare生成真实对应核心结果及指纹后重哈希，不只测坏SHA |
| 相邻申购storage | **g09-redemption-storage-adjacent.log：17/17零ignored，47.71s，exit0** |
| 首Native red | g09-redemption-native-public-red.log：真实身份入口未注册新action，0/1 fail，exit101 |
| Native readonly安全red | g09-redemption-native-readonly-red.log：恢复后ById被遗漏允许列表拒绝，0/1 fail，exit101；只补查询允许列表，保持写入禁止 |
| 最终认证Native | **g09-redemption-native-final.log：1/1零ignored，1.29s，exit0**。确认/幂等/完整ById及absence/锁定重开/异主异会话/Number拒绝/迟录确认当时当前分离/新配置历史与原件/真实恢复重开readonly；仍有既有15编译warnings，未扩大修复 |

g09-redemption-native-dto.json由真实认证合同生成：profile/active_profile、profiles/restored_profiles、original、preview/receipt、lookup/absent、page/restored。时间前缀及精确份额字符串；合成工程DTO，不是本人业务GUI。旧申购Native DTO未重跑或覆盖。本轮未改前端产品源码，未App构建/guest/安装发布。

固定Rust缓存D:/CodexBuildCache/nanfeng-zhitou-target，经cargo.ps1，jobs1/RUST_MIN_STACK8388608/testthreads1、真taskArgs数组、LASTEXITCODE/finally恢复。启动C约56.50GiB/D约402.63GiB可用，App进程0。最终25protected/四正式根330metadata零差，WIP1035/deleted0全保留；旧核心17SHA本轮verify零差。旧申购/Native源码因显式扩展变化，不能将旧31/20源码manifest冒本轮快照；新manifest另绑定最终字节。

## 下一唯一纵向

同G09正常FundPanel低频赎回入口：选择精确已确认基金声明及账户原件，申请份额/截止/本人定位理由→prepare真实DTO→明确confirm→冻结与当前差异→历史配置/30分页/readonly原件。沿父draft dirty、锁定/换身份/切配置保护；失联只通过complete精确ById完整同内容核对才解锁，不凭第一页没找到判未提交或盲重提。同步功能审阅去留/入口理由，无新常驻导航。先真实Native DTO的正常父UI red→DOM/TS/必要相邻风险；Node每子进程2GiB/concurrency1。不要永久停在storage或重复旧guest。

随后总审计完整G01–G24。赎回申请份额不代表已确认未到账或分次/合并结算，那些来源合同仍缺。真实格式许可准确率、本人GUI、旧发行receipt字节/发布等授权样本不能补造；仅外部阻塞时记边界继续其他授权G项。申购裁决evidence_current不代表唯一采用，相反选择可共存且conflict不消；唯一采用/修订须独立ADR及本人决定。

58.83%阶段切换停止全部产品操作，仅文档和唯一串行接续。下位以env真实CODEX_THREAD_ID动态核主线model/thinking，exit0且targetVerified才操作；每命令显式checkout或UI workdir，父目录仅容器，禁父Git/subagent/并行coder/worktree/reset/clean/缓存复制，源码/测试/文档/临时脚本手工apply_patch。G01/G03KeyP0/G15/schema5/四探针/910凭据/明文fallback/provider外发/正式数据/设备及所有环境永久connectedAndroidTest门禁保持。
## 唯一串行后继

后继 `01a100f9-fecf-7a93-ab31-bcf348d3dbc6` 已创建；派发前动态读取原主线gpt-6.1-sol/medium并明确双参数，创建后真实ID回读exit0且targetVerified=true。主动wait快照active/inProgress/error=null，已开始启动只读门禁。前任停止全部产品操作，仅补本交接与证据capture；无并行编码链。后继继续正常UI及完整G01–G24，原始主线无需回复。
