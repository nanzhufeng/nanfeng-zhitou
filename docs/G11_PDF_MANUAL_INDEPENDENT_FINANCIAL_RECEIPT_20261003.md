# G11 partial PDF 独立密钥恢复与金融消费收据

2026-10-03，唯一编码者 `01a0fe79-f4f5-7e91-98d1-c30d8021a333`，真实 local checkout；原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。启动及阶段实核 exit0、targetVerified=true；未来模型/推理强度实时重核，不固定。本阶段对应 MC-05/06/09/12，承接 `G11_PDF_MANUAL_EMPTY_PAGE_RECEIPT_20261003.md`，仅补验收缺口，不改变产品源码、冻结提取、Schema 或自然键。

两份 partial PDF 仍是保留 v1/v2 失败 PNG 像素嵌入的完整可渲染 PDF，实际 renderer、普通 EXE worker 和透视处理后第一笔 gross 仍缺失。26 字段与本人手工真页 1 区域的来源保持，raw 空、双跨度 null、OCR regions 空；没有伪造 OCR 或机构事实。来源描述沿 PNG，实际 document/format 是 PDF。

来源恢复改用全新空 `Arc<Keys>`，明确不同于原容器；恢复后原件与来源回执精确、金融回执仍不存在，空错误密钥拒绝，再开后原件和回执一致。两份 PDF 随后通过已有认证 Native 金融链：映射/预览不入账、第二笔故障整事务回滚、确认和重试、同来源跨版去重、不同来源近似需本人、金额冲突拒绝。现金 1000→1004.8、收益 4.8、价格贡献 5、费税 -0.2 来自保留独立字形金标；六消费者及来源审计、独立新密钥恢复、只读、错 owner/material/key 拒绝、重开后全部消费者一致、来源破坏 failclosed 和锁定拒绝均通过。

真实 Runtime 时钟对未来第二笔仍 Invalid / `invalid_trade_fields_or_date_order`。金融确认用身份核验后的既有 `execute_context` 固定 NOW=1791158400000，不改系统时钟、原件或生产门禁；不证明本人已登录 GUI 或真实时钟接受未来交易。

| 层 | 本轮结果 | `.runtime/`证据 |
|---|---|---|
| partial PDF Native 来源+金融 | 2/2，零 ignored，55.31s；每项含两份 PDF | `g11-pdf-independent-pdf-native.log` |
| 受影响 PNG 来源邻接 | 1/1，零 ignored，3.52s；含 v1/v2 | `g11-pdf-independent-png-native.log` |
| PDF 金融 FileFlow DOM | 2/2，零 skip，1635.2361ms | `g11-pdf-independent-financial-dom.log` |
| PDF 本人区域/来源 DOM | 2/2，零 skip，7397.7254ms | `g11-pdf-independent-source-dom.log` |
| 正式数据保护 | 25 SHA/bytes、四正式根330 metadata 零差 | `g11-pdf-independent-protection-{before,after}.json` |

新的来源快照 `g11-pdf-independent-partial-snapshots.json`，受影响 PNG 为 `g11-pdf-independent-png-snapshots.json`；金融独立目录 `g11-pdf-independent-financial/` 两份 `g11-table-manual-financial{,-v2}-snapshot.json`。JSON 在后续破坏/锁定断言之前写出，完整链成立依据是成功 test exit0 与最终日志，不能只看 JSON 存在。HappyDOM 图像尺寸/load/rect 为受控模拟，不冒本人登录 Canvas/DPI。

普通 worker 沿用已实核 EXE SHA `9871BC0525B1916E4BB96458DC22A91E9280812E192F272E22006E67876DB19D`、资源 `DA73A64007DBDEF35DC441A501C06B9CBA8E8FAA456552EAD58E217F2A86B112`；本轮前后实核 true。只有两份 cfg(test) Rust 与金融 DOM 验收代码变化，未重复普通 Release/guest。15 既有 lib warnings 保留。D 固定缓存、jobs1/stack8388608/testthreads1、taskArgs 数组/LASTEXITCODE/finally 与 Node2048/单组门禁遵守。

全部 WIP、旧失败/原件/金标/收据保留；无正式数据、凭据、设备、Endpoint、生产根或全局记忆修改，无子代理、并行 coder/worktree。G11/G01–G24未全完。下一继续跨页/非连续字段、本人机构模板持久化、持仓基金、舍入口径和 OCR 导入校准。缺真实来源只阻来源验收，不跳客户端。
