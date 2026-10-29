# G11 派生文字层证据选区与正常重登收据

MC-03/04/12/13；Research负责语义与写入，依据ADR_G11_DERIVED_TEXT_EVIDENCE_20261001.md。承接G11_PDF_GENERAL_SAVE_REOPEN_RECEIPT_20261001.md，不以原件读取冒充证据全链。

EvidenceOriginal允许已归档PDF/DOCX文字层；表单选择来源时从原件按原提取版本重新提取，生成时再次比对原件/正文SHA与位置，不把二进制UTF8伪装原文。证据保存完整派生正文，并新增archive_text_reference：原件SHA256、提取版本、format、选区实际相交的非空原页/段positions。Core强制绑定已保存原件的scope/source/published、摘要、完整文字层、版本及精确位置，拒绝自报正文/版本/页位、切断UTF8和纯换行空页选区。正文高亮仍用既有locator，但明确属于派生文字层。当前身份本人授权及既有保存终结/重开路径未另设入口，不新增常驻按键；功能审阅同步。

旧证据默认None并省略引用字段。独立Python按旧字段顺序编码的evidence(11)指纹`cd7301a8a992e09b8ab8b3a35cd85a614ead900418f951a8c98fbee5191a60ed`已固定断言；旧original/DOCX指纹与已发布引用保持。旧无新字段证据仍遵守原验证语义，不借本次增量重写历史。

验证：g11-derived-evidence-legacy-frontend.log 8/8零skip；g11-derived-evidence-frontend.log 1/1零skip（真实可移植worker核独立预期，mock IPC证明前台分发，生成中文选区及精确源页引用，篡改拒绝）；g11-derived-evidence-docx-frontend.log 3/3含DOCX实际容器重提取及派生第二段选区；g11-derived-evidence-view.log 1/1含标记/源页/安全文本呈现；form-final1/1。Core g11-derived-evidence-core.log 6+9=15/15，core-final6/6补DOCX源段正例、PDF跨页/空页与9种篡改拒绝；不以此宣称真实解析。TS exit0，完整Debug最终g11-derived-evidence-debug-final-build.log exit0、15.77秒，App SHA256`386EC4B11EF3C3133310078577F7D18FA7E962E86DDDF66110B0667511ACDE61`；先前完整构建61秒也绿，最终以此SHA为准。

正常GUI权威`.runtime/g11-derived-evidence-gui-visible.log`1/1、0skip、19.1627378秒（总22.6965859秒）。独立ReportLab中文原件2915B/文字层105B两页，经正常文件input普通change、本人才审阅/授权保存；其后正常证据来源选择、实际可见textarea获得DOM焦点、选取“利润与风险：仅作隔离测试。”、填写标题作者定位、生成、明确存储授权、保存、展开高亮；CloseMainWindow直接正常关窗，同身份重登、同证券、空研究入口重开完整原件和证据。二者完整fact deepEqual、非空visible逐字相等，片段mark精确相等，不直接写库或调用内部保存方法。文件仍为DataTransfer注入合成File，未操作OS文件对话框。

证据ID`07c4f48eb8024224922b02107370eaa5`，原件ID`3fed6e244ef34e5e9dc7828e0176ca00`，owner`1c457ed73a28da118f69e7da4fe896b9`。原件SHA`d54d048fcb5dd3292681005160c1a1eb3934e08b70219ec226bd7091fdbd3803`，派生正文SHA`8e091798f2bc213022ad2e76f4003a97b6b38371bac163f9ba9ec093ff2b7b29`；版本pdfjs-6.3.289-text-layer-v1；来源PDF页1[0,58)，选区派生正文[19,58)。只证明此合成文字层来源绑定，不证明图像全文、视觉顺序、内容真实性或真实报告授权。

首轮`.runtime/g11-derived-evidence-gui.log`红灯保留：停在选区预览更新，未保存证据。测试只展开内层details，隐藏祖先使textarea无法实际focus；修正为展开所有details祖先、可见滚入、非disabled和activeElement断言后标准选区事件生效。未改成全文、伪造JSON或扩大超时；没有修改产品选择逻辑绕过红灯。

当前保护Release129372/SHA4F78184B响应，最终无Debug/helper遗留；D固定cache、Node2048、临时env finally恢复，同checkout单主代理全部WIP保留。DOCX派生证据前台/Core已验，正常DOCX证据重登未单独执行；PDF/DOCX证据→Thesis候选/发布/来源筛选/历史导航跨版本完整用户旅程尚待补，真实资料/扫描OCR/复杂Office/G11/G01–G24未整体放行。下一在已有新证据基础补研究正式发布及精确原件/页位历史导航，不重复原件保存GUI。
