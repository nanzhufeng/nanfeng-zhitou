# 身份偏好与非凭据 AI 配置独立备份恢复

状态：实现中，尚未交付。对应 MC-09/10/12/13/14/16/18；不修改 MC-17 路由、模型职责或普通/金融包协议。

当前普通与金融包均明确不含 PrivateWorkspace 偏好或独立 AI 服务配置。2026-10-07 公开 Native configuration_backup 请求实际 unknown variant；当前 prefs0/AI0 的精确保真不能替代事故前 prefs10/AI2 恢复，也不能替代非空配置恢复能力。

唯一所有者仍为 workspace_preferences、ai_service_settings 和原 PrivateWorkspace。备份不是整个身份数据库：只读取已验证的偏好及安全 AI 服务定义，创建独立的白名单加密快照，复用现有 ManagedVault/SQLCipher/RecoveryCode 容器与恢复材料；不新建密码学体系，不备份 IdentityCache/private_sample/身份会话、凭据引用、APIKey/token/password/grant、连接回执/session_hash 或系统授权。

AI 可回导 DTO 仅含 role、display_model、provider、endpoint、model_id；沿原 MC-17 和服务配置校验。原有绑定配置与待绑定定义都须完整保存，不能恢复成空 services 冒成功。导入定义一律进入原 ai_service_settings 所有者的待绑定状态，明确提示需重新配置凭据；不复用备份时的授权或连接验证，不访问 Provider，不自动打开 AI/通知执行。当前原绑定定义/系统凭据仅在明确确认应用配置后改变引用，系统密钥本身不删除或导出。

同一身份的 authority/user_id 来自原已授权 Profile，包内声明不能替代鉴权。路径由 Native 解析，UI 不接受任意路径。每包 1MiB、快照 JSON 64KiB，输入读取前有界，外来 schema 先按可信专用模板校验再读配置；未知版本/损坏/异身份显式失败。系统文件保存、取消、选择和未知回执沿独立配置 scope，不混用普通或金融目录。

选回→原恢复材料预检/差异→取消不发布→明确确认新加密只读审阅目录→冷重开同目录。查看不改当前偏好/AI配置。可选“应用到当前设置”仍经原所有者一次事务双 revision CAS、差异确认，AI 强制关闭，服务进入待绑定；过期预览/重复确认/未知结果不自动重发。与当前安全配置完全相同时采用已核实的无变更结果，不为验收重建或推进当前0 revision。

验证须含非空隔离样本的偏好/AI定义、当前源不写、无凭据字段、异身份/坏材料/版本/大包拒绝、预检取消/碰撞不覆盖、完整只读恢复与冷重开、CAS冲突原子回滚、原有真实配置/金融/普通/profile保真及手机正常系统文件链。Android 永禁 connected*AndroidTest/主设备操作，Node 2048MiB 串行、固定 D 缓存；真实旧资料恢复仍按材料层阻断，不跳过功能。

代码回滚依既有 WIP/Git，不回滚业务资料。已保存包、恢复材料、真实源与轻证据不按缓存删除。共享治理基线的技能引用路径本机不存在时，以当前项目总控/专项 ADR 和真实接口为准，不臆造跨项目目录。
