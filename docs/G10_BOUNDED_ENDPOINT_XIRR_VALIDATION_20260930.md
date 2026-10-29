# G10 简单两端严格 XIRR 与贡献呈现收据

阶段切换已创建并确认接续聊天 `01a0f09d-1365-76f0-a5ba-e44424eccd2c`，同 checkout、默认模型，下一 G16 主能力；没有创建 worktree 或丢弃 WIP。

2026-09-30；MC-03/04/12/13；同 checkout 全部 WIP 保留。数学边界见 [ADR](ADR_G10_BOUNDED_ENDPOINT_XIRR_20260930.md)。G10 与 G01–G24 未整体完成。

旧代码独立 19 日 -10000 → 10300 回归明确失败 0/1，integer_capacity_limit。新身份范围预览使用有界精确整数两端比较；严格 XIRR 6/6、身份范围 4/4、证券来源与分红/现金/FX/重开存储 6/6、完整旧结构冻结原算法与原字节 audit 1/1。前端贡献呈现合同通过。日志 `.runtime/g10-xirr-{red,green,storage-green,legacy-green}.log`。第一次独立区间测试错误读取 Decimal mantissa 而未消除 scale，已按整数规范化修正；精确包根符号断言保留并通过。旧闰年能力断言分成新严格成功与旧近似重放，不删除历史诊断。

普通隔离 Debug PID130828 与确证身份子PID126104正常关窗退出。完整前端/身份资源/Tauri Debug `scripts/app.ps1 -Mode build -FoundationProbe` exit0，固定 D 缓存与单构建作业，临时 Node 2048 MiB / RUST_MIN_STACK 恢复。新 EXE SHA `B20651D012574BDD8E237BBB8C20EA26CE049A5FBDA51B98BAA000C0A6A4D0EF`，包含前阶段报价理由128UTF8字节统一门禁；该理由门禁本次只确认入 EXE，尚未新增正常GUI专项。

隔离根仍 `D:/CodexBuildCache/nanfeng-zhitou-tmp/g10-corporate-entry-20260930`，原数据库/WebView、身份17379/CDP9239。PID156268正常原合成身份登录→组合原范围97eca918e1045c50ee315fa01227439c→期末2026-09-20T12:00Z/UTC0→期初2026-09-01T00:00:00.001Z→读取来源→原100USD分红现金正常分类、来源定位和非转账声明→正常预览/确认冻结。没有新增权益、成交、现金或范围版本。金额300USD，TWR精确3/100，严格年化XIRR区间 `[0.764451978331, 0.764451978377]`，宽4.6e-11。新冻结 `9f6b643159e3a13cd7fd540c14acc8ab`，算法 xirr-act365-bounded-endpoints-v2。

正常读取新冻结贡献：价格200、净分红100、利息/费用/税款/FX0，合计300USD。已证明同证券现金范围的维度在上方唯一列示，底部说明范围绑定；已实现/未实现严格可加总与全资产/因果仍未知。未证明来源的旧结果保留Unknown；无新增常驻按钮。新GUI回归确认底部不再重复价格/分红/费税/FX未知。

旧冻结 `3d5dc538d51917e131287163991253cb` 正常历史读取保持v1/原integer_capacity_limit和fingerprint `f55d5fb5151fd3451da89153e1af8afd6ba3cba1e5390a5764879a28b11d0e3c`；新冻结前后读取JSON逐字一致。PID156268正常关窗及确证身份服务退出，同EXE隐藏重开PID157276，原合成身份正常重登→收益历史→同新冻结贡献读取通过。旧/新读取JSON SHA分别 `df62e20022b947cc440e4f31585b179703db9724bb7eb042ed94ca8e21216541` / `05e80da5a33aab7cd656a401dbcdf757847353ccec5d3541dd97924eca69699b`，重开两者均一致。正常按钮是主路径；React已加载结果只读提取用于JSON比较，不调用内部函数或写库。原生证据 `.runtime/g10-xirr-{old-before,native-preview,native-frozen,native-contribution,normal-close,native-reopened,native-reopened-contribution,process}.json`。

受保护普通Release PID129372/南枫智投响应，SHA仍 `4F78184B15267F1E927DE77D43CFF8F140C08029D692D7908DEE1B91AA1097EA`。真实资料/凭据、主设备、外部发布未触及；未做截图视觉QA。新65536位数学容量仅用于两端证明，多日期仍有旧Sturm门禁，不宣称全部XIRR支持。

下一主能力：G16完整本地日志脱敏/健康自检/诊断导出，先核当前来源/权限与可见入口；真实凭据分支暂跳。前台功能审阅描述仍有历史源码阶段字样，下一源码/构建应同步本收据与XIRR版本边界。隔离GUI可供查看，不重复建立本冻结或金融事实。旧文档下方失败现场为历史；以本收据及CURRENT_HANDOFF真正首段为当前事实。
