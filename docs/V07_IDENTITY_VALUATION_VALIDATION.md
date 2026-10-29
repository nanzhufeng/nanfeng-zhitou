# V07 身份透明估值与机会审阅验收

状态：本地合成增量已实现并完成定向及实际 Windows 闭环；完整 V07 / V00–V10 未关闭。基线 e3197a4，MC-06/12/13，ADR-067。范围见 [Scope](V07_IDENTITY_VALUATION_SCOPE.md)。

## 唯一业务链与写入边界

复用 core/storage valuation 的候选、正式发布、观察、FCFF计算和机会门禁；公式 fcff-forward-multiple-v1，不复制算法或扩展PE/DCF/SOTP。当前身份绑定规范证券实体、已发布Thesis和公共证据；人工候选保留适用性、Bear/Base/Bull、单位/币种、股本/稀释、净现金/债务、风险与精确锚点。Unknown/不适用可保存审阅，程序不提供假的完整数值，不能正式发布。AI候选与异身份拒绝。

发布及机会观察均使用各自 Native 内存预览token：可见冻结候选/观察、公式与计算/门禁、估值/Thesis/价格证据锚点、完整研究和估值审阅指纹，独立复选才保存。5分钟/有效期、身份、锁定、切换、新事实变化门禁；取消仅丢弃内存，不追加事实。观察默认未知条件，用户明确输入合成价格、现金/流动性/仓位/集中度；不从普通账本自动生成条件。观察确认在同一事务重验全量审阅指纹再插入，重复精确确认幂等。

身份catalog22只追加既有valuation_facts。读取计算/机会报告不创建cache，total_changes=0且valuation_report_cache不存在。active非空估值事实追加指纹，空历史兼容；恢复审计验证事实/锚点，恢复Ledger及Native双层拒绝所有候选、预览、确认和取消入口，允许只读。最多ReadyForReview，风险/缺值/待重评原因显示，不生成买入、订单或金融事实。

## 验证与实际失败修复

- 存储身份11、既有估值5、跨进程候选/发布/观察/缓存中断回滚1、纯读1通过。最终存储包装拆分后身份估值定向再通过。
- 新身份合同覆盖Unknown/金融企业不适用/缺股本/AI拒绝，输入授权与异身份，候选和研究变化分别使发布预览失效，重复发布幂等与版本冲突，观察预览零写/未勾选/过期/新增候选失效，ReadyForReview、Unknown、Risk与旧观察Review，备份恢复事实相等及存储只读。既有5项估值合同覆盖公式/报告/锚点篡改与重算哈希不能绕过重放。
- Native26全量通过，新增独立估值生命周期覆盖发布和观察各自真实token、错误token、复选、取消零写、确认、实际pending锁定清理、恢复7个写/取消入口拒绝；原研究/基金/主库/恢复回归通过。
- 首次Native及实际Windows发生debug栈溢出，未把单测通过当真实验收。单独基金旧测试也重现、当时空闲物理/虚拟内存约38GB，排除并发资源不足。固定阶段标记把实际崩溃定位到估值预览入口的审计调用；标记已移除。
- 实际EXE的PE unwind与本地PDB显示共享Runtime::act单帧1,524,856字节、估值helper247,752字节、外层blocking闭包78,824字节。分离估值操作分发/预览阶段，并将Runtime/外层finance响应与pending在堆上持有；最终act1,312,264字节、helper215,864字节，JSON协议不变。没有扩大线程栈、降低校验或跳过测试。最小真实Windows“打开预览→未勾选禁用→取消→事实不变”先通过，再完整复跑。
- 最终实际Windows12组通过：UI Unknown候选；程序7.4/11/15.4 USD计算；发布预览复选/失效/取消；观察独立预览/复选/取消零写/新事实失效；ReadyForReview/Unknown/Risk/Review；估值和Thesis历史不变；重启；备份恢复；只读UI/7入口拒绝；原现金/成交/基金/FX不变。
- TypeScript、前端与固定EXE构建通过。Bible53项SHA匹配；git diff --check通过。context_gate仍缺全局codex_thread_token_audit.py，未修改全局设置；SQLCipher曾输出VirtualLock1453警告，不能据单测宣称系统内存锁定完成。

## 固定程序与证据

实际EXE：`D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`。

SHA-256：`07933f4adad178c5ac5771362ddb978f97534feab8a67fc09e8598b4cad7a64a`。

483源码文件清单摘要：`ac0d2642a6971694ac42028a112b9bcf043241c47ad09b319ed91f7d9a93f1f4`。最终文件集合/每文件SHA与实际QA EXE核对，precommit-binding.json先记录当前校验，提交后final-binding.json绑定commit及干净状态。没有用不同EXE共享验收结论。

材料目录 `.runtime/validation/identity-valuation/`：storage.log、identity-test.log、pure-read.log、native-test.log、frontend.log、build.log、result.json、preview-repro.json、build-source.json、precommit-binding.json、final-binding.json、bible.json、context-gate.log、stack-frames.py/json、ui.cjs与ready-review.png/risk.png/recovered-unknown.png。截图只证明当前最小审阅入口与状态可见；完整表单、中文门禁文案和视觉设计未作为产品基线验收。

当前合成估值事实：候选10、正式版本1、观察3，包含失败验收保留的候选，不删除重试记录。新增本地合成价格原文/证据；既有Thesis正式版本逐值不变。现金1093 USD/799 USD/6995 HKD，成交2/1/1；基金事实及FX冻结历史逐值不变。

最终恢复候选：`C:\Users\Administrator\AppData\Local\com.nanzhufeng.zhitou.poc\identity-finance-v1\recovered\bcc205ee0074f3e906dc54efc84d2a04-fcec56f282fc31a5d9afe3f5262771f8\32b5ae83f64280f90c48829a33520c7e`，保留独立目录，未替换主库。owned EXE与身份测试服务已关闭，17365/9349监听0。

## 回退与未覆盖

保留备份、恢复目录和Git来源；catalog只追加，回退代码须在兼容副本验证，不让旧程序覆盖已迁移主库。完整V07与V00–V10仍未关闭；真实账号/材料/API/网络、AI、交易、正式发布和Android没有本轮证据或授权。当前大Native分发仍有明确栈占用，未来新增领域应保持独立分发并实际重放，不把本轮通过推广为无限扩展保证。
