# AI 服务与模型接通 — 2026-10-26

本轮授权：Windows 与 Android 都接通；API 设置参考 GitHub 最新南枫 AI。保留 MC-17 的投资模型职责与任务冻结规则。

## 实际界面

参考已在线核对的 `nanzhufeng/Nanfeng-AI` 默认分支提交 `dd3c8e89921feee8be5bc0185bf3174e6fed4bae`：`ModelSettingsProviderBrowser.kt`、`ModelSettingsUi.kt`、`desktop/src/android-settings-shell.mjs`、`chat-shell.css`。

第一版自行加入六格职责导航并把模型列表压成单项，被本人指出简陋、偏离参考。已删除该结构，按原版重排为连续模型列表、线路配置、带 Key 图标的输入框与同排测试/保存；复用品牌原图，桌面模型区宽度上限 880、列表高度 376、模型行 60、平台行 48、列表圆角 20。辅助文字按智投可读性保留较大字号。权限开关与模型/平台数量按智投实际能力，不宣称整页与南枫 AI 像素完全相同。

设置入口仍为设置 → AI服务与模型。OpenRouter 有六个职责模型，DeepSeek 为资料处理/初步分析，自定义兼容服务保留已有精确地址、模型与凭据引用。一次保存同时完成安全凭据与当前职责绑定；同平台其他职责可复用本机引用。保存后分析任务立即重新读取配置，已有任务保持冻结。取消、账号切换、AI 关闭和不完整保存回执分别处理；未知保存结果必须显式重读。

API ID/端点核对：OpenRouter 官方模型页及 Chat Completions 文档、DeepSeek 官方 Chat Completions 文档。目录可选不代表账号有权限或当前服务可用，须通过用户主动确认的连接测试。

## 本轮复查修复

本人要求复查遗漏后，以完整Native返回结构重现并修复以下问题。最重要的一项是前端展开Stage时带入 `may_produce_investment_conclusion`，而Native Service声明 `deny_unknown_fields`，实际保存会被拒绝；此前简化fixture没有覆盖这层合同。本轮改为明确只提交role/display_model/provider/credential，浏览器fixture也改为完整Stage并严格检查保存字段。

其余修复：重开页面后的同平台凭据复用（含初始选中模型）、点选/同平台切换模型保留正在输入的Key、不同endpoint继续隔离；连接测试期间锁定模型/Key/保存，且不改变测试自身的配置指纹；Android只读恢复工作区在触及安全存储前拒绝密钥创建；当前平台显示“已配置/待保存/待配置”按实际草稿匹配。

上述问题均保留红灯与绿灯证据：`.runtime/ai-service/audit/`、`audit-red.log`。本轮交互30项、完整Native DTO的实际入口8场景、原生专项2项全部通过；未把前轮73项原生证据称为本轮全集重跑。两端修复版已重建；后续按用户“覆盖安装”授权完成正式包手机更新，未调用真实付费服务。

## 两端链路

Windows 沿用原有凭据仓库、任务写者与 HTTP 传输。Android 新增移动会话中的 AI 预览/确认/取消与外发 begin/finish，以及连接测试 begin/finish。网络请求在会话锁外执行；发出前持久化尝试，返回后重新核对身份、资产授权与偏好版本。结果未知保留原尝试，不自动重试。

Android 使用 Native HTTP 插件与现有 Keystore：仅传递凭据槽位，Kotlin 自行读取密钥。关闭重定向、自动重试、Cookie、缓存与认证回退；30 秒总超时、1 MiB 响应上限。与 Windows 共用请求合同及严格输出解析。真实密钥、原始请求/响应不进入调用记录或业务备份。

原有可执行 AI 任务流已在此设置页提供入口，读取已有正式估值和证据，按当前配置创建冻结任务，外发另行确认；结果仍为候选。普通未登录研究的 AI 生成不在本轮新增范围。

## 验证与交付边界

- 前端交互 30 项通过；实际 Identity/设置入口 8 个场景通过（320/413/814/1366，AI 开/关、草稿、保存异常、键盘、布局、实际权限开关保存与其他功能选择保持）。收据 `.runtime/ai-service/audit/green.log`、`browser.json`。
- 前轮原生定向回归 73 项通过，本轮复查原生专项 2 项通过：Windows provider 15、HTTP 11、移动身份 47，后者包含连接测试与完整来源→估值→冻结任务→外发结果未知链。Rust 测试按生产工作线程的 8 MiB 栈串行运行；默认测试栈曾溢出，未用扩大 Node 堆或系统分页文件处理。一个旧反向测试仍将已实现的通知停止视为不支持，已改用确实未接通的 `SyncView` 保留拒绝门禁。
- Windows 类型/前端构建、原生 check 与普通 Release 通过；当前 EXE SHA-256 `5E1C0B6506F01738444F8033A43A1F05972D42B5B2BD30FC42406F9DA73106E2`，`NotSigned`。旧 BAT 已改为核对当前构建收据和运行资源后启动本版，`-PlanOnly` 已核验；本轮未启动用户的真实 Windows 会话。收据 `.runtime/ai-service/windows-verification.json`。
- Android ARM64 Release 已构建并沿固定正式身份验签：`artifacts/android/南枫智投-Android-arm64-v8a-cedc0a11e273.apk`。证书 `d00718f9e34fa2f0162b5eb57c52e0d9e25a9e3756f63cc761f9f5263d28dd25`，不可调试、无 Probe、16 KiB 对齐。当前前端 bundle/品牌资源已嵌入，Native 与编译产物匹配，HTTP 插件及参数类型在 Release 中保留。收据 `.runtime/ai-service/package-verification.json`。
- 2026-10-26 14:12 已保数据覆盖 OPPO Find N5（PKH120，用户0）。安装前实际提取手机APK核对正式证书，推送临时APK后 `pm install -r --user 0` 返回 Success 并清理临时包；安装后提取APK哈希与交付包一致，正式证书相同，appId/数据目录/首次安装时间/ceDataInode不变，MainActivity已打开。收据 `.runtime/ai-service/install/installation-verification.json`。
- 未操作真实金融记录、未进行真实付费 Provider 调用；浏览器不代表真机视觉和 Native 网络实测。Windows 默认 `NotSigned`，正式 APK 的签名不替代真实服务验收。

复用固定 D 盘缓存；保留无关 WIP，未提交、推送或发布。

## 登录保持与资产入口修复（用户再次明确后的当前交付）

邮箱账号保持登录，账号状态与系统资产解锁分开；页面切换、后台恢复和正式覆盖更新不能触发退出或换到访客。只有资产授权失效时卸载私人读取器、清掉旧访问grant，继续保留账号显示及同一普通资料分区。

已复现两个原生红灯：进程恢复后同一账号的旧访问请求导致当前会话被lock；临时网络失败被当作身份退出。实际Identity浏览器红灯复现已记住账号在资产页显示“登录后查看资产”。修复后：旧请求仍被拒绝，响应无新grant，当前原生账号保持；临时网络失败沿已有本地授权进入offline；Android把资产读取失败呈现为当前账号原页面的恢复入口，boot恢复先撤销旧读取队列，拒绝回执及IPC拒绝都不跳访客设置。

原生50过；实际Identity内外屏4场景过；类型／正式ARM64构建、原生及当前bundle字节核对、正式证书和16KiB对齐通过。旧Identity交互套件33失败涉及旧DOM环境及首页头像入口，未宣称全量绿灯，临时兼容尝试已撤回。证据 `.runtime/ai-service/session/summary.json` 及同目录日志。

正式修复包 `artifacts/android/南枫智投-Android-arm64-v8a-a1e7e87ca827.apk` 已保数据覆盖当前OPPO：安装前后同正式证书，安装后哈希相同，appId／目录／首次安装时间／ceDataInode不变。收据 `.runtime/ai-service/session/install/installation-verification.json`。未退出账号、清数据、读写金融记录或调用真实模型API；用户随后在真机确认“进入资产，没有再要求登录”；当前入口通过不扩大为真实账号长期后台／重启均已实测。本轮没有重建Windows正式包，当前共享源码入口仍为 `启动当前源码界面.bat`。
