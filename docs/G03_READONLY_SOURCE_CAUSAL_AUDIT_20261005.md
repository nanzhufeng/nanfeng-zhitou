# G03 新 Key 错误 8：源码与保留证据的只读因果审计

2026-10-05；串行执行者 `01a108c3-9b79-71b2-9b24-666db4efb4d8`，原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。前任受限 worker ready=true 后开始；真实环境模型门禁 exit0/targetVerified=true，双方 actual gpt-6.1-sol/medium。MC-00/09/10/12/13；IdentityCache/ManagedVault 拥有初始化恢复，WindowsKeyStore 拥有系统凭据适配，Windows 凭据服务拥有 API 执行结果。本轮只读核验源码、锁定依赖与既有诊断，不启动 App、不调用系统凭据 API、不读凭据 blob、不运行产品测试，不修改生产代码。完整 G01–G24 尚未完成。

## 已确认事实

接管 32 份新证据哈希零差；当前普通 App 构建前的 863 份源码输入逐字节/哈希零差，1351 项接管 WIP 原路径保持。三大入口原 bytes 保持。实际审计收据为 `.runtime/g03-readonly-source-receipt-01.json`，生成器为 `.runtime/g03-readonly-source-audit-01.py`；它没有系统凭据 API、产品启动或四探针调用。

当前普通入口的源码调用链为 `IdentityCache::open → ManagedVault::create/open → WindowsKeyStore::create_random/create → Entry::set_secret → windows-native-keyring-store 1.1.0 Cred::set_secret → save_credential → CredWriteW(flags=0) → GetLastError → PlatformFailure → App 固定反馈`。适配器使用应用 namespace、Local 持久化和原 32 字节密钥；锁定依赖使用 Windows 库的 CREDENTIALW 类型，没有在 App 手写凭据结构布局。写入前已有条目拒绝覆盖，失败恢复沿原 initializing.json 的同 KeyId；没有源码证据表明同根重试每次生成另一个 KeyId。

2026-10-02T05:55:18.3287308Z 的既有 causal receipt 记录四次独立调用：App Local 32 字节、App Session 32 字节、独立 namespace Local 32 字节、App Local 空 blob 均写入失败，Windows 错误均为 8，之后 target 不存在。前后凭据计数 922/910 相同，正式目录 330 文件元数据相同。这些是旧运行证据，本轮没有重跑，不能当当前计数或当前系统健康状态。

已有 reference audit 仅覆盖 14 个候选根、111 份代际记录、37 个匹配的 namespace target；另外 873 个条目归属未知。未匹配不代表孤儿，不授权删除，也未证明它们均由验收程序生成。原审计和历史日志全部保留。

## 因果判断与未证事项

四次旧调用不依赖同一 Rust 适配器；其中独立 namespace、空 blob 和 Session 也失败。因此“仅 App namespace 错误”“仅 32 字节 blob 问题”“仅 Local 选择问题”“仅 Rust 适配器问题”不能独立解释这组旧结果。该判断不排除多个原因并存，也不证明当前每个调用都正确。

微软将 [Windows 错误 8](https://learn.microsoft.com/en-us/windows/win32/debug/system-error-codes--0-499-) 定义为执行该命令所需的内存资源不足。[CredWriteW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew) 失败应读取 GetLastError；[CREDENTIALW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw) 定义原生字段。上述文档不提供本机 922 个条目已触及容量上限的证据。资源/内部限额、凭据服务或用户 profile 故障、调用环境/token 和并发资源故障仍未区分；错误 8 的根因未确认，新 Key 写入未恢复。没有根因支持时不更改依赖、凭据后端、持久化策略或加密设计，不扩分页、不清 910 条目、不用明文/Session fallback。

## 当前缺少的最小证据及其影响范围

| 层 | 最小缺失证据 | 当前能否代替 |
|---|---|---|
| G03 Windows 新 Key | 一次有界、脱敏的 Windows 侧故障追踪，定位 CredWriteW 返回 8 的具体原因；获准处置后原 Local 合同的新 Key 创建/读回成功 | 旧四探针、错误文案和内存 Keys 均不能代替；本轮未作系统干预 |
| G16 普通已登录金融 IPC | owner 绑定的普通 App 实际认证、正常金融请求、实际异常、重开回读收据 | 身份服务 18 HTTP、来宾诊断和 Runtime 内存 Keys 不能代替；新 Key P0 阻此实际登录路径 |
| G16 生产 panic 隐私 | 可安全重现的真实生产 panic 来源及其实际 stderr/诊断传播 | 九 worker 普通 Err 的空 stderr 不涵盖 panic；不添加生产故障注入开关、不全局 hook 静态掩盖 |
| G08/09/10/11/13/18 的真实来源 | 获授权的实际来源副本、支持格式/字段与日期口径、人工核对依据；必要的许可和准确率证据 | 合成 CSV/PDF/PNG 和算法 golden case 只能证明对应工程层 |
| G05/06/07/14/15/17/20/21/22 的真实环境层 | 对应本人 GUI/OS/异机新 Key/服务权限/安装升级与正式签名等专项收据 | DOM、同设备恢复和普通窗口烟测不能扩大到这些层 |

以上只阻对应层；G23 V10 按 MC-12 独立后置，房产/私募/保险首版不做。完整原 24 与当前能力表继续有效，本审计不把它们全部标完成。实际来源选择已向南烛枫提出，当前没有由任务消息授权外部发信或真实数据操作。缺少真实样本时不从合成样本推定真实格式通过；缺少生产 panic seam 时不继续微枚举已有 green。后续依用户提供的具体来源或可复现故障证据推进相应主要闭环，而不是重复旧四探针、九 worker、服务启动、来宾/PDF 诊断或坏历史绿色枚举。

## 保护与验证边界

全部新文件由手工 apply_patch 创建，原三入口不 prepend/重编码；当前能力索引仅追加路由。没有新的行为红灯、生产修复、构建、截图、安装或发布，不以静态审计冒行为验收。历史单 log 事故仍为 historicalLogProtectionPassed=false/singleLogKnownExceptionAuthorized=true，不改旧 log/manifest，不冒恢复。永久禁止 connected*AndroidTest。
