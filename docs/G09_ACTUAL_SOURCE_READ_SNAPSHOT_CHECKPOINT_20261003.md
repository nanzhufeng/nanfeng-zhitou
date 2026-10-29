# G09 实际来源完整审计：读快照内当前结算前缀复用

2026-10-03；唯一串行编码者 `01a10217-0f8b-7761-91a3-d3e173626f92`；MC-00/05/09/10/12/13。[实施 ADR](ADR_G09_ACTUAL_SOURCE_READ_SNAPSHOT_REUSE_20261003.md) 拥有范围和兼容边界。本阶段只闭合一个来源审计成本增量，G09 和完整 G01–G24 未完成。

已确认 `vault.rs::read/read_domain` 不自动开启读事务。生产 `records()` 现在在 autocommit 时建立 Deferred 读事务，已有确认/恢复事务则沿用；完整来源 body/capsule 和所有冻结证据在该快照内检查。仅复用当前完整结算 rowid 前缀的成功 canonical 审计结果，最多保留一份 Vec；旧前缀仍逐次调用原 `receipts_prefix()`，不从当前全集裁剪代替旧审计。全部来源记录仍先审计再筛选；当前订单事实、时间 floor、同毫秒、冻结/当前双前缀、Journal/别名和字节指纹仍检查。返回或错误时释放缓存和读事务，不跨调用/写入/事务/连接缓存。不改 schema、冻结版本、核心比较、Native DTO 或前端算法。

公开新增“读取→后续真实结算/来源确认→重读”合同：后续发布可见、过去知识时间仍为旧集合、旧 ById 和原件完整字节不变、现金1196.25。现有8配置合同保持真实配置/归档/订单/确认/现金/独立原件/来源确认，精确集合、每配置1条、现金1784.25、原件两原文、备份/认证 readonly 恢复/重开全字节及拒写。最终 Release 2/2、零ignored，新增合同0.62秒、8配置21.09秒；七项相邻 Release 7/7、零ignored：错误比较和七前缀认证恢复拒绝、同毫秒全自洽重写仍可接受的威胁边界观测、重复确认/重开、stale、Journal冲销、split、merge。它们保持可信锚缺口，不冒恶意恢复已修复。

本轮优化前 Release 两项2/2，新增0.72秒、8配置26.60秒。最终单次8配置成本：profiles1.412425→0.888723秒（37.08%）、page1.512922→1.264655（16.41%）、ById1.531695→1.488420（2.83%）、original1.455670→1.170115（19.62%）、恢复准备1.447416→1.214018、确认1.554506→1.457593、readonly重开1.451426→1.243744。总测试26.60→21.09秒约20.71%。两次单样本不是统计分布、普通GUI性能或31配置预测；5480.31秒31配置测试未重跑，不扩大规模继续长期性能调研。

保留过程证据：首次runner漏`--release`，debug新合同/8配置都1/1（1.49/79.09秒），不混入Release比较；中间多前缀缓存版本Release2/2、8配置17.55秒，但为避免累积历史前缀内存，最终收窄为一份当前完整前缀，17.55不是最终实现证据。已有日志不覆盖，未制造缺功能red→green。

普通Release经唯一`scripts/app.ps1 -Mode release`实际exit0、1m11s，固定D缓存/jobs1/stack8388608、目标EXE零进程/盘空间预核，765项构建前后inputs零差。新EXE `BF76E67C6099C23EF23D4224172ED1B918CE448C494282CA719B1109242825E4`，resources `858B5C2F28DAF28AFB7F5875EB700073FFBFE6C273C5A3A1A4599354F0D19789`。5994为TimeWait预检拒启动；5995初次验收因脚本漏建候选父目录，Native路径保护退出、无窗口，失败JSON保留，不冒产品red。补齐独立父目录后5996真实PID153776、标题“南枫智投 · 普通候选”、非零句柄/Responding、自有helper161508无可见窗口、finally清理listener0通过。仅普通隔离启动，不是本人金融GUI、安装升级、新平台Key或签名发布。

新审计`.runtime/g09-prefix-snapshot-audit.py`拥有本阶段证据/成本/输入绑定/历史suffix；老NativeApp14与G10核心25零差、25protected/330正式零差。旧G09延迟9SHA仅本次生产fund_settlement_source.rs与延迟合同新增公开行为测试为有意差异，旧日志/收据不重capture；旧31合同仍仅此前两行路由、剥除精确原SHA。三入口979692/150489/153477bytes完整suffix及更旧三代保留，所有WIP保留。工作流hard_errors=[]，原全局体积/元数据软警告未扩大治理。

下一回完整[G01–G24接续图](G01_G24_SERIAL_CONTINUATION_MAP_20261003.md)/原24行总表选择主闭环。当前源码已存在liabilities.rs、liability_cash_bindings.rs、financial_summary.rs::NetWorthReport及LiabilityOverview.tsx，不能称尚无负债/范围净资产；先核实际公开合同与剩余资产/负债/贡献差距，不重复已有G15 HTTP、G21有限重试或已绿XIRR。新KeyP0禁止循环试Key/旧A/B/清910凭据；独立未到账金额、真实来源许可准确率/本人GUI/发行receipt/可信锚/签名发布仍需具体输入和授权，不能造余额或加同库hash。全部正式数据、provider外发、凭据和设备门禁保持；所有环境禁止connectedAndroidTest。
