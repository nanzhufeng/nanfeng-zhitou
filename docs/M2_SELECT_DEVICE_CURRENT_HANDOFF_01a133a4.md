# M2 普通输入连续性收口与手机 UI 主线接续

2026-10-13 14:42 +08:00，LOCAL ONLY。完整 MASTER Active；本轮验收按用户最新主线优先方向结束，不自建写者。ROOT 01a08ba0-6c5c-7be1-939c-23b22d970eac；writer 01a133a4-d09d-7f21-b936-0b299cc7d0ba，实际新回合 sol/medium/never/danger-full-access，起止主线设置/权限匹配。

## 用户可见成果与边界

已安装 c42e QA 包中，访客普通研究无需身份授权即可真实触摸选择 SYNRESEARCH 与已有研究。三类普通编辑区共8字段由正常ADB键盘录入：候选标题/正文/时间范围、原报告来源/正文、证据标题/作者/定位说明；412外屏与842内屏同PID保持全部输入/选择/7KV，新boot/PID2004冷重建再次逐字恢复。授权勾选、待核对JSON未恢复；无业务保存、AI或发布。证据原报告仍未选，UTC/证据选区/真实附件及完整保存未验证；这是输入连续性子集，不是完整M2。

当前包 SHA256 c42e39080a8cf922aca1a32f5b4767f2f5d8b58d85c0cc796bb58c45675ffa52；既有完整构建绑定 m3-bound-m2-select-01a133a4.json、Debug issuer0f89bc92…保持。本sol回合无新构建/安装。后续关闭空入口修复和文案/功能审阅源码尚未编入此包，不能把当前源码全称包内已验。

## 保真与失败证据

证据全部在.runtime/android-identity-qa：
- m0-app-cold-authorized-01a133a4sol-guest-visible-option.json：真实选择；m0-app-cold-authorized-01a133a4sol-native-study相关结果沿m2-guest-study-selected-01a133a4sol.json。
- m0-app-cold-authorized-01a133a4sol-native-fold.json：两屏；m0-app-cold-authorized-01a133a4sol-reconstruction.json：输入/7KV/研究；m2-reconstruction-association-01a133a4sol.json用既有保护before/fold/current、原boot/安装/guardian补断言证券、研究、不同PID/socket、不同boot及完整c42e绑定，未重跑重建。
- service/m2-ordinary-inputs-before-fold、m2-reconstruction-current均带01a133a4sol后缀；后者为当前8字段/7KV保护点。m2-guest-facts-preservation-01a133a4sol.json：原guest7正式事实相对旧01a13309原基线、重建前后精确不变。
- m3-owner-classified-01a133a4sol-installed-v2.json：本sol首boot合法本人/owner后8owner/17collections unresolved0。后续访客冷重建仅复核guest，其他7owner未新授权重采，不把前证据外推。
- m2-ordinary-kv-classification-01a133a4sol.json：原4键未删除；2个导航键仅version1/view按当前账户/guest变research，另外2键原bytes保持。新增guest位置、候选、材料3个version1键，命名空间逐项核对；候选1份，材料original/evidence两类未提交输入，无授权/预览/业务重发，不忽略普通区。
- 旧15非空输入中此前7未归类已核清：3个候选字段来自原生持久私人草稿，另4个为base/bull分支及上月月份默认；m2-private-input-provenance-01a133a4sol.json证9候选输入与1份Native草稿精确、pending0，m2-seven-input-provenance-final记录其他默认。DTO只service。

SYNM1PHONE是关闭的私人研究折叠区控件，并非账户普通证券；账户普通库为空，guest SYNRESEARCH原7事实存在。旧驱动未排除关闭details，且中心点/整屏滑动会过冲，已收窄为唯一真实可见节点、实际滚动区域/位移和可见部分。role=option原生行标clickable=false仍可真实触摸；输入无独立a11y名称时以唯一EditText实际边界、只读命中几何与实际键盘焦点核实。CDP仅读取，不设值/click/focus/scroll，不注入认证或事件监听。正文分号转义失败保留，已用正常End键追加本轮确定QA前缀后续，全部8字段最终精确。不上升为通用驱动交付。

## 退出源码与验证

真实触摸获焦及一次Enter后，PID1934与退出确认仍保留。m2-exit-keyboard-reserved与确认触摸日志保留；获焦不证明handler执行。m2-exit-ref-observation记录当前PID2004实际回调关闭对象存在，Native真正退出根因未闭合。

已修源码空closeLifecycle静默成功，改显式失败并提示继续编辑；确认文案准确区分已存检查点与临时输入，按钮为“确认退出”，unknown/金融保护沿原逻辑。范围InvestmentWorkspace.tsx、SettingsDraftLifecycle/InvestmentWorkspace消费者和既有功能审阅。m2-exit-null-red真实RED；关闭专项8/8、TS通过；末次提示“尚未保存”由金融关闭定向1/1覆盖。

相邻全集本轮81/107、26fail；一次精确旧源码/旧测试对照82/107、25fail，源码/测试finally完整恢复。唯一新增失败为提示文字正则，改回“尚未保存”后上述定向通过；未再跑107全集，其余25基线红灯未修，不能称相邻全绿。日志m2-exit-workspace-baseline-comparison、m2-exit-financial-close-target均带本轮后缀；源码关闭缺口修复不等于手机真正退出修复。

## 精确句柄终态

原AVD NanfengZhitou_Fold_API35/5580/D原userdata、RAM4096/heap576/swiftshader/no-snapshot-load/save不变。sol首guardian38742与guest guardian91253原句柄正常sync关闭、exit0；最后restore guardian11138持qemu42148原HANDLE，**在本轮关闭指令前非请求终止**：wait0、qemu exit0、launcher0、guardian0，normalClose=false；来源UNKNOWN。最后只读preclose首emu avd name失败，未发新输入/关闭/重启。m2-sol-stage-stop-01a133a4sol.json与原guardian收据保留。无已知live自有操作；不把最后一轮称正常sync关闭或后验全资料保真。

全部WIP保留；当前分支codex/v00-foundation、HEAD53fa319892676a462533cde44be0b2b1c0b68fde+DIRTY，1841口径。无reset/clean/stash/主设备/connected测试/发布/记忆改动；Rollback UNKNOWN。旧Trichrome SIGSEGV、两Job PARTIAL、ARM/真实IBKR/正式issuer与全MASTER缺层保持。

## 唯一下一主成果

按当前AGENTS及[主线开发Skill](C:/Users/Administrator/.codex/skills/develop-software-with-mainline-focus/SKILL.md)进入最新批准手机UI真实实现。权威为MASTER顶部最新确认：内外屏同五底、首页无总资产、资产数值和独立分析分开、头像全部11项及设置；旧MC14首页资产/内屏Sidebar被最新确认覆盖，Windows UI_CANONICAL不用于推手机。

先核MobileHome.tsx、mobile-investment.css、PersonalMenu.tsx及实际页面，交付一组完整手机首页/导航/设置入口缺口，保留诚实空态，不填假行情。复用已有连续性证据；退出确认、证据原报告/完整保存、M2publication unknown/问题/日志等缺层仍在，依最新总控排后续，不永久跳过，也不再循环research驱动或扩展About旧测试。新回合先核actual model/权限/context_gate，再安全实现，不复建/安装当前c42e来刷通过数。
