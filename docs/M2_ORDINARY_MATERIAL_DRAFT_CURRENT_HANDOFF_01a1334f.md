# M2 普通原件→证据编辑重建连续性

2026-10-13 12:07 +08:00；唯一writer01a1334f-1a87-78f2-a393-869c4e946b47，ROOT01a08ba0-6c5c-7be1-939c-23b22d970eac只读协调。完整MC00–18／11模块／G01–24／M0–M5仍Active。短状态见[PROJECT_STATUS](PROJECT_STATUS.md)；[前候选交接](M2_ORDINARY_CANDIDATE_DRAFT_CURRENT_HANDOFF_01a13329.md)、[旧设备交接](M2_DEVICE_RESEARCH_RECOVERY_CURRENT_HANDOFF_01a13309.md)继续有效于各自范围。

## 结果与所有者

原ResearchOriginalForm／ResearchEvidenceForm只持组件输入，普通消费者重建后两段原文变为空，真实RED见m2-material-red-01a1334f.log。MC03/12/13/15/18、M2/G04：Research仍独占正式原件/证据/冻结事实；新增OrdinaryResearchMaterialDraft仅拥有普通未提交编辑和原ID核对检查点。没有Rust/认证/金融DB改动，没有业务自动保存/发布/AI。

普通namespace provider沿OrdinaryResearch→ResearchPanel→原件/证据原表单；原私人/基金入口不供给该context。原件保存完整来源/UTC/正文，以及实际文件名、Base64原字节和SHA，不存路径或文件句柄冒称恢复。证据保存原报告/纠错ID、选区、标题作者/含义/定位/UTC/模型说明及原记录指纹。恢复不产生正式事实或冻结引用；须人工重新准备、勾选和沿原research_save保存。原research功能审阅已同步，低频重读/明确丢弃在原编辑器，无新常驻导航或弹窗。

普通材料键nanfeng.ordinary-research-materials.v1:<namespace>；普通内容不宣称加密。字段/scope/版本严格，凭据/access_id/授权/预览/任意命令不进入协议。owner/catalog/entity结构判等，属性顺序不分新scope，重复语义范围拒绝。每原件≤1MiB，每snapshot≤2MiB，每namespace≤4MiB／32活跃；校验后CAS/写回原bytes核对。不同kind各有缺省范围clock，原件清除不误使证据空范围过期；全clock单调，已清原scope旧写拒绝。实际WebView配额另可能失败，限额内不保证物理持久性；只明确核对或本人丢弃回收当前scope，不淘汰材料。

## 未知、失败与附件

业务发送前保存仅kind/原ID/规范内容指纹及retry_id。重建只读同scope原ID：相符→清检查点；不同→保输入/未决；未找到→仅解除pending，保输入和retry_id，仍需人工审阅或明确丢弃。没有重发。检查点写入或精确读回失败不发业务；人工原ID核对后若本机回执精确匹配原/目标检查点才能解除失败，避免锁死，不盖新正文。

已读取DOCX真实字节重建后精确保持，须明确重新读取并走原本地解析。图片/扫描PDF只保存原bytes和正文，不保存OCR candidate/session、方向确认、页图预览、reviewed状态或生成JSON。恢复须本人重新设置所需读取参数并明确重新读取，重新OCR仍走原入口；不自动识别。失败保bytes及当前新输入；新识别的确认默认未勾选。缺/变原报告显式提示并拒绝无声绑定新内容。迟到读取不覆盖新输入或其他namespace；存储失败保旧bytes，明确重读保新编辑。

## 当前证据

日志均在.runtime/android-identity-qa，Node各进程2048MiB、串行：

- 最后 **14/14、0skip，13.5426755秒**：m2-material-final-01a1334f.log。真实OrdinaryResearch完整两段原文→重建→人工保存→证据全选/正文含义→重建→人工保存，冻结publications精确保持；实际DOCX字节重建/重新解析；原件与证据已提交/未提交unknown、错内容保留/精确读回清除/原ID保留不重发；scope重排/重复、32活跃/容量/旧写/namespace、损坏与禁字段；配额和检查点读回失败；缺/变原件、迟到新输入；PNG与六页扫描PDF原bytes/确认不恢复/明确重读失败保真。
- 最后相邻 **5/5、0skip，16.1051979秒**：m2-material-adjacent-01a1334f.log。普通阅读/冻结发布/位置2、原私人候选unknown1、原PNG/JPEG入口2。
- 最后TS exit0：m2-material-final-ts-01a1334f.log。

React／DOM、普通编辑localStorage、DOCX本地解析和图片/PDF校验是实际生产消费者；正式Native研究边界及OCR引擎使用既有隔离fixture，不是设备输入或系统OCR实测。无本轮App/APK构建、安装、AVD或视觉QA；旧1ccd包/Debug signer/8owner及4KV仅前源码，不覆盖本增量。前轮select原生选项缺安全映射仍NOT RUN，不重复旧失败/PIN/boot。真实数据缺失只跳对应层。

## 红灯与保护

目标RED如上；随后权限勾选首测试选错checkbox是驱动错；证据空范围被原件clock推进导致落盘冲突是产品分叉，改各kind空范围版本后绿；原件/证据同React key警告用kind前缀修正。first矩阵fflate未安装是环境错，改复用既有DOCX fixture不安装依赖。quota/读回失败首夹具误改Storage proxy未拦方法，随后明确window适配器才真实施加失败。扫描PDF首轮未等到六页校验完成，改有界idle等待后绿；全部失败日志保留，不弱化断言。

1833原all WIP全保，新增模块/消费者测试/本交接3项，收尾1836。HEAD53fa319892676a462533cde44be0b2b1c0b68fde+DIRTY/codex/v00-foundation。无reset/clean/stash/DB回退/connected测试/主设备/外发/全局规则或记忆修改。模型权限起止与ROOT均gpt-6.1-sol/medium/never/disabled；原JS/CLI真官方父状态/UTC/归档hash刷新，最后实现门禁OK/context48.85%/effective155669，无阈值修改。无本轮live build/AVD；结束CIM cargo/rustc/qemu/emulator0。

## 收口与下一步

动态前快照m2-material-before-status-01a1334f；四个原consumer变更前文本在m2-material-source-before-01a1334f供逐项比较（文本快照，不称原始文件bytes）；回滚仅本增量，不整文件Git还原或清未提交原件。旧候选及设备收据不变。

本writer收口后停止写/测试/构建/设备，由ROOT唯一续派，不自建后继。ROOT最新要求优先把候选＋本材料能力落到当前手机，不无限转本地小草稿。下一先核原SELECT、WebView映射与Android实际Popup的安全可访问性诊断：基于既有驱动/原WindowManager与系统a11y证据定位真实Popup选项能否被可靠语义映射；只有明确新路径后才正常真实输入，不猜坐标/CDP改值或直接Native写，不自行改选择器、不重复旧失败/PIN/安装/boot。路径不足记录对应层NOT RUN；如可安全准备实际QA，再一次绑定当前生产输入/ViteCargo/APKSO/签名/Job的普通构建并验完整恢复。publication unknown、问题/日志等仍是后续真实缺层。跨WebView/断电、全OCR参数/页图任务恢复、全草稿、外屏IME/完整视觉、ARM/长期使用、真实IBKR、正式issuer/交付与完整M2/G04/MASTER均未放行；旧Trichrome SIGSEGV及两旧Job PARTIAL保留。

最终7个受改源码/测试文件full bytes SHA、既有research-ordinary-native完整fixture hash及同scope原件/证据各document的独立bytes/SHA记录在m2-material-source-binding-01a1334f.json，声明源码/合成范围而非build绑定。全部document与既有声明SHA核齐，无正文/凭据DTO进入摘要。

收口回核source/fixture hash均当前，手机入口历史完整bytes保留（原hash b29c9eb9…），PROJECT_STATUS4995B；workflow前后HARD_ERRORS none，既有AGENTS长度软警告保留。最终原门禁OK/context53.4%/effective190557，m2-material-final-budget-01a1334f.json。源码/测试/build/设备此后全部停止，无live handle，完整MASTER不标complete/blocked。
