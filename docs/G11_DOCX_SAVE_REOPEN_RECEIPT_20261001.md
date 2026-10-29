# G11 DOCX 正常归档与重登收据

2026-10-01，当前链 `01a0f346-9d00-7940-a3f4-60bf23a48b87`，原主线 `01a08ba0-6c5c-7be1-939c-23b22d970eac`。已只读回核双方实际 `gpt-6.1-sol / medium`。原674项WIP保留，同checkout，未创建worktree、未reset/clean，单主代理，源码通过apply_patch。

本轮增量遵循 [DOCX边界](G11_DOCX_ARCHIVE_BOUNDARY_20261001.md)，不将DOCX改写为G11 PDF/Office全完成。

正常原生：`.runtime/g11-docx-native-open-source.log`，1/1、0失败、0skip，16.8616863秒（测试整体20.4425921秒），身份服务stderr空。普通入口：研究证券→新建研究→现有真实文件控件载入明确隔离合成DOCX→核对UTC发布时间和只读提取正文→生成候选→勾选本地存储展示权限→保存→完整事实精确重读后清空→展开原件正文→直接正常关窗（未确认丢弃）→同身份重登→选择原证券→新建未保存研究以打开现有原件→展开同ID。未新增候选、金融事实或正式发布。

正常保存ID `3afe44e3d62e45de80e2bb718e1c80f7`；身份 `3eb2c3dc67e4fac18575758d001f3ce0`；证券 `a855214d9c27786c220d133440812ee6`。原件821字节，SHA-256 `698b1525618339759c904af60df24f4a6b99b9c72f126def3c84bd4c9f66acd0`；提取56个UTF-8字节，SHA-256 `1dc660f9ce9ec072593d8d51b16999e2bb824d8b94a3e38b31981e409f9877d4`；正文为“合成DOCX原件\n利润 & 风险：仅作隔离测试。”，两段区间 `[0,16)`、`[17,56)`。重登完整事实deepEqual（含原件每个字节、两个摘要、版本及段落）及非空可见正文逐字相等。此为正常程序读取证据，不是数据库原页/密文字节比较，也不证明真实原件真实性。

前台 `.runtime/g11-docx-frontend-final.log` 9/9，含原件与派生正文分离、stored/deflate、拒绝错误格式/CRC/大小/危险XML/复杂内容、输入及档案篡改拒绝、旧文本及草稿保护；核心 `.runtime/g11-docx-core.log` 11/11，含可选字段缺省兼容、摘要/段落/范围拒绝和原研究冻结回归。TS `.runtime/g11-docx-ts.log` 0。完整Debug `.runtime/g11-docx-final-debug-build.log` exit0，15.49秒，既有警告保留。仅复用D固定缓存，专项env finally恢复。

发现并修复：原生JSON字段顺序变化导致段落JSON字符串比较误报；`.runtime/g11-docx-order-red.log`有定向红灯，改为逐段编号/起止字节精确比对，正文、版本、摘要和位置检查均保留。初始缺模块红灯 `.runtime/g11-docx-red.log`；夹具点击/挂载过早 `.runtime/g11-docx-native.log`、`g11-docx-native-ready.log`；产品排序误报 `g11-docx-native-final.log`、`g11-docx-native-diagnostic.log`；重登误等需要Thesis的按钮及未打开原件区 `g11-docx-native-verified.log`、`g11-docx-native-final-reopen.log`。全部日志保留，不把失败抹成首轮通过。

该正常链对应完整Debug SHA-256 `0A0EC71AE481B6BB1B5F5353C0241B29C3DB8A7941B1A51685107FD110E48754`。普通Release PID129372、SHA4F78184B保持受保护，不覆盖、不关闭。

仍未放行：PDF/扫描OCR、旧doc、复杂Office、真实原件/权限/外部资料真实性、完整研究证据/Thesis全路径及G01–G24。下一继续PDF有界原件保存与页定位，先核依赖/许可/安全展开边界，不重跑本正常DOCX链。只读npm元数据已取得pdfjs-dist 6.3.289、Apache-2.0、Node>=22.13或>=24及可选@napi-rs/canvas；尚未安装或修改依赖/锁文件，尚未批准不受限PDF解析。标准图像大小限制不等于压缩正文展开限额；下一先做隔离PoC/资源门禁，不能据此声称PDF已实现。
