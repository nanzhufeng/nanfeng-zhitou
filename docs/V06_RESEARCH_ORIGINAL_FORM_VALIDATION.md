# 本人原报告文本录入（2026-09-12）

对应MC-06/12/13。ResearchOriginalForm位于已有资料输入折叠区，生成原接口接受的ResearchFact `{kind:'original',fact:OriginalReport}`，不直接保存、授权、发布或生成证据/成交。保留高级JSON及合成模板，仍由原授权复选框和“保存研究事实”确认。

## 数据与状态

明确本地档案标识或HTTP(S)原始网址，发布时间按UTC解释并严校日期，不把本机时区混入；采集时间为生成时刻。原文按UTF-8无损编码、保留BOM/换行/尾部文字，计算SHA-256。空/超过1MiB、孤立代理字符、未来日期、非法scope/id、控制字符来源、非HTTP(S)或带账号密码网址拒绝；来源仅作文本标识，不请求网络。

编辑表单清除旧待核对JSON与授权，生成中本地代次防止过期异步结果回填，证券切换也清除未保存JSON/授权。生成内容不含自动授权；成功保存沿既有不可变/防重/身份门禁，原记录不覆盖。沿现有白卡/折叠结构，功能审阅已列出，不新增常驻导航。

## 红绿与构建

首合同未实现时为红灯，3项生成合同验证独立UTF-8字节和SHA-256、精确UTC/当前采集、HTTP(S)/凭据拒绝、非法日期/大小/字符、scope复制。首次只测OriginalReport正文，未覆盖ResearchFact外层，导致真实保存缺kind失败；已修正生成器输出及合同为完整接口负载。最终`.runtime/validation/research-original-envelope.log`3 passed。不能把首次绿灯夸大为当时已保存通过。

TypeScript及修正版Windows debug/no-bundle构建通过，日志`research-original-check.log`、`research-original-envelope-build.log`；无Rust规则/迁移改动，不借用以前Rust测试数量。

## Windows现场

扩展现有`output/playwright/v06-meeting-contribution-20260912/run.cjs`，实际表单代替首次原报告合成按钮。生成后Native读取确认原报告数仍0；勾选授权再编辑时JSON清空/授权撤销；重新生成后用原保存入口继续证据/候选/正式研究及后续归档。恢复只读应隐藏写表单并显示原正文。

a至e根失败均保留。起初误读了等待位置，以为二次生成未完成；e日志确认二次生成raw长度1072且两个生成按钮均准确点击，stack对应保存后等待。真正根因是缺少kind封装导致Native反序列化拒绝，Identity异常路径清空视图显示登录。修正版未修改后台校验或身份异常处理。

最终f根`.runtime/v06original-f-20260912`，日志`.runtime/validation/research-original-desktop-f.log`，句柄38736退出0，result13项通过且匹配当前EXE哈希。实际填写/生成未保存/编辑撤销授权/原入口确认均通过，后续证据与正式研究及会议原来源回读、重启和加密恢复只读通过，恢复没有写表单。没有把输入文本生成当作后台保存成功。

research-original-form.png已目视检查，白色输入面、UTC日期语义、生成未保存提示完整可读；既有折叠结构/绿色局部操作保持，没有新增常驻导航。页面错误0，Native/服务stderr空，受控进程存活0、9467/17365监听0。实际GUI覆盖本地档案文本，URL/无效日期/字符等拒绝由生成合同覆盖，未称全部输入状态的GUI验收。

无真实资料、API、Android或发布；不代表完整研究输入或V06放行。
