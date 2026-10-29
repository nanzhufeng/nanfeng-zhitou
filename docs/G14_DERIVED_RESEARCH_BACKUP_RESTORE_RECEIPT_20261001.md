# G14：派生研究资料加密备份与隔离恢复

串行后继已创建：`01a0f42b-bcbe-7693-9821-32381bea9b95`，显式model=gpt-6.1-sol/thinking=medium；创建后只读SQLite回核与原主线均gpt-6.1-sol/medium。wait_threads实际确认后继active/inProgress，已开始只读模型策略/交接/G18证据。本任务此前已停止源码，只有文档收尾，唯一编码链。创建前WIP711、Release129372响应、HEAD53fa319不变。旧next4958B原字节/SHA0982A128F920A9BFA857C63A67A49199AC1A9986D8E3CC4C2DA07E2DBD9808C3归档`docs/archive/next-codex-prompt-20261001-01a0f40b-before-g14.md`。

2026-10-01，任务01a0f40b-5ef6-7911-95dc-cc6842f4b5fb。本增量完成限定合成资料主旅程，不放行G14整体或G01–G24。原主线01a08ba0-6c5c-7be1-939c-23b22d970eac与本任务只读SQLite回核均为gpt-6.1-sol/medium；HEAD53fa319/codex/v00-foundation不变，706项起始WIP全部保留。

对应MC-03/04/12/13，负责人为Security的备份恢复用例与Research的事实/版本。复用设置备份、RecoveryPanel及公司研究入口，无新保存真相源、无新常驻按钮；设置功能审阅同步。原件/证据/候选/正式发布及其旧指纹不改，无数据库迁移。范围只包括新隔离合成身份/资料库，不覆盖任何原库，不使用真实凭据、主设备或对外发布。

## 产品变更

恢复预检原来只有账户/财务来源摘要。现在从**所选已解密验证的备份数据库**返回研究原件、证据、候选、正式版本、研究决策及报告缓存六项审计计数；确认恢复及重新打开恢复库时，另从**该只读恢复库**实际审计返回结果。界面缺失字段显示“未提供”，不会填0、沿用旧预检计数或读活动原库冒充。结果只与同位置/候选ID的有效只读回执对应，返回原库后隐藏。精确正文及每版来源仍在公司研究审阅，计数不替代正文验证。

底层采用Research的audit_facts/audit_caches，与CashStoreAudit研究字段使用同一组验证读取器；原financial_recovery::audit的身份、金融、Research和其他原有领域审计均保留。预检领域错误原先被压成InvalidVault，现保留领域失败结果；解密/结构失败与其区分，恢复材料和备份raw不输出。

## 验证与红灯定位

- `.runtime/g14-research-recovery-frontend.log`：1/1、0skip，缺字段未知、确认摘要、重新打开采用新的库回执、缺结果不复用旧值及返回原库隐藏。
- `.runtime/g14-recovery-receipt-regression.log`：原确认/重新打开/返回的精确readonly与位置合同1/1、0skip。
- `.runtime/g14-research-domain-summary-storage.log`：1/1、0ignored、1.10秒。备份后原库额外新增一条证据，预检仍逐类型等于旧备份事实；恢复摘要与预检相等，拒绝用可写原库生成恢复摘要，所有原事实、正式历史、只读写入拒绝及异身份拒绝保持。此夹具未保存研究报告缓存，明确独立预期0，不创建虚假缓存。
- 完整App `.runtime/g14-research-domain-debug-build.log` exit0，35.50秒为前中间构建，26.75秒为诊断中间构建，**最终完整Debug构建33.98秒**，SHA256 `5E4B3E9C12B16F81086120DAE84E12344D616AE7D7A0211158450D57BB84BB33`。包含前端TS检查及App EXE，不用lib检查替代。

保留的红灯：`g14-research-backup-initial.log`仅因测试要求尚不存在的恢复section aria-label而停在入口，并误匹配旧独立大旅程；后续固定exact标题，仅当前一项测试。`g14-research-backup-docx-native.log`已生成包/材料，但正常文件change取消旧预检尚在进行，预检按钮禁用。`g14-research-backup-docx-ready-native.log`实际点击后预检返回原泛化错误；`g14-research-backup-docx-diagnostic-native.log`有界恢复区诊断明确为“持久化事件或回执不一致”，恢复码清空，未生成预览。新增summary曾调用通用cash journal的全域审计；改用Research负责的验证读取器后，同一内容DOCX夹具通过隔离恢复。现有身份财务恢复审计未绕过，通用cash审计本身未改；其内部具体哪一子合同拒绝未继续展开，不宣称已修复通用cash子系统。`g14-research-backup-docx-domain-native.log`已通过首次隔离恢复完整读取，后停在重登刚挂载时列表按钮禁用；统一等待正常按钮启用后完成最终链。所有等待仍沿用原有限等待，不增加超时、不直接request绕过按钮。存储早期编译可变借用及缓存>0误断言已纠正，缓存红灯保留在`g14-research-recovery-storage.log`，最终另存日志。

## 两条正常原生完整旅程

两条都经真实已登录工作区、正常文件change及本人表单建立资料，人工发布两版研究作为旅程准备；随后设置正常创建加密包、读取合成身份恢复材料、选择该包、正常恢复码输入、预检、核对六类摘要及新目录、勾选人工确认、打开新隔离只读工作区。在研究入口完整读取原件fact的全部原字节/摘要/提取版本/页段位，逐条读取完整证据fact、完整publication、非空可见来源/高亮/原件正文，以及冻结全文、期限、理由和六组要点；deepEqual或逐字相等。拒绝提供候选写入口。然后CloseMainWindow正常退出，同身份重登，通过列表重新打开**同一恢复库**再精确读回，最后返回**原主库同一location**再核对上述研究资料。

| 独立合成包 | 权威日志 | 当前测试 | 主旅程耗时 | 正式版本 |
|---|---|---|---|---|
| DOCX：1原件、2证据、2候选、2正式版本 | `.runtime/g14-research-backup-docx-final-native.log` | 1/1，0skip | 22.4150309秒 | v1 `5c29470b33ef6161c56fe4757129ad99`；v2 `5f3fcd05b4434b75465c01decd27290f` |
| 中文文字层PDF：1原件、2证据、2候选、2正式版本 | `.runtime/g14-research-backup-pdf-final-native.log` | 1/1，0skip | 27.8909801秒 | v1 `e8421df1cd076f9303dae8727404bf3d`；v2 `694659fd8acbb55cd002bc95b872090a` |

DOCX原件821B/正文56B，原SHA698b1525618339759c904af60df24f4a6b99b9c72f126def3c84bd4c9f66acd0，docx-main-paragraphs-v1，两证据对应段1[0,16)、段2[17,56)，不宣称Word页号。PDF为独立ReportLab中文2915B原件/105B正文，原SHA d54d048fcb5dd3292681005160c1a1eb3934e08b70219ec226bd7091fdbd3803，pdfjs-6.3.289-text-layer-v1，源页1[0,58)/选区[19,58)、源页2[59,105)/选区[75,105)。每版继续绑定自己的冻结证据，纠错不替换v1旧引用。两种格式是**两个独立包**，未冒充同包混合资料验收。来源正文均正常重提取，新/旧读取版本及native单任务Job资源限额不改。

日志`original_library_unchanged`只证明返回原location后**受测研究事实/冻结正文/可见来源不变**，不是原库密文逐字节不变，也不是全部财务数据全量对照。File仍为正常控件注入合成File，未验OS文件对话框。真实资料、真实用户恢复材料、材料遗失、异机/原库缺失恢复、扫描OCR/复杂Office及G14其余安全隐私能力仍未验；本轮未将恢复库切为可写主库。

阶段末普通Release PID129372仍为南枫智投且响应，SHA4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA不变，无Debug遗留。固定D缓存/tmp，临时RUST_MIN_STACK8388608/Node2048/env finally恢复，构建与GUI串行。workflow audit HARD_ERRORS none，软警告保持；context_gate66.13%WARN，主要能力完成后本任务停止源码，仅收据/紧凑串行交接。下一从G01–G24实际剩余主功能优先核G18定存提前支取与规范现金来源正常确认/重登闭环；若已有完整绿证据则不复跑，选择真正剩余主能力。缺真实原件/凭据暂跳但不算完成，不将本限定绿灯称为项目完成。
