# V06 七家公司研究指标模板

## 目标与边界

对应 MC-06：首批模板覆盖 Microsoft、NVIDIA、Alphabet、Amazon、TSMC、Apple、Tesla，只预置指标结构，不预置多空结论。

本地 `researchTemplates` 为七家公司提供可编辑的监控指标名称。云平台模板包含收入、增速、RPO／积压、AI货币化、资本开支、折旧、营业利润与自由现金流；NVIDIA、TSMC、Apple、Tesla 分别使用其业务结构相关指标。模板没有真实数值、评级、多空、目标价、估值或操作建议，也不读取网络。

入口位于本人研究候选折叠表单：用户显式选择公司并点击“仅填监控指标”。采用只修改 `monitoringMetrics`，标题、正文、时间范围、价值驱动、假设、风险、失效条件、催化剂与证据立场不变。已有本人监控指标时按钮禁用，底层函数也拒绝覆盖；保存、人工发布与版本冻结仍走既有门禁。

功能审阅同步建议保留该低频局部入口，不新增一级导航或常驻按钮。界面沿用现有纯白输入区、文字层级及绿色局部动作。

## 自动证据

- `research-templates-red.log`：模板尚未实现时，七家公司和采用行为两项预期红灯；拒绝未知／覆盖已有指标的测试已先通过，不冒充完整绿灯。
- `research-templates-green.log` 与 `research-templates-final.log`：3 passed。精确公司顺序、每家公司至少八项不重复指标、禁止数值及结论词；只修改监控指标；拒绝未知模板和覆盖本人指标。
- `research-templates-form.log` 与 `research-templates-form-final.log`：2 passed。候选表单公开七家公司入口、边界说明、所有研究必填区及当前分支父版本。
- `research-templates-check.log`：TypeScript 通过。
- `research-templates-build.log`：Windows debug/no-bundle 构建通过，句柄87931退出0。

## Windows 验证现场

根 `.runtime/v06templates-a-20260912`，句柄12909，日志 `research-templates-desktop-a.log` 正在运行。它将实际检查七项选择、模板只填指标、已有指标不覆盖、完整候选保存／人工发布、正式版本冻结指标，以及重启与加密恢复只读。最终退出前不作为整轮通过证据。

`research-candidate-form.png` 已检查：Microsoft 选择、禁用的二次采用按钮、本人研究字段、模板监控指标与证据立场在现有浅色白色输入区中可读；这是 Windows 隔离工程界面截图，不冒充真实公司数据或其他设备视觉验收。

句柄12909已退出0；result.json为18项通过且匹配当前EXE。七项选择、Microsoft精确指标、只填监控指标、再次采用禁用、候选保存／人工发布、正式版本冻结、纠错与重评，以及正常／重启／加密恢复只读均通过。页面错误0、Native/服务stderr空、受控进程与监听端口0。

真实公司资料、真实指标值、外部来源核验、AI、设备与发布均未使用；本增量不表示 V06 或全总控放行。
