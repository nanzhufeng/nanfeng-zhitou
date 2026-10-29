# G11 本地单张 PNG OCR 研究输入：限定收据与接续

2026-10-02；MC-06/07/09/12/13；原主线`01a08ba0-6c5c-7be1-939c-23b22d970eac`，当前`01a0fbfe-76a1-7700-b8f0-39a5052d36bc`。启动与验证阶段SQLite只读实际双方`gpt-6.1-sol/high`；后续依主线实时设置及最新CODEX_TASK_MODEL_POLICY门禁，不永久固定历史值。checkout始终本项目，无子代理、reset/clean、整缓存复制、真实系统Key写入或设备操作。当前分支`codex/v00-foundation`，源码commit仍`53fa319892676a462533cde44be0b2b1c0b68fde`/dirty。

**已实现单张PNG的普通客户端研究负责链，并通过真实本地引擎的合成Native用例、冻结快照读档与UI模拟。G11和G01–G24尚未完成；JPEG、扫描PDF、自动方向/缩放、普通登录后GUI及真实金融来源仍待处理。** 权威边界见[ADR](ADR_G11_LOCAL_PNG_OCR_BOUNDARY_20261002.md)。旧A候选没有再次启动，G15首次GUI未证边界和G01/G03新Key P0完整保留。

## 实现与数据责任

研究ArchiveExtraction追加可省略的image_ocr元数据，PNG适配版本`windows-media-ocr-png-v1`。保留原图原字节SHA、原尺寸、实际语言、唯一candidate_id、识别原文与SHA、OCR行UTF-8区间、每词原图像素包围框及本人reviewed确认。旧DOCX/PDF字段省略，旧原件及Evidence指纹不变。未覆盖或修订既有研究事实，没有新平行数据库。

普通Identity Finance入口对ResearchImageOcr提前路由锁外用例：锁前核本人key/lease/scope及可写范围，登记唯一job；锁外本地识别；返回再核原job、身份/lease、研究scope及非恢复只读。普通generic直接识别拒绝。后续Read必须携本次唯一candidate_id，A结果不能读取B同scope的新候选。ResearchSave必须匹配当前Native候选的完整scope、lease、原件SHA和全部提取快照，唯一允许的变化为reviewed=true。首次核对、研究保存授权分开；未勾选、伪造词框及旧结果拒绝。

UI使用既有原报告文件入口，显式OCR语言，原图/文字/词框同时可见，默认未核对；不依赖AI开关、API Key或服务配置。原件和引擎输出只读，修正文另录手工文本，不套旧框。相同mount换scope显式清输入、授权、busy与消息，generation拒迟到；同scope跨模块草稿保留。历史OCR读档只验证原件SHA、已知版本、文字SHA、字节和几何完整性，不调用当前引擎。手工证据选择可沿现有负责链引用OCR行，明确不是原二进制字节位置。

## 定向证据

| 层 | 证据 | 范围 |
|---|---|---|
| 普通库检查 | `.runtime/g11-image-check-second.log` exit0，6.93s | WinRT bindings与普通库编译；22 warnings保留 |
| 领域 | `.runtime/g11-image-domain-final.log` 7/7，0skip | 新PNG完整性/核对/几何/未知版本8分支；受影响旧DOCX/PDF/原件/Evidence指纹合同 |
| Native与实际引擎 | 最后`.runtime/g11-image-native-closed.log` 3/3，0skip，2.19s（此前final2.22s） | 实际Windows中文OCR两行15词/56字节；锁外try_lock可用；未核对/无授权/伪造词框拒绝；本人SQLCipher原件完整重开、不自动候选/发布；lock/lease/scope/readonly四种迟到拒绝；旧candidate读取新candidate拒绝 |
| UI模拟及读档 | `.runtime/g11-image-ui-final.log` 3/3，0skip，8056.9589ms | 新同mount换scope延迟结果拒绝与可重新识别、默认未核对、原图呈现、核对不保存；冻结OCR重开和Evidence定位无识别副作用/篡改拒绝；旧草稿跨页/失败/保存/unmount回归 |
| TypeScript | `.runtime/g11-image-typescript-final.log` exit0 | 最后普通Release另编译前端 |

合成原图由`.runtime/g11-create-synthetic-image.ps1`生成到`.runtime/g11-synthetic-research.png`（1600×450）。首次PS5无BOM脚本将中文画成乱码，已实际查看图确认；改为ASCII代码点生成正确中文后实际识别通过。首次Native最终断言失败来自夹具原图乱码，不是把文字缺失改成成功；首次UI20ms等待不足，改为最多1秒、每次act等待的有界busy条件后绿。全部初始失败日志保留，未扩大内存或重跑系统Key探针。

三个Native实际引擎测试随后加了显式fixture `#[ignore]`属性，以免普通全库测试在没有该合成资料时失败；最终用`--include-ignored`明确执行全部3项，0skip、2.19s，编译10.40s，覆盖当前BUSY/TIMED_OUT实现和最后属性状态。超时分支没有强制制造系统OCR超时，仍未验该分支。命令须PowerShell数组传递Cargo的`--`，首次裸双横线被PowerShell吞掉、未实际执行测试。正确形式：`$cargoArgs=@('test','-p','nanfeng-zhitou','--lib','research_image','--','--include-ignored','--test-threads=1','--nocapture'); & ./scripts/cargo.ps1 @cargoArgs`，临时设置NANFENG_RESEARCH_IMAGE_FIXTURE为合成PNG绝对路径，finally恢复。

## 普通构建与未验边界

普通`scripts/app.ps1 -Mode release`已完成exit0，Rust3分05秒；日志`.runtime/g11-image-ordinary-release.log`。exec35434已回收，最后Native24111也回收，没有本线程遗留Cargo。构建前C77.18GiB/D431.44GiB、普通EXE运行0；固定`D:/CodexBuildCache/nanfeng-zhitou-target`。临时jobs1、RUST_MIN_STACK8388608、testthreads1、NODE_OPTIONS2048均finally恢复。新Windows features只启用既有windows0.61.3系统接口，无安装组件或新增OCR模型。PDB/OpenSSL及既有输出文件名警告保留，不称无警告发布。

最终schema2`.runtime/windows-release-build.json`：EXE`515D392662C55C3F7EB98DF893876DC0C6AB65D0E204D8ED7CB2602B49F17AEC`、58584064字节；资源`305E3A7D33B60B779F004C7F2B5EBEA71BD997D8FA9BB6D2935B01B12F67DF9D`。旧普通Release`712AC519`/资源`0AA6BEA0`仅G15历史。没有G11普通GUI验收，不启动主线禁止的同A；没有生产身份、真实来源、视觉/DPI、安装、长期或多端放行。

## 下一唯一主要工作

接续先核全部WIP和原主线实时模型门禁；普通构建及最终显式fixture已闭合，不重复整套已绿链。下一先用新建自有空guestRoot做普通软件guest GUI烟测（不复开旧A、不激活、不写真实系统Key），随后继续G11图像/扫描输入主能力：JPEG、明确方向/缩放坐标空间、扫描PDF各有独立代码和合成证据，不因PNG部分通过称整个OCR或G11完成。普通登录后本人OCR核对/保存/关窗重登GUI需合法隔离身份路径，不创建新系统Key绕过P0。真实金融原件缺失只阻断来源验收，不阻断已确定客户端代码。继续总G01–G24与G24分层证据，不能用本收据结束总目标。

接续派发前已用主线新增`check-codex-task-model.py --main-thread ... --task-thread 本线程`回核targetVerified=true、双方sol/high；它不证明历史回合采样已切换。下一派发前仍重新读取实时参数、明确传model/thinking，并在创建后用返回ID再次门禁和wait确认实际启动。

唯一串行后继`01a0fc25-02ee-78a3-93be-00be98a1056c`已local显式sol/high创建，返回ID门禁targetVerified=true，与原主线实时两字段一致；wait确认active/inProgress并已开始交接/新空guestRoot核对。本线程在派发前停止产品源码、测试与构建，派发后只更新此接续回核。三个动态入口byte0补后继，原字节后缀保持。最终context_gate必须传本线程精确JSONL；一次传整日目录误选新后继无token事件，属只读审计选路错误，已改精确本线程，不是产品测试失败。

Native实际所有者切换分支、OCR超时取消分支的行为尚未有本轮定向执行证据；实现有key/lease/job再核，但不得把四种已验分支扩大为所有安全分支已验。没有OCR独立进程私有内存硬限额，10秒异步等待超时取消未知会封锁本进程重试，不等于所有系统API调用硬墙钟。
