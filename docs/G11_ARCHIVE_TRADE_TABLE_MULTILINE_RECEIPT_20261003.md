# G11 连续跨行成交、真实 PNG 与核对控件收据

日期：2026-10-03；唯一编码者 `01a0fe08-2760-77c2-9883-d13af18269fd`。原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`；启动/阶段/收尾实时双方 `gpt-6.1-sol/high`、exit0、targetVerified=true。未来接续重新读取，不固定设置。

**本有限纵向增量已验，G11 与 G01–G24 未完成。现停止产品源码、测试、构建和 GUI，仅办理唯一串行接续。** 对应 MC-05/06/09/12/13，规则归 `ADR_G11_ARCHIVE_TRADE_TABLE_MULTILINE_20261003.md`；前收据/ADR 全保。

本人以 `2-4,5-7` 声明两笔连续物理行，冻结 textarea 选区自动回算原 UTF-8，范围和 13 字段完整覆盖、不重叠、不漏字、不越 UTF-8。raw 保 LF/CRLF、中文 emoji、内部空格及错字；值与理由独立，修改范围/字段/修正撤销旧核对。整笔跨 PDF 页明确拒绝。共享来源显示真实完整行范围，raw 保换行；含换行字段的核对值使用 textarea，防止单行 input 隐藏换行、同值操作无法建立明确修正理由。范围进入完整回执语义，相同 fingerprint 伪换范围也拒。空 row_ranges 省略，旧 Native JSON/指纹原样回放；无 schema/自然键改变。功能审阅同步，无常驻新按钮。

独立 PIL glyph 绘制三份完整 PNG，均 2048×440、同资源预算。v1/v2 的真实 OCR 漏掉第一笔 gross，且续行/稀疏金额发生遗漏或列顺序变化；已安全拒绝，原 PNG/gold/失败日志全保。读审真实提取及 glyph 后，v3 将 gross 以原单行金标的一空格间距紧邻续行；真实 OCR 保原错字，两笔实际范围 2–4/5–7，26 字段、71 真实区域、15 项本人带理由修正，完整原 PNG 29617B 精确保存 SQLCipher 重开。所有 raw UTF-8、原图/处理框绑定实际引擎；独立 floor/ceil 原图比例与 glyph 相交验证。来源确认未金融入账。认证 Native 另覆盖真实序列化 CRLF+中文 emoji 跨行文本，两笔完整核对/回执/重开。

**v3 只证明可识别布局的跨行成功，没有修复 v1/v2 漏识别。稀疏金额/缺字段的灰色状态与本人从实际原件选区域补充仍是客户端实现缺口，不能归为仅机构来源验收。** 下一优先补这一链路，不伪造 OCR raw/词框/UTF-8，也不绕过完整字段或金额门禁。跨行 PDF 同页真实载体、跨页/非连续表结构、真实机构复用模板、持仓基金、金额舍入口径及 OCR 导入校准继续属于 G11 待办。缺 Endpoint 只阻来源验收，不跳客户端。

| 边界 | 本轮最终结果 | .runtime 证据 |
|---|---|---|
| 核心 | 7/7，零 ignored，0.01s | g11-table-rows-core-green.log |
| 存储/来源消费者/独立恢复/跨版本去重 | 8/8，零 ignored，6.54s | g11-table-rows-storage.log |
| 旧 Flex CSV | 1/1，零 ignored，0.50s | g11-table-rows-final-csv.log |
| 最终普通 EXE 实际 worker + 认证 Native | 4/4，零 ignored，4.36s | g11-table-rows-textarea-native.log |
| 绑定最终四类快照 DOM | 11/11，零 skip，7841.531ms | g11-table-rows-textarea-dom-final.log |
| 最终普通 Release/TS/Vite | app.ps1 exit0，Rust29.91s | g11-table-rows-textarea-release.log |
| guest 真实窗口 | 标题/handle/响应、11nav/settings/960×760、helperHidden/回收、监听0、无probe | g11-table-rows-guest-window.json、guest-page.json |
| 本轮新基线保护 | 25 path/bytes/SHA、正式四根330 metadata零差 | g11-table-rows-protection-before.json、after.json |
| workflow | exit0、hard_errors=[] | g11-table-rows-workflow-final.json |

最终 EXE `B81528562AE81607E1BB7A4050532F07AF538B5A6F93C52D1FE107DB5D6BC1E5`/60265472B，resources `F13690324AECBE0D463BFBAD8CAEEC65D6800DB8AB5510987F29C944AA068EEB`，实际哈希门禁通过。此前4DB3/1E3E为被后修复替代的本阶段产物。最终快照仅窄提字段：g11-table-rows-textarea-authenticated-snapshot.json、real-native-snapshot.json、regression-authenticated-snapshot.json、regression-actual-snapshots.json。普通 worker、lib test 的认证序列化、DOM 和 guest 窗口分层，不宣称已登录成交 GUI/机构准确率。

红灯：core-red 未知 row_ranges；dom-red 不支持范围；native 初轮及 native-v2 真缺 gross；native-v3 成功；final-native-dom 捕获单行 input 吞换行，textarea 修复后11/11。既有15 lib warning/PDB linker warning保留。Git 起始统一all口径989/tracked205/deleted0；本阶段全部WIP保留、零删，无subagent/worktree/并行coder。构建固定D缓存，经cargo.ps1/app.ps1、jobs1/stack8388608/testthreads1；Node每子进程2048/单组concurrency1，临时环境finally恢复，无预算放宽。

正式数据/凭据/生产根/设备不动；guest仅获准.runtime/g11-orientation-guest-01a0fca0/data，不登录激活。禁四探针、connectedAndroidTest、清910凭据、明文fallback、分页放宽、provider外发、reset/clean/整树缓存复制和全局记忆修改。G01/G03新KeyP0/旧A禁复开/B不盲激活/G15首次GUI未证/schema5禁降级删表。新源码必须重绑新版普通产物及按需验收，不借本EXE证明未来源码。三入口仅前置短指针并核旧字节suffix。
