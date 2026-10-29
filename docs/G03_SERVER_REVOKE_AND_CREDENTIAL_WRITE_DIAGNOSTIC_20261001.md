# G01/G03 服务端撤销正常 GUI 收据与不同身份阻断

唯一后继01a0f544-cd9d-79f0-ad0a-45e058b7158e已创建，派发明确model=gpt-6.1-sol / thinking=medium；创建后SQLite只读回核后继与原主线实际均相同。wait_threads确认active/inProgress并已开始模型/规则/最新收据核验。当前聊天已停止源码/测试/构建，仅此交接回核补记。最终823WIP，workflow审计前后HARD_ERRORS none；AGENTS长度软警告保留，无全局规则变更。阶段门禁55.45% OK；阶段变化触发唯一串行接续，不以原始累计Token计有效预算。

2026-10-01；MC-00/03/09/12/13。Security 拥有身份授权，Ledger 拥有金融模型。当前聊天01a0f537-19c5-75f3-966a-cc9e52ff32cc，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac；启动及收口SQLite只读核双方实际gpt-6.1-sol / medium。起始822项WIP保留，单一执行者，无子代理/worktree/reset/clean。

## 服务端撤销：限定完成

只扩展apps/identity-service/test/ordinary-candidate-native.test.mjs的显式NANFENG_NATIVE_SERVER_REVOKE_JOURNEY。没有修改认证、金融或存储源码，无新编译。复用schema2普通Release SHA BD8CE31D7CC28F400C85BB996D8F8DD76638E5973A2D706F3711DD4A23AB76B3，资源6193DE99472F58B006FC38209C4594924D7360CD78EDEDD381F94FD2FF36FCF3；实际构建HEAD53fa319892676a462533cde44be0b2b1c0b68fde+dirty，全部probe false。

普通原生1/1、0 skip，19.1738082秒 / 总19.2579894秒；.runtime/g03-server-revoke-native.log、g03-server-revoke-native-receipt.json与.session.json。

正常GUI原本人登录读取→填写未保存账户草稿→设置→同一服务独立正常公开/login取得不同device_id并/session 200→公开/revoke撤销GUI当前设备→GUI检查在线会话→完整访客壳、私人组件卸载、Native profile=null/access_id为空/finance=null→该本人离线入口禁用→旧财务grant明确IDENTITY_MISMATCH且无finance→正常密码重登新grant→同本人原金融模型精确复读、未保存草稿不再呈现→独立会话正常/logout→正常关窗并停止子服务→同根同身份重登原模型精确相同。

独立撤销端是正常公开API会话，不是第二台GUI设备或生产远端。此结果证明已收到撤销的本机正常GUI锁定与恢复，不证明所有未联网设备的离线授权即时撤销。草稿覆盖限本次未保存账户名称/来源，不能泛化全业务草稿。

复用.runtime/g06-candidate-native-gZQYlJ/data / port5962，normalActivation=false、syntheticExistingIdentityReused=true；本人73afa16fa57bc14536fa39203b377ee2。驱动实际成功读取前轮保护目录g03-synthetic-password.txt中的更新合成密码，没有旧密码硬编码重登。独立常数期初/现金1234.56、来源G03 synthetic opening source。仅snapshot.as_of_ms按读取时钟排除并检查安全整数，其余持久账户/来源/事件、库位置和计算字段精确一致；模型SHA a98dddd01748fae2b0a519120569917044dcc38133fd7bfd61baad3410d830e4。

实际窗口“南枫智投 · 普通候选”响应、11模块、独立WebView/Node、正常关闭停止通过。默认资料330项metadata摘要5526ca84f32b4fa50a95bbfb25a9b4c1693f9ac6999252507f5dfde185273f96及受保护Release129372/SHA4F78184B/Node2244/port17365，与前轮密码恢复收据完全相同；无候选残留。无新包/安装/截图/生产身份/生产邮件/真实七日过期。

## 不同身份：未通过，保留现场

同驱动新增显式NANFENG_NATIVE_SWITCH_JOURNEY，计划正常A→B→A及旧grant/草稿/账本位置隔离；该整条链尚未通过，不放行G01/G03。语法检查通过。唯一实际轮1 fail、0 skip，24.5364893秒 / 总24.6182427秒，.runtime/g03-identity-switch-native.log。

实际已走A原密码fixture登录、读取、账户未保存草稿、跨模块保持、本人明确注销并丢弃、旧grant拒绝；随后CLI正常发邀请→GUI激活B成功。B正常登录等待进入私人工作区时出现“系统凭据存储不可用”；立即停止该路径，未再登录B、未新建第三身份、未清凭据、未重建root或编辑数据库。

B本人cac4112bb5840072d870c21000b1a826。保护目录identity-service-v1/g03-second-synthetic-identity.json只保存邮箱/用户名已激活标记，防止后继重新激活。B的identity-client-v1/private/6bf622659f49ba18cf60ac725122ff6f-cac4112bb5840072d870c21000b1a826只有.lease与initializing.json，未生成数据库/initialized.json；A原库仍存在。失败结构收据.runtime/g03-identity-switch-native-failure-receipt.json，无密码/token/密钥内容。

后半B建账、读模型、B草稿、B注销、返回A的隔离断言没有执行；不能以驱动源码存在冒称验收完成。

## Windows 凭据写入诊断

不修改产品凭据适配器，不读取凭据blob。cmdkey只提取计数，本应用命名空间910条；VaultSvc运行。临时原生探针.runtime/g03-credential-error-probe.ps1直接以与产品相同Generic/Local持久化及应用命名空间尝试创建32字节随机凭据，CredWriteW返回false/GetLastError=8；未创建条目，cleanupSuccess=null表示无需删除。成功分支由finally仅删除探针本身唯一目标并清零内存。结构结果.runtime/g03-credential-error-probe.json。

Microsoft错误码定义：8为ERROR_NOT_ENOUGH_MEMORY，资源不足；见[官方错误码](https://learn.microsoft.com/en-us/windows/win32/debug/system-error-codes--0-499-)及[CredWriteW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew)。当时可用物理内存39461128KiB/总66823724KiB，可用虚拟内存16872508KiB。已确认独立Windows凭据写入也失败，不是仅GUI等待或Better Auth密码错误；凭据集合容量/系统内部资源是待验证判断，910条不是经证实的容量上限。前轮未定位的问题现在取得底层错误码，但最终根因仍未证明。

不得靠增加分页文件、清理现有凭据或改用明文密钥绕过。只有将来明确授权且完成精确归属与可恢复审计后，才能评估旧合成凭据回收；本轮没有授权此类清理。相同B可由ManagedVault已有初始化记录恢复，不能换身份/换root避开。

## 回滚、后续与未验证

仅撤本轮驱动两个模式及从.runtime/g03-server-revoke-before-doc-sync恢复动态入口；保留原822WIP、已激活B及未初始化库、A原库和全部红绿证据，不清凭据或还原数据库。全局规则/技能/记忆不改。

G01/G03/G01–G24整体未放行。不同身份及需新密钥的路径暂跳，生产资料/凭据缺失也暂跳，不停等、不称完成。下一从当前源码与收据选择不需要新密钥的主要缺口，优先G05/G07普通Release访客/本人/锁定状态与嵌套控件的实际可达、焦点/禁用及布局验收；旧G07已登录最小窗口是隔离Debug probe路径，不替代当前普通Release。不重复密码恢复、服务撤销、G06、基金收益边角或已绿G04链。阶段结束按持续授权唯一显式同模型串行接续，本聊天停止源码/测试/构建，仅派发回核。
