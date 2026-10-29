# 本人只读恢复 NAV 历史列表交接

2026-10-11；唯一 writer 01a12a9d；交 ROOT 只读协调。MASTER/M3 仍 Active。

## 当前增量

- 原 authenticated Finance 增加 broker_nav_recovered_list / broker_nav_recovered；恢复库按 owner,id 排序，每页最多100份，101行只作 next 探测，after 必须32位十六进制。返回行复用原 JSON/SHA、来源、mapping、原协议与数字审计，以及原 nav_view；不写回历史。
- 普通库拒绝此路径；现有 owner/access、资产锁与 recovery_readonly 门禁复用。无 source/provider/token/live 网络调用；恢复列表不授予写权限。
- 正常 RecoveryPanel 增加低频默认折叠入口，显示期间、原币、期初期末NAV、净资产与原状态、历史协议和缺口；原回执二次折叠。每次替换一页，不累计无限历史。owner/candidate/blocked 切换清空并丢弃晚到回复。
- 更新原 ibkr_month_parsed_source 功能审阅项；无新常驻导航、Schema、金融模型或校准。

## 分层证据

- RED：正常 RecoveryPanel 缺少公开列表入口，真实交互失败；日志 .runtime/android-identity-qa/m3-recovered-nav-01a12a9d-ui-red.log。未声称 Native 缺动作的公开红灯。
- Native GREEN：.runtime/android-identity-qa/m3-recovered-nav-01a12a9d-final-native.json，complete=true、exit0、9.89秒；原合成 old.nfz/recovery.txt 经本人认证恢复与冷开，真实列表返回3份，逐份JSON等于原存储行；尾页空、非法游标拒绝、普通库拒绝、错access拒绝、写入拒绝，最终原行一致。只跑 --nav-source --restore-old-etf-nav 加 M3_NAV_RECOVERED_LIST=1 的窄分支。
- 修复后实例监控实际完整：三次启动可用commit均超过6.5GiB；最低7444959232字节；ownershipInstanceBound=true、ownershipUncertain=false、ownResidualPids=[]；四份加载监控源 before/after 绑定，稳定。没有操作外部进程。
- 最终 EXE SHA256：5a2aa4cc8815662eaef208bceaa3c3d46eb4f834be22aa05f4642bb4cd382a2b；实际 Finance DTO SHA256：feba5d0553cd805cd155c0cdb28be3369d5178eee0d549ef4c14d908b7e8142d。40份声明输入，不是完整依赖图。
- UI GREEN：真实 final-dto.json 在正常 RecoveryPanel 消费8项，加原入口1项，串行9/9、0 skip；owner/candidate/blocked 晚到回复和实际DTO损坏owner/协议/容量/cursor拒绝。未手造正向 Finance/List DTO。原始pre逐份完全等于实际Native receipt。
- 当前 TS GREEN：node --max-old-space-size=2048 node_modules/typescript/bin/tsc --noEmit。
- Native收据后仅前台声明输入变化：RecoveredNavReceipts显示原净资产状态、中文日期/股票策略/缺口，并让原JSON pre-wrap及overflowWrap:anywhere；BrokerMonthNavSource导出原缺口翻译供复用；真实DTO消费者增加相应文字与换行断言。中文主内容不堆内部code，原code仍保留于二次折叠原件。当前UI重新消费同真实DTO、9/9和TS通过，单独哈希绑定；Rust和监控声明输入无漂移。不冒称真实手机视觉验收，不重编译Rust。

## 保留的失败与限制

- 首次命令漏传 --restore-old-etf-nav，误运行旧NAV矩阵并在旧断言失败；list-native.json complete=false保留。不是列表验收或旧全套通过。
- list-correct / list-fixed 两轮失败，最终定位为夹具 position_db 会Close后重开普通库；曾加入的root参数限制也已按既有持仓列表移除，权限由原认证与storage恢复门禁核对。显式重选恢复工作区后窄分支通过；没有删改失败收据。本轮发生必要修复重编译，不能称只编译一次。
- 曾两测试文件默认并发启动导致Vite端口警告；最终 --test-concurrency=1 串行重核无警告。
- 日期显示新增断言曾识别原DTO为YYYYMMDD；显示函数同时接受YYYYMMDD与YYYY-MM-DD，保持原值于原件，最终串行9/9及TS重核通过。
- 原上下文门禁 failClosed：CONTEXT_AUDIT_FAILED；官方脚本报告 Inconsistent or negative token counters。未修改门禁/计数/授权；仅最小收尾，交接后不扩展工作。
- 真实旧v1库仍未验证；None/v1与旧v2语义复用原审计，当前新增列表真实样本为原3份v2，不能称覆盖全部历史协议或ETF-v3恢复样本。101份Native跨页、错owner原生请求与破坏归档SHA/协议的新增实际Native负例未单独执行；前台容量/协议/owner负例已验。
- 未生成新普通App/ABI/ARM安装产物；没有设备、AVD、真实IBKR、完整Query/全账户认证、M4或正式签名交付。旧partial和旧发行证据保持独立。

## 下一步

1. ROOT核对本交接、最小收据及上下文审计异常，再决定后续owner；不自建线程或发消息。
2. 后续窄范围补原生分页/归档损坏/错owner负例及真实旧v1材料；不重造正向旧金融档案。
3. 新App、相关ABI、设备与正式签名仍按原独立门禁验证。
