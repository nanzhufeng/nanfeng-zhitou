# V06 本人研究候选录入

对应 MC-06；继续使用既有 research 候选／正式版本边界，未改金融、冻结或来源分组算法。

## 本次范围

- ResearchCandidateForm 在原资料折叠区填写标题、正文、时间范围、价值驱动、假设、风险、失效条件、催化剂及监控指标，各组每行一项。
- 证据默认“不引用”，必须明确选择支持／反证／中性；不自动选中所有证据，不代填投资判断。
- researchCandidateDraft 生成完整 ResearchFact 候选负载，绑定当前 scope、Thesis、分支和已有父发布版本，作者固定当前本人；引用精确证据记录的摘要并按 ID 排序，Native 再次验证。
- 输入和上下文在异步摘要前快照；拒绝空／重复／未知／跨范围／未来证据、缺失立场、必填要点和非法标识。编辑撤销待核对 JSON 与授权；切换研究 ID／分支也撤销，异步代次不回填旧结果。
- 生成不保存，原授权入口保存不等于正式发布；既有人工发布预览和确认保持不变。功能审阅同步，白色输入区与绿色局部按钮沿用现有样式。

## 验证

- research-candidate-draft-red.log：未实现函数的预期红灯。
- research-candidate-draft-green.log：3 passed，完整 Native 负载、拒绝路径、精确引用摘要和异步快照。
- research-candidate-form-view.log：1 passed，六组必填要点、默认不引用、禁用生成、文本转义和不发布边界。
- research-candidate-form-check.log 与 research-candidate-form-build.log：TypeScript 与 Windows debug/no-bundle 构建通过。
- Windows 验收根 `.runtime/v06candidateform-a-20260912`，句柄20358退出0，research-candidate-form-desktop-a.log 通过；result.json 15项通过并匹配当前EXE。本人填写／显式引用／生成不入库／编辑撤销授权／原入口保存／人工发布，以及正文与来源分组重启、加密恢复只读均通过。目标 research-candidate-form.png 已检查；页面错误0、Native/服务stderr为空、受控进程与端口0。

真实来源、实际投资数据、AI 调用、设备和外部发布不在本次范围。本次不代表 V06 或总控方案整体放行。
