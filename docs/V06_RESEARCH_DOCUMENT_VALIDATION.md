# 研究正文与字节定位预览（2026-09-12）

对应MC-06/12/13。既有ResearchEvidence定位是原document字节数组上的半开区间，原合同也允许非文本资料。本增量只改阅读层，不把旧二进制资料判成非法，不改变发布、指纹或冻结字节。

## 行为与边界

researchDocumentRead验证字节数组、1MiB上限和整数范围；用严格UTF-8解码，保留BOM及原换行。原报告可显示全文，证据分别解码前文／精确片段／后文并按原字节区间高亮。越界、切断多字节字符、无效定位或非UTF-8内容明确不可文本预览，不自动修正或使用替换字符伪造正文。

ResearchDocumentPreview在原报告/证据事实折叠区展开时才解码，显示记录ID、原报告关联、来源文本、发布/采集/适用时点和记录中的正文摘要。来源不自动访问；正文通过React文本节点渲染，不执行HTML。原始JSON继续保留。沿既有白卡/文字层级和桌面折叠结构，功能审阅同步建议，不新增常驻按键或皮肤。

## 工程证据

- `researchDocumentRead.contract.mjs`首轮未实现定位得到断言红灯，最终4 passed；中文+emoji字节区间、二进制与非法字节、越界/半字符、BOM/换行/原输入不改、全文与错误定位均覆盖。日志`.runtime/validation/research-document-red.log`、`research-document-green.log`。
- `researchDocumentView.contract.mjs`公开React组件渲染1 passed，确认精确mark、script仅为转义文字、来源无href及半字符定位不显示mark。使用已有Vite middleware/SSR并finally关闭，无新依赖。日志`research-document-view.log`。
- TypeScript与Windows debug/no-bundle构建通过，日志`research-document-check.log`、`research-document-build.log`。Rust未改，本段不借用此前存储/Native计数。

## Windows验收

扩展现有`output/playwright/v06-meeting-contribution-20260912/run.cjs`，在研究来源摘要三态检查中展开证据正文，核对合成原报告全文、定位标签和安全边界。根`.runtime/v06document-a-20260912`，日志`.runtime/validation/research-document-desktop.log`，句柄52642退出0，result12项通过并匹配当前EXE哈希。正常／重启／加密恢复只读均显示同一合成原文及原定位；原研究摘要／归档／贡献／只读拒写继续通过。

research-document.png已检查：白卡、来源关联、UTC日期与原字节[0,69)显示清晰，黄色片段完整，元数据无截断。页面错误0、Native/服务stderr空、受控进程存活0、9467/17365监听0。GUI覆盖UTF-8全文跨度，中文部分跨度、emoji、二进制和坏定位由上述组件/解码合同覆盖，不混称全部实际DOM状态。

二进制仅为明确文本预览不可用，不是已实现PDF/OCR/外部文件打开。无真实资料、联网来源核验、Android或外部发布；本段不是完整研究体验或V06整体放行。
