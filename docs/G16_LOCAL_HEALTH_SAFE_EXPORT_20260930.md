# G16 本进程白名单诊断、自检与本地导出

阶段接续已创建：`01a0f0b4-ecc7-73d1-a179-d26145de250a`，同checkout/default模型，下一G04正常草稿旅程；G01–G24持续，不创建worktree，不丢弃WIP。

2026-09-30；MC-03/10/12/13。同 checkout 全部 WIP 保留。领域负责人为原生 `local_diagnostics`，设置 → 关于 → 诊断预览沿既有折叠入口提供自检、字段/目标审阅与显式导出，不新增常驻导航。没有迁移、外部上传、真实资料操作或 Release 更新。

日志在采集处仅接收固定操作枚举、完成/失败枚举与秒时间；覆盖身份入口、会话、设备、偏好和身份财务调用，以及自检/导出。最多128条，保存在当前进程内存，重开后重新开始。未收集请求/响应正文、原始错误、bearer、凭据、金额、源文件或数据库路径，不采用先收敏感文本再正则脱敏。全部既有日志尚未审计，不能宣称完整日志脱敏。

自检只读探测现有本机身份服务协议（2秒上限，不启动/重启），核捆绑资源文件，并在专用诊断目录用唯一临时文件核可写性，RAII清理。分别显示可达/离线/不兼容、资源齐备/缺失、目录可写/不可写；私人数据库明确 `not_checked`，不读取账户、解密资料或对外联网。

页面先列出字段和具体本地目标目录，本人复选确认后，原生重新自检并自行构造最新 typed 报告；界面明确预览与最新导出可能不同。IPC不接受文件文本或目标路径。唯一 UUID 文件通过临时文件写入、sync及 `persist_noclobber` 保存；成功回执含实际位置及字节。路径只在页面回执显示，不进入导出 JSON。失败不显示原始异常，不报告成功，可重新自检/审阅/重试。导出文件不含上次导出自身的完成事件，后续自检可读取该事件。

## 验证

- 前台定向4/4，按 `--test-concurrency=1` 单并发且 Node 2048 MiB；异常私密字段与未知日志码不进入预览、离线保持明确、本人审阅门禁、失败无成功回执及重试通过。首次多文件 `node --test` 未显式串行引发 Vite HMR端口冲突提示，随后串行4/4通过，不沿用并发方式。TypeScript通过。
- 默认 Windows 原生定向2/2：128条上限与精确字段、可写检查临时文件清除及非目录拒绝。日志 `.runtime/g16-local-diagnostics-rust.log`。首次PowerShell裸 `--` 分隔被消耗，未执行测试；改用参数数组后exit0。
- 完整前端/身份资源/FoundationProbe Debug构建exit0；固定D缓存/单作业，Node2048/RUST_MIN_STACK临时恢复。日志 `.runtime/g16-local-diagnostics-debug-build.log`。EXE `D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe` SHA `027160612FB2F310192228B811870FB66B5DDF9D3E9EBD76D397BDEABFB7E464`。现有源码WIP未嵌入提交，页面诚实显示未嵌入。
- 正常隔离 Windows UI：访客设置→关于→展开→自检（ready/present/writable/not_checked）→字段/目标审阅→本人复选→导出，生成658字节实际文件；回执字节相同。源为正常按钮，未用内部函数提交写入或直接写数据库。
- 仅隔离专用诊断目录临时搬到同根唯一备份，原位置放受控非目录文件；正常导出明确失败、无回执、可重试。finally恢复目录；重新自检/审阅正常导出成功。第一份导出SHA保持不变，无重复覆盖。
- 原合成身份正常登录成功，日志只含authentication/finance等固定类别。共3份实际导出逐字段/枚举核验，不含合成email/password/invite、私密范围ID或绝对路径。正常关窗→同EXE同隔离根重开PID146820，自检正常、内存日志重置、3份文件SHA完全不变。

原生证据 `.runtime/g16-native-{selfcheck,export-receipt,export-file-check,export-failure,recovered-check,recovery-export,recovery-files,auth-journal,safe-exports,reopened-check,reopened-files}.json`；进程记录 `.runtime/g16-local-diagnostics-{process,reopened-process}.json`。隔离根仍为 `D:/CodexBuildCache/nanfeng-zhitou-tmp/g10-corporate-entry-20260930`，账本、身份、WebView及G10冻结保留，不重复建权益/成交/现金/范围/冻结。当前重开访客关于已展开自检供查看。

## 边界与接续

限定正常链已完成；G16整体及G01–G24未放行。全部既有日志脱敏、跨进程日志、私人数据库完整健康、正式身份与外部服务仍未验；没有截图，不宣称视觉QA。普通Release PID129372/SHA4F78184B始终响应，未关闭或覆盖。G10/后台观察功能审阅历史文案已同步，但G10多日期XIRR/全资产/真实资料仍保持边界。

回滚仅涉及原生诊断模块、身份调用固定码记录封装、关于折叠区与功能审阅文字及相应前台合同；无业务迁移，不需要删除资料。下一主能力优先G04正常跨页草稿→保存→关窗重读/锁定清除策略，先核现有源码与最小旅程，不继续无限扩展诊断故障测试。缺真实资料/凭据分支继续暂跳。
