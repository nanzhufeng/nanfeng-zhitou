# Android Google账号原生接入

日期：2026-10-22。对应MC-09身份/加密边界及MC-13变更控制。负责人：本次主代理。

用户明确要求参考本人南枫记，通过手机系统Google账号选择器登录南枫云，替换手动输入邮箱信息；另明确资产后台保留10分钟，修改后不安装。Android登录入口据此改用Google，Windows旧身份入口和既有离线加密资料保留。没有修改云端注册、邀请、共享或RLS策略；不能推断已放开公网注册。

参考用户私有仓库[Nanfengji-Android](https://github.com/nanzhufeng/Nanfengji-Android/tree/736e2b67f2ca5830c043d197a221e6c66880b6eb)，具体为AndroidGoogleSignInClient、SupabaseNanfengCloudGateway、NanfengCloudCredentialStore与NanfengCloudSettingsScreen。原始读取文件与哈希版本标识在.runtime/nanfengji-google-reference。未复制其他App的签名、配置或业务数据。

实现链路：Credential Manager显式选账号；每次32随机字节nonce，SHA-256值交给Google，原始nonce与ID token仅在原生内存中交给Supabase；随后GET /auth/v1/user验证用户及Google身份，不把邮箱文本作为登录成功依据。nonce做法与[Supabase官方文档](https://supabase.com/docs/guides/auth/social-login/auth-google?platform=android)一致。

原生凭据以Android Keystore AES-GCM加密，AAD绑定本机不透明会话引用，文件位于noBackupFilesDir。禁止任意跳转、限制响应大小、敏感材料不输出日志、不进入WebView。刷新后再次核对同一服务端用户；退出本机撤销即使网络失败也执行，清除Credential Manager状态；资料保留。Google ID token和可选provider token不持久化。服务端公开配置可通过App专属环境变量或用户Gradle属性提供，不接受service-role/secret key，不在产品界面让用户填写。

本地owner由独立服务authority哈希和Supabase用户UUID构成，不与旧邮箱身份或南枫记资料库合并。现有SQLCipher授权adapter字符串仅为已有本机格式兼容，真正认证来源由原生验证及会话引用确定；界面google_account标志由Rust缓存凭据来源生成，不能由用户名或设备名称冒充。账户选择取消、服务端返回另一个用户均保留原身份；成功后旧owner本机授权关闭。

公开构建参数：NANFENG_ZHITOU_SUPABASE_URL、NANFENG_ZHITOU_SUPABASE_PUBLISHABLE_KEY、NANFENG_ZHITOU_GOOGLE_WEB_CLIENT_ID；备用为~/.gradle/gradle.properties的nanfengZhitouCloud.同名后缀。需要在已核对的Google Cloud项目为com.nanzhufeng.zhitou.poc及本App正式SHA-1创建/核对Android客户端，Web客户端与Supabase Google provider对应。当前这些配置尚未落实，不把编译通过称为真实登录打通。

新增直接依赖：androidx.credentials:credentials:1.5.0和credentials-play-services-auth:1.5.0（POM声明Apache-2.0），com.google.android.libraries.identity.googleid:googleid:1.1.1（POM声明Android Software Development Kit License）。完整依赖/许可证发行基线尚未刷新为可发布状态；本轮不发布。

验证范围：10分钟边界、前台继续、锁屏失效19项宿主JVM契约；Google取消与服务端身份隔离2项Rust宿主契约；Android登录入口1项前端交互；TypeScript；真实依赖的Android ARM64 Debug Kotlin编译。Android Rust目标检查被缓存门禁Permission denied阻断。未完成真实Google授权、刷新/撤销线上验证、正式APK构建和手机效果；没有设备安装或金融资料云同步。
