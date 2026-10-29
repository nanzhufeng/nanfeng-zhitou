# G11 跨真页字段最终收口

2026-10-03；唯一编码者 `01a0ff11-f926-7561-9360-7d7d330d6848`。本轮收口前阶段 [跨页字段实现](G11_FIELD_ACROSS_TRUE_PAGES_RECEIPT_20261003.md)，遵守原 ADR 与 MC-05/06/09/12/13。不宣称 G11 或 G01–G24 全部完成；下一主线为 G09 持仓/基金客户端及舍入、OCR 导入校准，沿 G24 分层记录。

本轮仅修改 `FileFlow.interaction.mjs`：归档请求进入后，每轮 React act 内等待真实哈希错误与精确重试按钮可用，3 秒明确超时；同时确认旧来源仍被选中、两个来源切换控件仍锁定。锁定是回执不确定的安全行为，不等于 busy 未结束。首次错误地等待来源控件解锁的红灯完整保留，未改产品行为、未延长超时、未放宽错误断言。

| 本轮层级 | 证据（`.runtime/`） | 结果与边界 |
|---|---|---|
| 精准 DOM | `g11-field-pages-await-precise-final-dom.log` | 1/1，零 skip；首次错误期望保留于 `g11-field-pages-await-precise-dom.log` |
| FileFlow 相邻 | `g11-field-pages-close-fileflow-dom.log` | 36/36，零 skip，6433.7554ms |
| 存储 | `g11-field-pages-close-storage.log` | archive_trade_table_tests 11/11，零 ignored；规则重开、所有者/损坏门禁、旧精确重试、加密来源与独立恢复 |
| 当前普通 worker + Native | `g11-field-pages-close-{text,raster,legacy,empty}-native.log` | 四个精确 filter 各 1/1，零 ignored；新文字、新扫描、旧公开重放、真实空中页拒跳 |
| 新 Native 快照绑定 DOM | `g11-field-pages-close-bound-dom.log` | 3/3，零 skip，6124.1632ms；输入为 `close-text-text` 与 `close-raster-raster` snapshot JSON |
| 普通 EXE guest | `g11-field-pages-close-guest-{window,page}.json` 与 `.log` | 真窗口“南枫智投 · 普通候选”、Responding=true、11 导航、设置、960×760、Probe=false；未登录/激活/本人数据；helper 隐藏并 finally 停止，listenersAfter=0 |
| 源码与产物 | `g11-field-pages-close-source-{before,binding}.json` | 492 产品源码文件本轮收口期间 SHA 无变化；本轮只有测试变更；当前 EXE/resources 指纹与普通 Release 收据一致。该快照是本轮绑定，不冒既有构建时完整源码清单 |
| 保护 | `g11-field-pages-close-protection.json` | 25 protected SHA/bytes、四正式根 330 metadata 零差 |
| 工作流 | `g11-field-pages-close-workflow-{before,after}.log` | 无硬错误；全局已有 AGENTS 长度、12 项缺 UI 元数据、长技能等软警告不在产品收口范围 |

普通 EXE 仍为前任刚构建且本轮实际运行的 `D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou-app.exe`，SHA `6B0C368711AA9ACF4D7511E2155A69955C174A284E6E5A1C79E3DFCD765A9C5D`；resources SHA `06851AC1F0EA0C9C384A7C2908B33BED0017B99138413A3AA0C75EC20F07B23D`。本轮无产品源码变更，因此未重复构建；原普通 Release exit0 日志和收据保留。源码快照不能反推当时所有构建输入，只结合本轮 Native 与实运行结果限定陈述。

新扫描真实错字与三个缺失字段不改；原失败扫描样本、literal gold、全部红灯保留。旧公开重放新 random 来源 ID 不冒历史 ID 备份恢复。来源确认未金融入账，schema5 未改、无降级/删表。正式数据/凭据/设备、四探针、910 清凭据、外发、connectedAndroidTest、全局记忆修改均未触及。模型启动与阶段实时校验 exit0、targetVerified=true，双方当前 gpt-6.1-sol/medium；不冒已运行回合切换。

回退只还原本轮测试等待块，产品跨页功能及来源审计保持；文档入口新增前缀可移除，历史字节未改。后续不反复扩已绿 OCR 边缘，缺真实 Endpoint/金融来源只阻对应来源验收，继续 G09 客户端。
