# G11 通用中文PDF正式接入与正常保存重登

对应MC-03/04/12/13，Import/Research负责归档，格式适配器负责成熟解析。原主线01a08ba0-6c5c-7be1-939c-23b22d970eac、上一链01a0f36d、当前01a0f3b3-1daa-7192-b0fd-137160ae65ff已只读SQLite回核均gpt-6.1-sol/medium；起始694 WIP保留，同checkout、单主代理、源码apply_patch。

正式固定apps/pdf-parser/package.json和pnpm锁的pdfjs-dist6.3.289。白名单可移植包174文件/4,624,841字节：legacy两个mjs、package、Apache LICENSE、CMap及Adobe BSD LICENSE、worker；另附生成manifest。全部文件SHA及当前锁指纹已核对。不打包canvas/native addon、WASM、ICC、standard_fonts、渲染资源和source map；可选canvas虽入开发安装/锁，未进交付包。只复用既有node.exe文件，不复制第二套Node，不在identity-service进程解析。

普通Windows与foundation-probe注册extract_pdf_text，单任务permit失败/结束释放，spawn_blocking执行既有Job隔离。原件经有界stdin，未落地；Node环境仍只SystemRoot/NODE_DISABLE_COLORS，不传密码、会话、身份DB路径。新pdfjs-6.3.289-text-layer-v1经native严格协议、正文SHA和页定位校验；新文件、准备、读档统一分发。旧pdf-basic-pages-v1仍走旧读取器和旧限额，不静默升级事实。新Job私有提交256MiB、墙钟8秒/CPU5秒、有界管道按隔离ADR，不称累计展开4MiB或OS网络/令牌沙箱。原PoC资源/权限收据无需重复。

验证：前台g11-pdf-general-frontend.log 5/5零skip（新中文候选/准备/读档分发、独立全文、摘要、页位，未知版本/篡改拒绝；保留旧版本重提取）；Core g11-pdf-general-core.log 4+9=13/13含旧original/DOCX固定指纹、新中文/空页位置；native gate 1/1，正式包专项显式ignored执行1/1零ignored；TS exit0。前台测试使用真实worker核独立预期，mock IPC只证明前台分发；正式包专项才在native Job执行。首个gate命令因PowerShell吞裸--失败，随后用参数数组实际执行1项通过。完整Debug g11-pdf-general-debug-build.log exit0，Rust30.32秒，App SHA256 BC7BABF982EAFF0E2883B0A0D808EC6DAAD652FDDA94F23509761D46A8F4D872；不是lib测试。功能审阅随后已更新，后续构建须另记SHA。

正常GUI使用文件input普通change（DataTransfer注入独立合成File，未操作OS文件对话框）→本人UTC审阅→生成→明确展示/存储授权→保存→精确读回清草稿→展开→CloseMainWindow直接正常关窗→同身份重登→同证券→新建未保存空研究打开同ID，完整fact deepEqual、非空visible逐字一致，无直接写库。

- g11-pdf-general-cjk-gui.log 1/1零skip，17.4453126秒；ReportLab中文2915B→105B，原件SHA d54d048fcb5dd3292681005160c1a1eb3934e08b70219ec226bd7091fdbd3803，正文SHA 8e091798f2bc213022ad2e76f4003a97b6b38371bac163f9ba9ec093ff2b7b29；页1[0,58)、页2[59,105)。ID06bc7732852640d09fe0b0ab1eee9491，owner6183f76097094e2a8fc24f3aae72e9b5。
- g11-pdf-general-mixed-gui.log 1/1零skip，16.6048406秒；中文文字+图片空页3112B→28B，原件SHA a2457f133412ae584793b9a57d49a79f1617fefb5c8685fa18a622e38a1f4e35，正文SHA e2311e6995599d0e9084c3f3b264dde9e2c1e50d81b091250beccf1b3565cad6；页1[0,27)、页2[28,28)，重开仍明确“本页文字层为空；扫描/OCR未评估。”。ID2f3eeafd3f0546d3aeb0fe475945df2f，ownerf9c4ce5eb86c9e1a4ebcdfe04cfedffb。

位置只属派生正文，不是原PDF二进制偏移；不证明图像全文、视觉顺序、资料真实性或真实授权报告。下一补派生文字层证据选区、明确源版本与原页追溯；扫描/OCR、复杂Office、真实资料、G11与G01–G24仍不整体放行，不重复已绿原件GUI。D固定缓存，临时栈/Node2048/TEMP/TMP及专项env finally恢复；普通Release129372/SHA4F78184B持续响应保护，未关闭/覆盖。禁止设备、connected*AndroidTest、真实数据凭据变更、发布。
