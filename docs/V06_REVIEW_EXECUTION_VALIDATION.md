# V06 区间复盘决定与执行快照验证

范围61be154、ADR-085；MC-06/12/13。期间复盘沿已有入口选择精确类型化决定，冻结原版本与当次关联执行。新增来源由decisions::links按决定/关联条数、规范成交rowid前缀和知识时点重放；reviews只拥有人工正文/版本。期间内、期间外、账户范围外及期后记录显式分开，成交金额不进入收益计算。

## 兼容与门禁

旧Draft.decision_ids与Sources.decisions缺省空且省略序列化；无决定来源保留旧三元组指纹，有来源使用investment-review-execution-v1。嵌套原收益与决定对象使用透明Box，JSON格式不变。原行动和引用不能删除，新修订可冻结新执行知识状态；历史按原前缀重放。准备到提交及INSERT事务内复验决定/关联/成交前缀；恢复只读及Native单次token沿原门禁。界面取消与新请求串行，编辑立即隐藏预览。

## 工程证据

QA `.runtime/validation/review-execution/`。legacy-red.log为旧代码拒绝新空字段的行为红；legacy-box-green.log验证旧JSON和指纹、来源与版本/恢复兼容。storage-box-green.log扩展原typed综合契约：原精确版本关联2，增加成交后新快照5，期间内2/期间外3；撤回/重绑/决定修订/规范冲正不改变旧复盘，冲正后新有效3、期间内0；预览后关联/成交改变拒绝，引用不能移除，重开及只读恢复原字节一致。两项综合存储契约分别通过。

native-stack-fix.log为20项默认栈串行通过，其中类型化门禁补充Runtime复盘引用保存与保存后重读。ts-final.log、frontend-final.log及build-stack-fix.log为最终类型检查、前端及固定EXE构建。原编译警告不作为业务验证。仅运行定向契约，不推定完整总控完成。

## 失败与修复记录

首次Windows预览/编辑/取消通过，但保存时tokio-rt-worker栈溢出退出；native-first-stack-error.log与ui-first-failure.log保留，不能称首次通过。定位到增加嵌套冻结来源后的真实保存/重读路径，通过透明Box减少大型来源DTO栈复制，并补充Native相同引用路径回归；未增加栈大小。续验必须先核对落库状态，已保存版本保留，修复后的实际保存使用明确修订，不能重复提交原预览。

早期execution-contract.log是测试局部变量重名编译错误；execution-contract-2.log因测试未选择明确收益范围被正确拒绝，修正为原范围owner后通过。ts.log缺少复用组件draft参数、native-test.log旧测试Draft缺新增字段，均已补齐，不计作通过。

## Windows和最终绑定

Windows ui-resume.cjs.log/result.json最终6组通过：编辑取消及复选、精确两版与币种范围、旧金融/研究/复盘不变、重启前缀重放、独立恢复只读与拒写、返回主库。复用已有SYN买入数量2，原决定第1版关联2、第2版关联0；期间内0，期间外成交保留原ID，账户USD在既有CNY收益范围外，不加入收益31/TWR21%。

首次崩溃前第3版 `e588f15e8340f095f4d22a2f6a3ddb6f` 已落库，续验保留原字节；修复后明确第4版 `71e248c041c9e3527d180b6cde99bcc4` 实际保存成功。唯一新独立恢复 `5f2d0524f43e26f395bb575b6610791d`。原第1/2版复盘及崩溃前第3版、7账户现金1093/799/6995/898/80/80/231、全部成交、基金/研究/估值/AI/观察/同步事实、原类型决定与3条关联不变。截图preview.png/recovery.png目视审阅；撤回行明确显示撤回性质和目标ID。

最终526项源码SHA-256 `985066e5ddb3d43cf4f9637312ce000e9345f1b6c1a8e1b6c34df7f761cba0b1`；固定EXE `fd495074e1c5ae3b5f26aea80e50570a710a64c7a785808d8ba8eb350b0667c3`。final-binding.json在本地提交后绑定完整commit、clean、源码、EXE及CURRENT_HANDOFF哈希。进程清理和零监听在收尾另核验。未推送或发布。

## 2026-09-14 当前决定回看范围与来源门禁

当前决定只读回看在既有精确 ID、root 和 version 后，继续核对 `account/catalog/instrument` 与冻结 `sources.fingerprint`。这两类字段来自既有冻结决定快照；同 ID/root/version 的异常当前响应只要范围或来源指纹不同，就不显示当前证券成交关联、基金确认或覆盖，不用其他决定或当前投影补写。

`ReviewExecutionSources.contract.mjs` 覆盖错范围和错来源指纹隔离，TypeScript 与 Vite 生产构建通过。没有新建决定、关联、成交或基金确认，也没有运行 GUI、联网或使用真实资料/账户。

## 边界

不新增金融样本，不访问真实账户/API/AI/Android，不推送或发布。卖后1/3/6/12月跟踪、月季会议调度、贡献归因和全执行覆盖仍开放；本轮只集成明确所引决定。原53份Bible必须保持原字节。context_gate继续因全局codex_thread_token_audit.py缺失失败，保留context-gate.log，不改全局规则。
