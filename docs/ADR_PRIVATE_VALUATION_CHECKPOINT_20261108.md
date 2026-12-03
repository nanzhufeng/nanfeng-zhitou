# 私人估值未决候选加密检查点

MC-07、MC-12/V07、MC-13；2026-11-08。范围是估值候选保存的失败恢复；不改变金融真值、认证策略、估值算法或正式发布权。

私人候选表单原先只在组件内保留输入和候选编号，回包丢失后冷重开无法精确核对。现在保存前先通过现有 PrivateTaskDraft 身份/访问门禁，把原表单输入和唯一候选写入当前身份的 TaskDrafts 加密库；精确回执返回后才派发候选。普通资料继续使用普通 namespace 检查点，不读写私人库；私人不使用 localStorage。研究草稿及现金检查点保持原类型和入口。

TaskDrafts 本地辅助库新增版本 3 的 private_valuation_drafts 表，按 owner/catalog/entity 隔离，revision 比较交换；清除保留版本墓碑，旧页面不能重建。最多 32 份非空记录，每份 196608 字节，输入字段和候选采用白名单及既有 Core 类型反序列化精确往返校验。金融账本 Schema 不变。版本 1/2 迁移与已有草稿保留。此检查点仅保存发出前的候选及原表单，不是任意未提交编辑的自动保存，不纳入正式研究目录、账本备份或导出。

重开需要原生重新授权；恢复不勾选确认，不恢复发布预览/取消令牌，也不自动重发候选。正常保存或精确读回后清除检查点；确认原候选不存在时允许原编号重试。检查点读取或写回不明时原记录保留，表单显示具体恢复动作。会话/范围变化时拒绝迟到检查点回包继续触发业务保存。

所有者：storage/private_task_drafts 的估值类型通道负责持久化；mobile_identity 与 identity_client 沿既有 PrivateTaskDraft 门禁；Identity 注入 PrivateDraftContext；ValuationCandidateForm 消费检查点，ValuationPanel 保持唯一候选保存/核对路径。没有后台、Provider 或金融写入入口扩张。功能审阅复用既有估值条目，没有新增常驻入口。

验证证据与缺口见 thread147/acceptance-summary.json。独立加密库迁移不是正式包交付；Windows 镜像需 Windows 编译/运行，Android 原生桥、实际身份/钥匙串、完整 Workspace 和真实两研究组仍须独立验收。回滚沿 thread147/before；新辅助表不含正式金融事实，不能为回滚删除用户已保存的检查点或覆盖其数据库。
