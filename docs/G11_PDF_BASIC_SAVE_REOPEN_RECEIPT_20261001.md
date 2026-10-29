# G11 基础文本 PDF 保存重登收据

2026-10-01，当前链 `01a0f36d-659f-7cf0-a77c-8178b3798081`，原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。已只读 SQLite 回核双方实际 `gpt-6.1-sol / medium`。同checkout原682项WIP全保；单主代理、源码apply_patch，无worktree/reset/clean。方案及限制见 [有界PDF ADR](ADR_G11_BOUNDED_PDF_ARCHIVE_20261001.md)。此收据只放行基础ASCII文本子集，完整G11与G01–G24不放行。

正常隔离GUI：`.runtime/g11-pdf-native.log` 1/1、0失败、0skip；业务测试16.6702693秒，整体20.4148583秒。使用正常程序的证券→新建研究→实际文件input的普通change事件（DataTransfer注入独立生成的合成File，未操作OS文件对话框）→本人UTC核对→生成→勾选展示/存储权限→保存→完整事实精确重读后清正文→展开PDF正文→正常CloseMainWindow直接关窗，无丢弃确认→同身份重新登录→原证券→新建未保存空研究以打开现有原件→展开同ID。原件每个字节、独立摘要、正文、独立正文摘要、版本、两页位置完整deepEqual；非空可见正文逐字一致。不是数据库密文原字节比较，不证明资料真或真实授权报告。

ID `e346402c3c11490cbd0a278b0984572a`；owner `43d2ed4c2ba7c193accbf23658896f91`；instrument `e0a5191e7b3f3582bfdb79a737779974`。原件989字节SHA-256 `bfce7b2a75829a44983fa885d66c6b72cb2827b9434b9c335df0e10beac279c6`。正文57字节SHA-256 `0c1a54df5d1c53fe49edd5b194be8f15fb186eccecb80e8e8e2220eaf082370d`，内容“Synthetic PDF original\nProfit & risk: isolated test only.”，版本 `pdf-basic-pages-v1`，实际PDF页1 `[0,22)`、页2 `[23,57)`。位置属于派生UTF-8正文，不是PDF二进制偏移；按内容流顺序提取，不证明视觉阅读顺序。

前台 `.runtime/g11-pdf-frontend.log` 4/4、0skip：未压缩/Flate、真实页树顺序与独立预期、危险/损坏/循环/非文本拒绝、单流及所有流累计压缩展开超额拒绝、文件候选与重提取的原件/正文/版本/页位置篡改拒绝。TS `.runtime/g11-pdf-ts.log` exit0。核心 `.runtime/g11-pdf-core-final.log` 12/12：原研究冻结合同9项及归档3项。独立编码的旧original JSON指纹 `632764855b2dd57a7849ad209bf175c6d0e3c546196a57bf584c94468bd41248`、旧DOCX JSON指纹 `612b11cee6b8ddbc8cfc039d617502567976b65310eabbed956e93a601a287ad`固定断言均通过；空pages省略，旧指纹不变。

身份存储 `.runtime/g11-pdf-owner.log` 1/1：当前登录会话拒绝另一合法owner及无授权PDF，拒绝后无新加密头且研究事实仍为空；明确授权后完整封装重开一致。本测试是摘要/身份封装合同，不假装重新解析PDF。Core没有当前会话owner，不能由它单独证明会话身份；真正门禁位于 `identity_research::research_save`，检验当前owner与本人授权。

完整Debug `.runtime/g11-pdf-debug-build.log` exit0，42.30秒；测试EXE SHA-256 `F069C2B5D360B44167AEA9D80EA7002E8442818D4874764708E1CEF4E2534E43`。D固定缓存，构建/测试串行；临时栈、Node2048与TEMP/TMP及专项env全部finally恢复。普通Release PID129372持续响应，不关闭、不覆盖。

失败留存：`.runtime/g11-pdf-red.log` 是Node strip-only参数属性夹具装载错误；`.runtime/g11-pdf-poc.log`保留入口尚未支持PDF的真正红灯（其余PoC3项已绿）；`.runtime/g11-pdf-core.log`保留误将当前会话owner门禁放在无会话Core中的mutation9红灯，随后把Core测为ID形状并另建当前身份存储拒绝合同；`.runtime/g11-pdf-owner-red.log`保留PowerShell包装对`--exact`的命令参数错误，后以完整唯一测试名执行1项，不把0项当通过。

下一主线：常见中文PDF/通用格式。优先成熟解析器及真实资源隔离，独立生成器代表样本验证，不继续反复扩测本ASCII链。PDF.js仍未安装，候选版本/许可已查，但API图像限制不能作为总展开额度。扫描/OCR、真实授权资料、复杂PDF、完整Office与派生正文证据关联仍Unknown；既有二进制原报告不能伪造全文为原字节证据偏移。
