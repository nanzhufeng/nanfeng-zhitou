# G11 实际引擎、本人字段划分与普通 Release 收据

2026-10-03；唯一编码者 `01a0fde9-632c-7450-8e69-9c205b607bf5`，local checkout，起始all987/tracked205、零删除，全保WIP，无子代理/worktree/并行coder。启动/阶段/收尾双方当前模型均gpt-6.1-sol/high，exit0、targetVerified=true；原主线01a08ba0-6c5c-7be1-939c-23b22d970eac，后继实时再核，不固定未来设置。

**本有限纵向增量已验，G11及G01–G24未完成。现停止产品源码、测试、构建、GUI，只办理唯一串行接续。** 对应MC-05/06/09/12/13，承接前语义/消费者收据与原ADR。

实际zh-Hans Windows OCR拆碎方向、数字和ISO时间，旧13空白列安全拒绝但无法逐字段修正。本人Template新增可选spans：每选定行全部13字段按列序、无重叠/漏字/越行/UTF-8破损，raw保内部空格及错字，值理由独立修正；金额/精确毫秒/全部字段核对/金融事务门禁不变。空spans省略，旧JSON/指纹保持；无schema迁移，旧CSV/自然键不改。前台低频原文选中→指定字段→自动算UTF-8，或仅插入12个分隔符划分完整原行；修改撤旧核对，回执完整语义含spans，功能审阅同步，无常驻新按钮。真实textarea将CRLF/CR显示为LF，已映射显示UTF-16选区回原文字位置再转原UTF-8，不归一原件；DOM覆盖LF/CRLF、中文emoji/半代理对、缺13/漏字/撤确认，guest实证WebView2 API归一。bare CR跨行选择安全拒，跨行表结构仍未完。

独立PIL glyph金标产两完整PNG、有效三页PDF（文字层+扫描2/3页），原件及金标在.runtime/g11-table-real-*。本最终普通worker真实渲染/OCR，不拼metadata。PNG1的13字段7项修正，PDF两行26字段12项修正，全部由独立字面金标模拟本人带理由修正并重新核对。真实页/UTF8/raw/完整原件/审计精确保存SQLCipher重开，尚未金融入账。处理框绑定冻结实际引擎processed_bounds；原图框独立floor/ceil轴向比例核；PDF框字面期望[10000+500*x0,140000-500*y1,10000+500*x1,140000-500*y0]，不调用生产inverse helper算期望。独立glyph矩形相交；实际PDF第2页与PNG1 RGB像素逐字节一致。本机OCR仅zh-Hans-CN，en-US明确失败，未安装语言包。有效合成档案+真实引擎不等于机构准确率。

| 边界 | 实际结果 | .runtime日志 |
|---|---|---|
| 核心 | 6/6零ignored0.01s | g11-table-real-spans-core.log |
| 存储/消费者/独立恢复 | 7/7零ignored4.42s | g11-table-real-final-storage-archive_table_.log |
| 旧Flex CSV | 1/1零ignored0.37s | g11-table-real-final-storage-flex_file_preview_keeps_parser_and_reuses_exact_archive_after_reopen.log |
| 最终EXE实际worker+认证Native | 2/2零ignored2.78s | g11-table-real-crlf-native.log |
| 最终Native绑定DOM | 9/9零skip6405.9869ms | g11-table-real-crlf-native-dom-final.log |
| 最终普通Release/TS | app.ps1 exit0，Rust30.73s含tsc/vite | g11-table-real-release-crlf-final.log |
| guest真实窗口 | 标题/handle/响应，11nav/settings，960×760，helperHidden/回收，监听0，无probe | g11-table-real-guest-window.json、guest-page.json |
| 新启动基线保护 | 25 path/bytes/SHA、四根330 metadata零差 | g11-table-real-protection-before.json、after.json |
| workflow | hard_errors=[]/exit0 | g11-table-real-workflow-final.json |

最终EXE `7739A66694341E332878516A241C8812261E597FC63B12C1EE67AA5DB4C7004D`/60217344B；resources `C7E564218BA07107DDFC6CC519DD55FED840DC01DBD62DF73A1C9EAB641300D7`，两实hashtrue。早期844B/398C已被后修复替代。实际最终快照g11-table-real-crlf-native-snapshots.json（PNG/PDF数组）和g11-table-real-crlf-authenticated-snapshot.json，DOM绑定两者；lib test序列化与普通worker调用分清，guest不是已登录成交表GUI验收。

首红/误假设日志全保：native-first真实拆词拒；native-english缺语言；spans-red初版测试误引用不存在字段编译失败，spans-behavior-red真实未知spans；native-spans误假定processed==original，一像素差，改独立比例金标非改产品框；dom-first同值写入误当修改；crlf-red真实选区偏移。15既有lib warning、release PDB链接warning保留，不放预算。Rust固定D缓存，经cargo.ps1/app.ps1，jobs1/stack8388608/testthreads1；Node每子进程2048单组concurrency1，临时环境finally恢复。

正式数据/凭据/设备/生产根不动；guest仅获准.runtime/g11-orientation-guest-01a0fca0/data，无登录激活/真实provider外发/四探针。禁connectedAndroidTest/reset/clean/整树缓存复制/清910凭据/明文fallback/分页放宽/全局记忆修改；G01/G03新KeyP0/旧A禁复开/B不盲激活/G15首次GUI未证/schema5禁降级删表沿用。

下一唯一增量：先实核模型与本收据/ADR/差距入口，继续表格区域/跨行结构、真实机构模板、持仓基金、金额舍入口径与OCR导入校准，再沿G24总目标。13字段/64行+手工跨度不是G11完成；缺真实Endpoint/本人金融来源只阻来源验收，不跳客户端。已验源码不重复未改PDF v4全量/探针，新源码再按需新ordinary Release/本版快照DOM。真实账户、机构准确率、Android、正式发布未验。三入口仅前置短指针并核旧字节suffix，唯一串行链继续。
