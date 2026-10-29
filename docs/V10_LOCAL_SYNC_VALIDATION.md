# V10 第一增量：本地双物理加密副本批注同步验收

状态：本地合成工程增量已实现并验证；不是完整V10，也不关闭V00–V10。基线fa446f2，MC-03/09/12/13、D-11、ADR-070。范围见 [Scope](V10_LOCAL_SYNC_SCOPE.md)。

## 对象、端点与所有权

对象是引用精确既有研究Publication ID/SHA及冻结标题/正文的人工批注。A为当前身份的物理SQLCipher工作区，B为另一个独立ManagedVault/物理数据库；不是同库逻辑副本。两端有不同device ID、相同owner/group和只读研究锚点。B没有从入站接口改写主研究、估值、AI、观察、订单或财务事实的权限。

批注操作包含稳定ID、设备单调序号、对象ID、父版本集、时间、研究锚点和正文/删除墓碑。离线编辑读取本端已知头版本，收取另一端不会按时间自动选胜者；并发保留多个头，UI必须明确审阅全部头并复选才能生成解决版本。墓碑属于不可变操作，重复/游标重放不复活；并发旧编辑与删除形成显式冲突而非自动恢复。

A与B各自提交操作及outbox认证包；没有跨库事务承诺。配对在A成功/B未建时可按同配置续建，重复配对幂等并复用已打开的B连接。两端操作与游标分别持久化，未同步的新批注可继续留在本端，不声称任何一次审阅完成了全部双端数据同步。

## 加密、relay与提交协议

复用已锁定OpenSSL 0.10.81的AES-256-GCM；没有自制密码算法。同步组随机32字节密钥仅在受保护端点SQLCipher中保存，在进程中使用Zeroizing；UI、relay、日志不输出密钥。每个新操作生成随机12字节nonce/16字节tag，操作与固定密文一次提交，重发复用同一个持久化包。AAD绑定协议版本、owner、group、device、设备序号和操作ID，解密后再次校验字段一致及研究引用不变。

relay仅保存Envelope与传输位置；正文和研究引用内容在认证密文内。它是不可信的本地文件模拟，不联网。端点校验包认证、组/成员、设备顺序、父版本和重复操作；损坏/缺口/乱序/relay倒退不推进游标，成功入站与游标在同一事务提交。显式游标归零保留全部操作和墓碑，只做幂等重放。relay发送/读取故障不清空本地数据；实际损坏relay文件后A端仍可新增批注。

该首增量使用本地明确配对和共享组密钥，不声称完成互不信任设备的远程注册、独立设备签名、撤销/轮换、云服务器协议、增量分页或Android/跨系统安全验收。relay可见opaque身份/组/设备/序号/包长度等传输元数据；没有承诺隐匿流量元数据。外部不可信传输可拒绝服务，端点不因此放宽认证或覆盖本地内容。

## 身份、恢复与预览

catalog26追加同步配置、认证操作记录及游标；1–25不改。active/recovery纳入同步规范投影审计，未配置历史兼容。读取仅投影，不建报告缓存或修改业务事实。当前身份与设备/group绑定，异身份初始化拒绝；配置ID校验限制路径。Native最小入口先冻结命令、两端指纹和relay指纹，再由token+独立复选确认；错token/过期/状态变化/锁定失效，取消预览不写。恢复只读允许当前端批注审阅，拒绝配对、编辑、发送、拉取、游标归零及确认/取消入口，不打开另一端。

每个物理端点各自使用既有加密backup/recovery。B按钮在独立新目录恢复并显示只读投影，恢复码留在进程内，不显示同步密钥；A继续使用现有备份选择/恢复审阅。当前端备份不假称包含另一端未同步修改，恢复均不替换现有A/B。

## 验证及实际失败修复

- 核心批注1项通过：并发删除/旧编辑保留墓碑冲突、未明确解决拒绝、重复旧操作不复活。
- 身份工作区14项通过，其中新双物理vault合同覆盖离线并改与冲突合并、认证密文relay、稳定重发、墓碑/游标归零、重复/乱序/损坏/relay倒退、错误包不改指纹、真实relay路径失败仍可本地新增、异身份拒绝、两份独立备份和恢复只读。
- 存储lib10项通过，含AES-GCM正确key/错误key/认证包头与密文篡改，以及同步纯读total_changes不增；既有存储审计与恢复回归通过。
- Native29项最终通过：真实配对token/复选/错误token/取消零写、A已初始化而B未建的续建、重复配对不改数据、B本地编辑不直接出现在A、锁定清理、恢复只读且不访问B、prepare/confirm/cancel拒绝。
- 首次编译修正错误转换、方法名、模块doc位置和私有grant访问等接线问题。第一次完整Windows13组通过后，收口新增重复Pair测试复现“数据目录正在由另一个程序使用”：当前请求已持有B连接却再次打开。同一请求复用B连接修复；红测pair-repeat-red.log保留，Native29转绿，重建EXE后完整Windows13组再通过，不复用旧程序结论。
- 最终Windows14组：设置功能审阅说明；两物理vault/配对预览取消；离线独立编辑；relay无批注明文；并发冲突不覆盖；明确全头解决；墓碑/归零/重复重放；乱序/认证损坏/游标丢失/模拟网络失败零变更；发送失败本地可用；物理relay文件损坏仍可编辑；B独立备份恢复；A/B重启分别持久；A恢复只读不访问B；原现金/成交/基金/FX/研究/估值/AI/观察事实逐值不变。
- TypeScript、前端、固定EXE构建、Bible53项SHA和git diff --check通过。Native有复制测试fixture遗留的unused import/mut警告；构建MSVC链接提示；SQLCipher VirtualLock1453警告不代表系统内存锁定已通过。context_gate仍缺全局codex_thread_token_audit.py，未修改全局工具。

## 最终程序与材料

固定EXE `D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`，SHA-256 `d96d97de1a199d409a7f4b85d4650149aa119e4cdd93bc9500a7c99bc9b570e8`。

492源码清单摘要 `6843a093f8d9a4c8c6b19a52b2c54e6cc96e882d795401e61373e53bdcea850b`；最终集合/逐文件SHA与实际QA程序一致。precommit-binding记录提交前核对，final-binding记录提交、clean与CURRENT_HANDOFF SHA。

物理A：`C:\Users\Administrator\AppData\Local\com.nanzhufeng.zhitou.poc\identity-finance-v1\bcc205ee0074f3e906dc54efc84d2a04-fcec56f282fc31a5d9afe3f5262771f8\data-d6cb17d7e2f05293fc19d1bd08eb2e26.db`；物理B：`C:\Users\Administrator\AppData\Local\com.nanzhufeng.zhitou.poc\identity-finance-v1\local-sync-peers\ce13c46824337d7bb2b802bfc643aaa5\bcc205ee0074f3e906dc54efc84d2a04-fcec56f282fc31a5d9afe3f5262771f8\data-211ed8ca5434835915a9c17c01a1f5f9.db`。samefile为false，两者文件头均非明文SQLite；加密能力由既有SQLCipher开/错key合同与本轮恢复补充验证，不只依靠文件头。

本轮组 `ce13c46824337d7bb2b802bfc643aaa5`，选定批注 `bfc5b44541b8836d68e83dc0006db2de`；A有21操作，B有19操作，保留先前合成记录及A端尚未同步的独立编辑。目标批注已传播删除墓碑；不宣称所有批注完全一致。

A独立恢复 `C:\Users\Administrator\AppData\Local\com.nanzhufeng.zhitou.poc\identity-finance-v1\recovered\bcc205ee0074f3e906dc54efc84d2a04-fcec56f282fc31a5d9afe3f5262771f8\792041191371eb2d9fefc9a128866d52`；B独立恢复 `C:\Users\Administrator\AppData\Local\com.nanzhufeng.zhitou.poc\identity-finance-v1\sync-peer-recovered\e61f2fd845be76e6f275ed92465a3d4f`。原现金1093 USD/799 USD/6995 HKD、成交2/1/1；基金/FX/研究/估值/AI/观察事实保持。owned EXE与本地身份服务关闭，17365/9349监听0。

`.runtime/validation/identity-sync/`：core-test.log、identity-test.log、identity-all.log、identity-final.log、storage-lib.log、storage-final.log、native-test.log、pair-repeat-red.log、frontend-build.log、native-build.log、ui.log、ui.cjs、native.ps1、result.json、physical-vaults.json、build-source.json、precommit-binding.json、final-binding.json、bible.json、context-gate.log、conflict.png和recovered-tombstone.png。首次程序结果另存result-before-pair-fix.json/source-before-pair-fix.json。截图是最小功能审阅证据，不是完整视觉或中文表单基线验收。

## 回退与未覆盖

保留本地主/对端vault、relay、备份和独立恢复目录。代码回退先在兼容副本验证，不用旧schema覆盖已迁移主库。没有真实服务器、联网、账号迁移、跨平台、Android设备、投资执行或正式发布证据；此次只证明同一Windows主机上的两物理加密端点。完整V10放行仍需按总控补齐真实多端与云故障门禁。
