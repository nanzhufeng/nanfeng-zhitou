# V06 本人重评与正式版本衔接

## 目标与范围

MC-06 要求新信息进入待评估，正式版本保留证据与确认人，不能直接改掉旧版理由。本次验证本人引用纠错证据生成新候选，经原人工预览／确认发布形成第2版；不改变现有 research 核心规则、账本、冻结格式或来源分组。

ResearchCandidateForm 新增当前分支父正式版本提示：显示版本号与ID，说明保存候选不替代此版本。实际保存仍使用同一父版本计算，不混入其他分支。

## 自动证据

- research-reassessment-base-red.log：版本提示缺失的预期红灯。
- research-reassessment-base-green.log：呈现2项通过，明确当前分支父版本，不展示另一分支作为父版本。
- research-reassessment-draft.log：生成3项通过，精确引用摘要、明确立场、完整Native负载与异步快照。
- research-reassessment-core.log：核心9项通过。新增 human_reassessment_clears_pending_only_after_a_new_publication_and_keeps_v1：AI拒绝，候选保存／纯预览保留待重评，人工新版本入链后清空；新候选精确冻结、旧历史前缀与第1版不变。该规则原已实现，本测试用于加强生命周期证据，不声称修复了不存在的核心错误。
- research-reassessment-build.log：TypeScript和Windows debug/no-bundle构建通过，句柄73619退出0。

## Windows 验证现场

a轮根`.runtime/v06reassessment-a-20260912`，句柄59320退出1：刷新后父资料折叠区关闭，脚本点击隐藏的候选summary，locator报not visible；页面错误0。已在QA补正常展开父区，未改产品保护，a根/日志保留。b轮根`.runtime/v06reassessment-b-20260912`，句柄75796，日志research-reassessment-desktop-b.log运行中。

新增本人重评填写、只选纠错证据为反证、父版本检查、候选与发布预览不改正式记录／待重评、人工确认生成第2版及重启／恢复只读回读。最终退出前不认定整轮通过。

b轮75796已退出0：result.json为17项通过且匹配当前EXE。本人重评填写与明确反证引用、父版本、保存／预览不清除pending、确认形成version2、旧正式版本原样保留及正常／重启／恢复只读均通过。research-reassessment-published.png已检查，旧版中性1与新版反证1同时保留，当前待重评为空。页面错误0、Native/服务stderr空、受控进程与监听端口0。a轮失败不计为通过证据。

本次未使用真实投资资料、外部API、设备或发布；不代表V06及完整总控方案放行。
