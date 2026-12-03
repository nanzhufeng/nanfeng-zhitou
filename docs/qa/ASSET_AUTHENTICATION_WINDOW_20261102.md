# 资产固定验证时窗验收 — 2026-11-02

核验时间：2026-11-02T13:00:31+08:00。底层 HEAD `b9ed0826169110a78b0c23ca55cafeb860ce5141`，范围为未提交 WORKTREE；没有提交、推送或发布。

## 用户合同与实现

最近一次成功系统验证起算固定有效期。选择 24 小时后，切后台、手机锁屏后解锁返回、App 进程死亡重开均复用原期限；到期、主动锁定、退出/切换账号和明确权限撤销按各自规则失效。后台或设备仍锁定时不能读取私人数据。完整裁决见 `docs/ADR_ASSET_AUTHENTICATION_WINDOW_20261102.md`。

会话由原生单调时钟管理；Android Keystore 的专属认证密钥保护 noBackupFilesDir 中的 AES-GCM 凭据。进程重建恢复原验证时间，不能以重开时刻续期。新增密文不是 WebView/localStorage 的解锁布尔值。账号所有者、金融密钥与读取前后租约检查保留。

## 实际 Android 验证

使用正式非 Debug 候选、API35 arm64、emulator-5600 的独立临时系统用户，正常系统 PIN 输入和真实认证回调；没有注入 owner 或授权，没有金融写入，没有 connected*AndroidTest/仪器包。原 user0 的锁、数据与密钥不作修改。

完整结果：`.runtime/mac-continuation/interaction-performance-thread20/auth-window-acceptance/native-round26/result.json`。

| 场景 | PID | 剩余毫秒 | 相对原截止时间漂移毫秒 | 结果 |
| --- | ---: | ---: | ---: | --- |
| background-return | 3698 | 86394441 | 15 | 通过 |
| system-process-reclaim-return | 6242 | 86381976 | 45 | 通过 |
| screen-lock-return | 6242 | 86372771 | 0 | 通过 |

初次有效授权进程为 PID 3698，重开进程为 6242。安全 `am kill` 未结束首次有效授权中的后台进程，实验明确退到仅针对测试用户/App 的 `am force-stop`，先证实旧进程消失再重开。此为真实进程死亡恢复实验，未制造真实内存压力或触发 lmkd；不能写成捕获了现场低内存回收。

系统 Trust 确认设备实际锁定后，才正常输入系统 PIN 解锁手机。返回 App 保持相同会话代次和原截止时间，无额外 App 验证。没有把熄屏宽限期当作实际锁定。

同轮负例全部通过：主动锁定后进程重开仍锁定；持久撤销后重开不能复活凭证；移除测试用户系统凭据使旧窗口失效；重新设置测试凭据后，新的真实认证能恢复，失效 alias 不会永久卡死。

清理回执 `native-round26/cleanup.json`：临时用户已精确删除，仅原 user0，原首装/CE/DE/dataDir 和安全设置保持不变。每个先前失败保留；25 的安全回收命令未终止进程，只记为驱动准备失败，不充作产品通过。

## 配套回归与界面边界

同源码已有固定时窗红绿、七档期限、前台到期、设置保存失败、AEAD 损坏/错误密钥/启动代次/时钟/到期负例，28 原生会话 + 6 文件契约、16 前端检查、2 独立 Rust 撤销策略检查通过。host JCE 证明不替代真实 Android Keystore；本轮 native26 补上真实系统认证与进程/锁屏链。

22 的 `asset-window/identity-fixed-window.log` 覆盖生产 Identity → 解锁事件 → 本地 boot → finance open → 持仓组件；同代次返回和页面重建不新增解锁调用。这一层使用合成原生/身份边界，不能冒称真实私人账号验收。主设备没有代操作资产页或财务控件。

Mac 整库先前存在 11 处未受改区域编译错误；本报告不声称 Mac 整库或全平台测试通过。

## 正式包与 OPPO

APK：`473ae270300babaf129339c3fb9941dc73ec7dc4ebdfb2e11ce07c760f491c90`；原证书 `d00718f9e34fa2f0162b5eb57c52e0d9e25a9e3756f63cc761f9f5263d28dd25`。2492 项冻结源码输入全部匹配，正式非 Debug、arm64、ZIP/ELF 16KB 和依赖闭包证明有效；本轮仅修验收驱动，没有改生产源码或重建同字节包。

OPPO PKH120 使用推送后 `pm install -r --user 0` 正式同签名保数据覆盖成功，回读哈希与候选相同。首装时间 `2026-10-21 12:54:02`，CE `2040528`、DE `2017578` 和 dataDir 前后一致。临时 APK 已删除，未启动/导航 App、未接管无障碍或操作金融控件。安装回执：`auth-window-acceptance/phone-installation.json`。

新版首次成功验证生成新的受保护时窗，此后依用户所选期限复用；旧版本仅内存中的成功状态不能伪造为新版可恢复凭据。现有设置与应用数据由覆盖安装保留。

## 22接续补验与当前界面包

核验：2026-11-02T05:42:10.198472+00:00。旧473/native26内容保留为历史。本次native-safe-reclaim-2补上观察到16(CACHED_ACTIVITY)后的AMS安全am kill正例，无force-stop退路；旧PID4310消失，新PID6255。没有真实lmkd低内存压力现场。

| 场景 | PID | 剩余毫秒 | 相对原截止时间漂移毫秒 | 结果 |
| --- | ---: | ---: | ---: | --- |
| background-return | 4310 | 86393778 | 3 | 通过 |
| system-process-reclaim-return | 6255 | 86379626 | 76 | 通过 |
| screen-lock-return | 6255 | 86361075 | 240 | 通过 |

主动锁定/持久撤销后进程重开、凭据变更使旧窗失效、新认证恢复全部通过；临时用户与forward清理，原user0锁和资料保持。实测APK `a81259308b33f7657aadf6159968a53e1ec1cddf4c1be51a7b172121b1ce83de` 与当前UI包的DEX完全相同，所有非UI源码输入相同；详见 `.runtime/watchlist-session-correction-20261102/candidate-final-padding/authentication-bytecode-parity.json`。

当前UI包 `3150e389dbaa751faec9b3802d2abc2fc8fc7a711fdd4522b703d816cfb32509` 已同签名保数据覆盖OPPO及原5600，回读相同字节；保留首装/CE/DE/dataDir，没有代操作主设备资产页。最新样式和完整分层证据见 `WATCHLIST_SESSION_BADGES_20261102.md`。私人真实owner/账号矩阵与lmkd现场未扩大声称。
