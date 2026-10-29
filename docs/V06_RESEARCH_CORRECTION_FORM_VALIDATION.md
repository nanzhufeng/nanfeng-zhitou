# V06 本人证据纠错与待重评

## 范围与所有权

MC-06 要求补充／纠错生成版本并保留旧引用，新信息进入待评估而非改写旧版理由。本次沿用 core::research 的 supersedes、pending_evidence_ids 与原 Native 授权保存，不增加新的版本规则或数据库迁移。

- 本人证据表单显式选择被纠错证据，默认新增不关联；选择纠错后填写完整新版本，可以继续引用已归档原文，不覆盖任何旧证据。
- 生成器快照旧证据及其他输入，拒绝跨身份／目录／证券、未来采集、自我替代或无效 ID。旧记录存在性与完整链仍由 Native 验证。
- 新记录保持新的 ID，通过 supersedes 关联；正文阅读显示该关联，功能审阅同步。旧正式研究的引用保持旧版本，新纠错进入待重评；不自动发布，不伪称已重新评估。

## 自动验证

- research-evidence-correction-red.log：预期 supersedes 为旧证据 ID，而原实现返回 null，行为红灯。
- research-evidence-correction-green.log：6 passed，新增关联、旧记录不变及拒绝路径；既有来源／原文／摘要／UTF-8／模型出处和异步输入合同仍通过。
- research-evidence-correction-form.log：UTC/CRLF 2项与表单呈现1项通过。
- research-evidence-correction-document.log：正文呈现1项通过，包含显式纠错关联、保留旧引用与文本转义。
- research-evidence-correction-core.log：现有研究核心8项通过，其中 metadata_only_evidence_correction_appends_a_version_and_preserves_old_publication 明确验证旧正式版本不变与新待重评 ID。
- research-evidence-correction-check.log 和 research-evidence-correction-build.log：TypeScript 与 Windows debug/no-bundle 构建通过。

## Windows 隔离验收

根 `.runtime/v06correction-a-20260912`，日志 research-evidence-correction-desktop-a.log，句柄98331退出0；result.json 16项通过并匹配当前EXE。用本人表单生成并保存纠错，未保存前facts不变、保存后旧证据及正式版本全对象不变、新版本待重评；重启和加密恢复只读重查均通过。research-correction-pending.png 已检查，旧版本统计与新待重评ID清晰；页面错误0、Native/服务stderr空、受控进程及端口0。

下一步补人工重评候选引用纠错证据→正式发布新版本→待重评更新的实际路径；本次仅验证纠错进入队列，不把它称为已完成重新评估。

真实资料、外部来源核验、AI 调用、设备和发布均未使用；本次不代表 V06 或全总控放行。
