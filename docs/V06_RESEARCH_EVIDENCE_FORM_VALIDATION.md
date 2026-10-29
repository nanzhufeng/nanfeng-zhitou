# V06 本人证据录入验证

对应 MC-06 研究证据链；领域所有者仍为既有 research 原报告、证据与授权保存。本增量仅填表生成完整 ResearchFact，不修改冻结、来源分组或金融算法。

## 实现边界

- ResearchEvidenceForm 放在原研究资料折叠区；先显式选择已归档原报告，再选只读正文片段或显式采用全文。来源、原文、发布时间、摘要及原报告 ID 继承原记录，不制造新独立来源。
- 手工填写标题、作者、公共事实／作者观点／模型推断与 UTC 适用区间；模型推断须有原模型和提示版本，无模型调用。新增证据 supersedes=null，不冒充更正旧证据。
- 编辑清除父级待核对 JSON 和授权；异步生成使用代次与入口快照防止旧输入回填。原有复选授权及保存入口仍为唯一入库路径。
- UTF-16 选区严格转换为 UTF-8 字节位置，半个 emoji 拒绝；Windows CRLF 映射回原始正文，原文件不改写。二进制不冒充文本。UTC 保留毫秒并拒绝无效日期滚动。
- 功能审阅已同步，使用现有白色输入区和绿色局部按钮，不新增常驻导航。

## 当前证据

- research-evidence-form-draft.log：5 passed，覆盖完整 Native 负载、精确中文／emoji 选区、来源范围与摘要拒绝、模型出处、异步快照。
- research-evidence-utc.log：2 passed，覆盖日期精度、无效日历和 CRLF 位置映射。
- research-evidence-form-view.log：1 passed，覆盖空来源、禁用与不自动写入的呈现；首次命令日志路径层级有误，未执行测试，修正路径后通过。
- research-evidence-form-check.log 与 research-evidence-form-build.log：类型检查及 Windows debug/no-bundle 构建通过。
- 隔离 Windows 验证根 .runtime/v06evidenceform-a-20260912，research-evidence-form-desktop-a.log 已退出 0；result.json 为 14 项通过且 EXE 摘要匹配。实际生成不入库、编辑撤销授权、原入口保存、正文定位与来源分组、重启回读、加密备份恢复及只读隐藏表单／拒写均通过。页面错误 0，受控进程及监听端口均为 0。research-evidence-form.png 已人工检查：白色输入区、选区、UTC 与未保存提示清楚。

未接触真实账户、资料、API、Android 设备或发布；本人候选录入、外部来源核验和 V00–V10 总体放行仍未完成。
