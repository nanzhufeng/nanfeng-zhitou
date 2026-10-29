# 复盘读取账户金额贡献（2026-09-12）

对应MC-06/12/13、ADR-111。复用已有精确收益冻结ID和只读贡献入口，不改核心计算或Rust存储。共享读取／展示组件接入收益历史、人工复盘预览／历史及会议归档预览／历史。

## 合同与构建

`contributionRead.contract.mjs`先得到错期间／币种响应未被拒绝的红灯（3 passed、1 failed），修复后加上中文问题映射，共 **5 passed, 0 failed**。验证精确ID请求、不改变后端小数原文、错期间／币种拒绝、不可用不变零、缺响应／错误可见和未知问题码保留。命令 `pnpm --filter @nanfeng/desktop-mobile test:contribution-read`。

公共LedgerResponse补齐已有贡献字段，移除旧页面局部类型断言。TypeScript及当前Windows debug/no-bundle构建通过，日志 `.runtime/validation/review-contribution-build.log`。Rust未改，本段未重跑／引用旧39或44项数量作为新证据。

## 桌面证据

脚本 `output/playwright/v06-review-contribution-20260912/run.cjs`，使用独立合成现金账户期初1000、期间无流入流出或盈亏，金额贡献独立预期0 USD。实际DOM在人工复盘预览读取后仍可确认保存，历史读取、重启及加密恢复只读均核对同一冻结贡献。另有原合成分批决定及一笔成交，明确不在现金收益范围内，不把其22 USD成交当作本期盈亏。

最终构建复跑已通过，隔离根 `.runtime/v06contrib-b-20260912`，`result.json` 为 `passed: true`。`review-contribution.png` 已检查，精确0 USD与来源／边界说明清晰。页面错误0，Native／服务错误日志均为空，9466／17365无监听，测试进程退出。会议归档预览／历史已接共享组件并通过类型检查，未在本段跑完整归档DOM；缺来源与错误状态本段仅为前端合同。不得据此称全月会、证券归因或V06完成。

## 数据与呈现

原贡献数值、复盘版本和账本事实不变，只读按钮位于来源详情，沿用浅底白卡。缺期初／期末估值等原因有中文说明；“已认证”仅指该冻结输入下的金额计算，不是外部资料认证或因果判断。无真实账户、付费API、Android或远端发布。

## 月度归档与缺值扩展验收

扩展脚本 `output/playwright/v06-meeting-contribution-20260912/run.cjs` 使用完整上一个UTC自然月（from为月初前1ms、to为下月初前1ms），现金账户在期间前已存在。月度计划准备通过Native入口，归档填写、预览读取贡献、复选确认及历史读取通过实际DOM；沿用同一已冻结复盘，不自动创建成交。

另一合成账户有一笔规范成交但缺期末行情，单独冻结其收益并建立复盘，实际DOM显示“暂不可用”“总金额贡献：未完整”和“缺少完整期末估值”，不显示总贡献0。两条状态均通过正常、重启和加密恢复只读验证。

首轮扩展执行在恢复阶段触发本地身份服务既有每分钟120次请求限制。该轮不算通过；验收Native请求间增加2秒间隔，未修改或关闭服务限流，不自动重试写入。失败隔离根`.runtime/v06meeting-a-20260912`保留。

后续b/c轮最终缺值读取失败，c轮状态明确为“研究操作未完成，请查看账本错误”，不同于首轮RATE_LIMITED。代码核对发现该提示来自Ledger.run忙碌时无返回值；脚本reviewPanel只等已存在的历史标题，没有等待本次刷新完成。d轮改为同时等待刷新按钮重新启用，再读贡献；这是验收同步修正，不改金融计算／存储或服务保护，失败根均保留。

最终d轮退出码0，隔离根`.runtime/v06meeting-d-20260912`，扩展目录result.json为passed，10项检查通过。EXE哈希与当前构建一致。archive-contribution.png和missing-contribution.png已分别检查，0与未完整清楚区分，未遮挡来源边界。无pageerror／console:error，3条console:verbose为登录密码表单语义提示；Native和服务stderr均0字节，受控进程存活0，9467／17365监听0。只读写入拒绝、冻结归档对象一致和原规范成交仍一笔均通过。不称完整连续会议向导、真实来源或V06整体放行。

## 完整回读计时基线

同一脚本最终f轮（`.runtime/v06meeting-f-20260912`）在DOM点击前开始计时，等刷新按钮重新启用及候选列表可见后结束。普通读取56／73ms、重启108ms、恢复只读101ms；日志`.runtime/validation/meeting-contribution-timing-full.log`，当前result.json含meeting_timings及同一10项行为绿灯。EXE一致、页面错误0、stderr空、进程及端口退出。e轮起点在click返回后，虽行为通过但计时不用于完整性能结论。

这是一计划、一归档、两复盘的小型合成基线，合法夹具已不再被旧完整性错误挡在计时前；不代表历史较大库约10秒问题已解决。后续需量化reviews::history逐版重放时对全部收益冻结的重复审计，保留全部来源校验与跨次读取的新事实检查。

## 历史规模与单次审计复用（ADR-112）

新增存储公开入口合同`meetings_scaled_sources_preserve_archive_and_recovery`，在原边界夹具上额外写24份独立收益冻结与复盘，计时不包含写入；继续比较原归档字节、全量复盘可见数量、备份恢复和重启。基线新增0／8／24的meeting_view为175770／1024220／4849406us，整套219.51s。收益所有者完整audit后按精确ID加载、在单次reviews::history内共享后，最终同合同38435／119731／210013us，整套19.38s；24份点约23倍改善，不是通用性能保证。

日志`meeting-scale-baseline.log`、`meeting-scale-reuse.log`、`meeting-scale-final.log`均位于`.runtime/validation`。存储全回归`meeting-scale-regression.log`为40 passed、0 failed；最终定向1 passed包含更严格的未引用坏来源错误检查：在临时库内追加编码／哈希有效、盈亏999但原来源不符的未引用报告，不删除触发器，后续会议读取必须返回“收益冻结来源重放不一致”。未使用跨请求缓存，不改变来源冻结字节或审计范围。当前Native／重新构建Windows用户路径仍待后续核验，本段不能沿用旧EXE的计时作为优化版GUI结果。

续验完成：`meeting-scale-native.log`为44 passed、0 failed，`meeting-scale-build.log`TypeScript/Vite与debug no-bundle EXE通过。新版g根实际Windows脚本10项通过（`meeting-scale-desktop.log`），当前result根`.runtime/v06meeting-g-20260912`、EXE哈希匹配。普通回读66／63ms、重启100ms、恢复只读98ms；两张目标截图可读，原归档/复盘精确对象、0与未完整区分、只读拒写仍通过。页面错误0、Native/服务stderr空，受控进程及9467/17365监听0。此段补齐优化版GUI证据；GUI仍是小型夹具，24份规模改善证据属于上面的存储公开入口合同。
