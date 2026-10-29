# M3 券商凭据与持久引用所有权

对应MC-14.6–14.9/MC-16/MC-18；完整M3手动单月目标与MASTER范围不变。

独立`broker_credentials::BrokerSecretStore`拥有get/set/delete/exists，复用现有密钥平台而非AI设置或DatabaseKey。引用仅owner/id/version，固定语义`ibkr.flex.token`；Windows独立Local Credential Manager目标，Android独立noBackup加密包/Keystore alias及NFBK0001/AAD。旧AI和资料库密钥命名空间、原NFPK包字节格式保留。Secret不可序列化、Debug脱敏；请求SecretInput只反序列化并零化，不Debug/Serialize。

现有PrivateWorkspace SQLCipher追加迁移8，仅保存引用和Pending/Stored/Deleting/Deleted及CAS修订，不含Token或Token摘要，不另建资料库。平台写入/删除前持久记录，未知结果按同一引用重读/本人明确重试；已退役引用不可重新保存。同引用重试只在实际秘密完全相同后确认，不覆盖版本；不可用和损坏不得变成Missing。Stored仅指密钥保存，不是连接验证、当前采用或配置完成。新候选通过实际连接验证之前不可替换旧采用权威；本轮尚无Active选择/连接验证/在途Broker任务。

Windows/Android独立原生命令在现有身份授权入口及Android前后台lease/epoch门禁内运行，拒绝错误access、锁定及只读恢复源；不检查AI开启，不向JS提供Token读取。实际HTTP使用秘密时必须由新BrokerSecretStore.get取得，禁止回退旧ProviderKeyRepository/AI命名空间；旧HTTP元数据暂仍ProviderCredentialRef，后续统一类型或严格转换时重核受改合同。

头像设置内低频Token入口仅在可写已解锁原库出现，沿原FinanceQueue串行及草稿门禁；密钥动作需明确勾选，提交前清输入，未知保存/删除撤销确认、保同一引用、只读完整列表及存在状态核对。完整列表缺本次引用只清待核对定位，不声称保存/删除，不自动重提。切身份/lease/source重建丢弃迟到回包；授权失效重读boot，不保留旧授权画面。功能审阅说明去留及当前边界，无新导航或常驻按键。

证据：`m3-secret-native-red.json`真实NotImplemented red；`m3-secret-native-green.json`初始存储合同green；当前`m3-secret-bridge-integrated.json`实际Runtime授权/AI OFF/SQLCipher重开/未知平台结果/同引用幂等/退役；`m3-token-bound-validation.json`当前存储2＋UI5/types/aarch64 CheckOnly/输入稳定，并逐输入复用Native桥。系统凭据后端在合同中为隔离内存fixture，SQLCipher为实际临时库；不称真实进程、Windows Credential Manager或Android Keystore行为通过。Android Kotlin未编译/手机未验，只读恢复拒绝本轮未做真实恢复场景。旧包未含本轮修改。

Query/账户配置、Active切换、原生与Android官方运输、持久Reference/cancel、私有不可变XML/CSV/PDF/quarantine和月份metadata、完整数字Schema/稳定ID/原候选确认、月档案/官方PDF/首次对账仍沿完整M3继续。禁止接旧SyntheticTradeTemplate为真实IBKR确认链；缺真实材料只标真实源层待验。回滚仅本次源码/UI/迁移入口，保既有WIP、所有系统凭据/旧版本/私有数据，不能清资料库或批量删alias。

## 同一M3单月引用与原件归档延伸（2026-10-08）

`broker_months`加入原金融Ledger迁移65，不另建用户资料库。请求、Reference、未知结果及Raw对象全部在原SQLCipher库；不存Token或Token摘要。Ledger提供原owner，写入口要求原私人金融source且拒绝只读恢复。HTTP元数据已统一`BrokerCredentialRef`，秘密只经独立`BrokerSecretStore.get`获得；旧AI凭据类型与命名空间不再是本模块的读取路径。

Send前先持久Requesting，Reference必须在Get前持久；Get未知结果保Reference，显式续取只Get。Send未知不自动重发，已有原件不再运输；认证等已知失败单独保存安全枚举，不用未知状态掩盖。取消和来源/凭据变更仍必须由Native真实scope/lease/cancel门禁检查，SDK的`MonthJournal`是短锁回调端口，不允许活Runtime借用跨HTTP或退避；当前数据库适配仅证明仓储/脚本运输，实际Native短锁适配尚未接线。

Raw按owner/账户/月/内容Hash去重，内容改变追加不可变v2/v3，原bytes/hash保留；错账户/月/格式进入隔离，CSV在分类能力未接通时保原bytes为unclassified，不伪装XML/CSV扩展名。完整数值Schema、标准对象、稳定ID、候选与确认尚未实现，`complete_numeric_schema_verified=false`、parser_version为空，Downloaded不是COMPLETED/已记账/连接配置完成。迁移在原库内也不等于全备份/恢复证明；只以本轮原Ledger合同结果为证。

本轮定向Kotlin源码编译已通过（未构建APK/未运行OS密钥）。Gradle/JDK WEPoll Unix-domain默认临时位置失败，独立Selector探针仅改子进程`jdk.net.unixdomain.tmpdir=D:/CodexBuildCache`后通过；再沿既有ASCII构建盘符入口完成编译并自动回收盘符。无全局TEMP、防火墙、JDK或安全设置变化，不把环境错误当Kotlin业务red或平台审批。完整单月手机入口与真实Provider仍待同一M3后续接通。
