# G11 单字段跨 PDF 真页阶段交接

最终普通Release已成功：exit0、2m05s；EXE SHA `6B0C368711AA9ACF4D7511E2155A69955C174A284E6E5A1C79E3DFCD765A9C5D`，资源SHA `06851AC1F0EA0C9C384A7C2908B33BED0017B99138413A3AA0C75EC20F07B23D`。本线程全部产品源码/测试/构建/GUI已停止，仅文档接续。唯一串行后继 `01a0ff11-f926-7561-9360-7d7d330d6848` 已创建并实核目标门禁exit0、targetVerified=true；双方当时gpt-6.1-sol/medium。后续启动/阶段重新实时核验。尚未执行最终guest，不把Release成功冒真实窗口证明。

2026-10-03；唯一编码者 `01a0fef3-78db-7ba1-847e-249aca7abeca`；真实 checkout 为本仓库。MC-05/06/09/12/13；决策见 [ADR](ADR_G11_FIELD_ACROSS_TRUE_PAGES_20261003.md)。本阶段实现与针对性验证成立，最终普通 EXE 绑定与 guest 尚未收口，不宣称 G11/G01–G24 全完。

领域预览允许明确连续成交内单字段跨连续非空真页，保留整段 UTF-8 原文与逐页 `page_fragments`、真页/字节/实际 OCR 框；跨页单元格 page=null。必须另填本人核对值、理由，完整字段及各页片段分别审阅。不自动拼接、去换行、修 OCR、猜金额；跳空页/重叠/漏字拒。空片段列表跳过序列化，旧指纹保持。金融 schema5 未改，无新表或金融写入口。前台共享来源审计和功能审阅已同步，无新常驻按键。

## 已有证据（`.runtime/`）

- `g11-field-pages-red-native.log`：真实两页文字 PDF 公开认证预览因旧单字段同页限制失败；原件与 literal gold 保留。
- `g11-field-pages-final-native.log`：新文字层和扫描层两项通过；该宽过滤日志还含后来纠正的旧验收失败，不当整组成功。扫描实际原文 first fragment/last fragment 与 OCR 错字保留，3缺失字段 raw空/双null/无OCR框，手工证据独立。
- `g11-field-pages-legacy-final3-native.log`：2/2，零ignored；冻结旧单页扫描 PDF与旧四页文字 PDF的 Original/Confirmation/Preview/fingerprint、完整历史 FileSummary JSON精确重读。新空工作区按记录时钟公开 Native facade 重放，唯一差异为新随机来源ID；对实际新ID认证重试与全新空Keys恢复/重开 wholeFile精确。不冒旧备份恢复历史ID。另真实三页 PDF 空中页公开拒跳页。
- `g11-field-pages-final-{text,raster}-snapshot.json`：原件、raw/final预览、15项确认、来源与恢复证据；逐字段未修正/零片段/只一片段拒，理由变更撤旧指纹，坏范围拒。
- `g11-field-pages-core.log`：9/9，零ignored。
- `g11-field-pages-final-bound-dom.log`：3/3，零skip，6253.4972ms，绑定上述 Native JSON，覆盖逐片段门禁、撤销理由授权、丢响应精确回读/不重复保存与共享审计。
- `g11-field-pages-final-neighbor-dom.log`：46/46，零skip，14194.7651ms。原失败日志保留；FileFlow同名异bytes测试由单次0ms改等待归档请求，但这尚未证明响应后DOM状态等待完全稳健，必须由后继补有界等待DOM错误及busy完成，保留精准flake待验。
- `g11-field-pages-retained-regression-native.log`：原失败四页扫描原件不变，1/1零ignored，14.14s；七个真实缺失字段及隔离金融/新Keys恢复重开仍通过。
- `g11-field-pages-actual-regression-native.log`：既有实际PNG/PDF字段回归1/1零ignored，2.34s；旧截断第二笔的否定断言由同页旧文案改为仍拒遗漏原文，不放松断言。
- `g11-field-pages-final-protection.json`：25路径bytes/SHA、四正式根330metadata零差；WIP tracked205、deleted0。全部业务红、夹具坐标/顺序/旧token/随机ID诊断、编译与构建启动失败日志保留。

## 唯一串行收尾与下一主线

上下文69%附近，完成当前普通Release后停止本线程全部产品源码/测试/构建/GUI，后继先读本收据与模型政策。当前 Release 命令 `scripts/app.ps1 -Mode release`，日志 `g11-field-pages-release-final.log`；首次命名参数数组传递失败未进入构建，已纠正。最终退出状态和EXE由普通构建收据/交接状态补充，未运行guest。

后继仅收口：FileFlow精准DOM完成等待；针对性存储契约（`identity_workspace_contract`中archive_table/规则兼容）；最终普通worker绑定的新Native两项+旧重放/空页否定、Native快照绑定DOM；当前EXE/resources/源码绑定、真实隔离guest标题/响应/11nav/settings/退出监听、保护和workflow门禁。随后立刻沿总审计G24推进G09持仓/基金主线及舍入/OCR导入校准，不扩其他OCR形态，不跳客户端。

模型启动和后续阶段均实时核验；最近双方为gpt-6.1-sol/medium、exit0 targetVerified=true，设置一致不冒旧回合切换。全WIP保留，无reset/clean/subagent/并行coder/worktree。正式数据/凭据/生产根/设备/connectedAndroidTest/provider外发/四探针/910清凭据/明文fallback/全局记忆修改门禁不变。固定D缓存、jobs1/stack8388608/testthreads1，Node2048单组；缺真实来源/Endpoint只阻来源验收。巨交接只读byte0约5KB。
