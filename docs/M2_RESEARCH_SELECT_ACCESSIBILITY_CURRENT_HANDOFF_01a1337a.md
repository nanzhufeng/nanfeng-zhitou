# M2 研究选择器可访问性交接

2026-10-13 12:45 +08:00，LOCAL ONLY，PARTIAL。完整 MASTER MC00–18／11模块／G01–24／M0–M5 仍 Active。context91.84% HANDOFF 后本 writer 停止业务写、测试、构建和设备，仅完成交接。ROOT `01a08ba0-6c5c-7be1-939c-23b22d970eac` 等官方终态后唯一续派，不自建后继。

## 当前事实

- 目标仍是把普通阅读位置、候选正文、原件/证据草稿恢复落实现有隔离 Android 手机。本增量仅研究选择入口可访问性，不扩业务。
- 分支 codex/v00-foundation，基线53fa319892676a462533cde44be0b2b1c0b68fde+DIRTY。接手1836项WIP，业务后1839，本交接后1840（收尾复核）；全部原WIP保留。
- 前证据归[材料交接](M2_ORDINARY_MATERIAL_DRAFT_CURRENT_HANDOFF_01a1334f.md)、[候选交接](M2_ORDINARY_CANDIDATE_DRAFT_CURRENT_HANDOFF_01a13329.md)、[设备交接](M2_DEVICE_RESEARCH_RECOVERY_CURRENT_HANDOFF_01a13309.md)。旧APK1ccdc2d6…不代表当前源码。本轮未构建/安装/启动AVD/设备输入。
- 原设备XML50节点、0个SYNRESEARCH选项、0个Popup节点；窗口记录有可见NOT_FOCUSABLE应用PopupWindow。文件在.runtime/android-identity-qa/service/m2-security-options-01a13309.xml及m2-select-window-01a13309.txt。这表明主树映射不足，不证明人类触摸不能使用。
- [AOSP历史DumpCommand](https://android.googlesource.com/platform/frameworks/uiautomator/+/dec12c69b4e09679f691050d8fdcab0a5e474258/cmds/uiautomator/src/com/android/commands/uiautomator/DumpCommand.java)使用活动根节点；未核实当前Android15同一实现。

## 源码与验证

新增apps/desktop-mobile/src/ResearchSelect.tsx、research-select.css、ResearchSelectionMobile.interaction.mjs；修改ResearchPanel.tsx，仅替换“研究证券／按证据来源筛选研究／已有研究”三个选择入口。窄屏或粗指针采用模态dialog语义选项，桌面保留原生select；领域保存、脏稿确认、unknown阻止切换沿原逻辑。四文件SHA256收据为.runtime/android-identity-qa/m2-select-source-binding-01a1337a.json，仅源码绑定。

以下日志均在.runtime/android-identity-qa：

- m2-select-behavior-red-01a1337a.log：原入口缺可访问按钮的有效RED；更早red为错误fixture参数，不计产品RED。
- m2-select-second-01a1337a.log：较早消费者版本1/1、0skip，总4.7977453秒。
- m2-select-matrix-01a1337a.log：扩展首项消费者通过842.9838ms，覆盖选择/取消/焦点、脏稿确认与未知保存阻止切换。第二项30.2638283秒超时，无最终汇总及正常退出证据，必须保留红灯。
- 第二项包括外部点击、Android Back、禁用关闭、媒体宽度切换；具体挂点未定位。happy-dom组合媒体查询此前异常，已改两个标准独立查询取OR，但不能据此认定当前超时根因。没有超时后盲重跑或提高堆限制。
- 当前TS、相邻回归、构建、安装、设备、视觉NOT RUN。featureReviewCatalog.ts已有研究项待同步。前材料14/14、相邻5/5、TS仅属前源码。DOM测试事件不是设备输入。

## 原进程与门禁终态

- 实际turn01a1338b-708c-7020-8fd4-299b380dd438已核实gpt-6-astra/medium/never/danger-full-access，项目模型权限门禁与ROOT一致；前sol turn已停止。
- 原项目编排门禁HANDOFF/context91.84%、effective634165、turns3；真父状态/UTC/归档hash，不改阈值。压缩上下文不撤销此交接决定。
- 原测试exec2727查询Unknown process id，未取得原退出码。命令行进程盘点测试匹配0、cargo/rustc/qemu/emulator0；不补造测试正常退出证据。
- 只读CIM exec88234曾卡住。原OpenProcess HANDLE重核PID113456、birthTicks134363395746003460及完整自有只读命令后，仅取消该helper；原HANDLE等待终态成功。随后write_stdin明确exit **-1073741510**；再次查询Unknown process id。不是业务进程终止，不是CIM查询成功。
- 收据m2-select-interruption-close-01a1337a.json，UTC2026-10-13T04:37:37.033324+00:00。无仍需交接的已知live原测试/诊断handle。本轮无live构建/AVD；不推断其他应用状态。

## 下一安全动作

ROOT以干净同模型任务唯一续派，核对实际模型/权限/现场后，第一条仅只读诊断命令为 `Get-Content apps/desktop-mobile/src/ResearchSelectionMobile.interaction.mjs -Encoding UTF8 | Select-Object -Last 13`，workdir本仓库；再收窄读ResearchSelect的媒体监听/dialog effect。不要直接重跑完整超时矩阵。

定位无限更新、异步等待或夹具问题，有限诊断后再单组Node2048验证；补齐Back/外部取消/禁用/焦点/桌面/脏稿unknown，同步功能审阅，跑TS与必要相邻合同。之后才按原wrapper一次源码绑定构建，再以既有AVD与真实ADB语义输入验证恢复。

固定D缓存、one job、原提交内存阈值不变。仅NanfengZhitou_Fold_API35/5580与原guardian；无快照/wipe/新AVD/DB注入/connected测试/主设备操作。FLAG_SECURE不关，CDP仅读几何；原PIN/lease规则不变。详细运行门禁归ANDROID_QA_RUNTIME_POLICY及前设备交接。原8owners/17collections、4KV及exact/narrow基线按原收据核对；旧两Job PARTIAL、Trichrome SIGSEGV、ARM/正式交付及完整MASTER缺项仍在。

## 回滚与文档

只审阅回退本增量，禁止reset/clean/stash原WIP。状态快照m2-select-before-status-01a1337a.md、旧详细交接快照m2-select-before-legacy-handoff-01a1337a.md在runtime证据目录；旧详细交接仅加顶部路由并保原文。工作流审计前后m2-select-workflow-{before,after}-01a1337a.log；不改全局规则、Skills或记忆。Rollback point UNKNOWN；Secrets/config risk UNKNOWN（未全仓扫描）；无外发发布。
