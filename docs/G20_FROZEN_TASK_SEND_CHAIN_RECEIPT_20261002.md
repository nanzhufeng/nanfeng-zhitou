# G15/G20 冻结任务发送负责链：限定合同收据

2026-10-02，MC-07/09/12/13；本聊天01a0fb62-55ba-73a2-a469-9e2536b51bbf，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac，启动及阶段SQLite只读actual均gpt-6.1-sol/medium。继承810汇总/875-uall WIP，单编码链，同checkout，无子代理/reset/clean。

**已接入新的冻结任务发送负责链，尚未形成普通用户可配置、可发送、可保存的GUI闭环；G15/G20及G01–G24均未完成。** 原有9个传输合同未重复运行。本次合同使用自己的loopback和纯内存数据库KeyRepository/ProviderKeyRepository，没有真实provider、系统凭据写入、正式资料或设备操作。

## 实现与负责点

- core ai_workflow(_types)：Configured与独立凭据引用；旧local_only拒外发，外部任务禁止raw_response落库，只有已校验候选可保存；transport_status区分未发送/可能发送未知/收到响应，legacy real_api_called不再固定false。
- storage ai_provider_workflow：确定性必要资料/Role输出模板、真实begin门禁、快照/授权/期限、Attempt先提交、固定安全结果和候选、有效token保留/费用Unknown；复用既有Review/Retry/Cost，不建第二状态机。
- storage provider_credentials：独立Windows Local命名空间和变长秘密合同；不改32字节数据库KeyRepository，无覆写/枚举/删除/fallback；真实系统写入未执行。
- Native identity_ai_send与identity_client/ledger：冻结发送预览与单次确认，锁内begin→锁外I/O→同会话/owner/attempt重新核验后安全完成，异步普通入口沿用8MiB命名线程栈。
- AiPanel：只加入条件外发预览/未勾选授权段，**仍是未收口WIP**。旧合成控制和“无网络/合成费用/实际模型未知”文案没有完整按external隔离；缺普通安全凭据保存/服务配置创建入口。下一阶段先完成这些真实客户端缺口，不能只注入外发task当产品完成。功能审阅同步明确尚缺入口。

## 实际证据

- `.runtime/g20-task-domain-red.log`：新增外部任务两个合同0/2红；第二个最初在begin即拒，未触及raw写入，不能单独当原raw漏洞证据。修正正例使用完整owner/版本配置后，增加旧任务/缺引用/错owner/零版本反例与安全候选回放。
- `.runtime/g20-task-native-contract.log`：3/4，锁定后发送预览只看next_stage仍返回Ok。此时真正begin仍拒第二attempt，没有第二HTTP；修正为复用领域begin门禁。
- `.runtime/g20-task-native-contract-final.log`：4/4、零ignored、2.87s；进一步补typed transport回执后的receipt日志4/4、2.98s。
- 最终 `.runtime/g20-task-native-contract-closed.log`：**5/5、零ignored、3.83s**；编译17.66s。含：同冻结attempt真实loopbackPOST→精确Role模板/限定资料/11+7token→费用未知暂停→本人费用核对/候选审阅→关闭重开加密库事实与报告精确一致；非法Role正文不入库但保留Reported用量；未授权/凭据版本变化零transport与零attempt；调用中确实可取得Mutex并锁定→旧回执拒存→合法Offline新lease重开同attempt未知且不能重发；未知调用安全Finished/费用Unknown/AttemptedUnknown重开精确一致。锁定合同的HTTP前后调度是注入回执，并非普通GUI/系统鼠键验收；没有注销或另一身份完整旅程证据。
- `.runtime/g20-task-domain-final.log`：新2/2+既有8/8；`.runtime/g20-task-storage-regression.log`：既有持久化5/5、0.59s。用于本次可选字段的兼容与重放回归，不扩成其他模块完成证明。
- `.runtime/g20-task-tsc.log`：Node2048 TypeScript exit0。`.runtime/g20-task-native-ordinary-final.log`：普通Rust check exit0，25.75s，22 warnings保留。最终5合同后仅给普通异步入口补同既有8MiB线程栈封装，已由本普通check核验；不能当普通GUI运行证据。

所有Rust临时jobs1/stack8388608/testthreads1均finally恢复，固定D:/CodexBuildCache/nanfeng-zhitou-target，未复制整缓存；构建前C79.98GiB/D441.61GiB可用。旧普通8AE0CAAA/资源AFF890BE仍前任构建，不含本轮源码；无新App Release、普通GUI、包、安装或外发。

## 下一唯一主要闭环

完成普通用户的服务配置/不可外传Key保存/逐职责绑定新任务→仅external发送/未知人工处理→本人候选审阅保存UI；配置仅新任务，原任务不得换endpoint/model/权限。模型职责优先AI_ROUTING_OVERRIDE，不从通用Skill目录填假ID/价格。不要重复本文5个或旧9个底层绿合同代替新入口；新用户路径真正接入后才普通Release与隔离Native。

保留：G01/G03 Windows8新身份安全写入P0未解决，A gZQYlJ/data5962与B cac4112b不动；不重跑四探针、不清910凭据/换根/改分页/明文fallback。缺真实金融/Endpoint来源只阻断来源验收，不阻断尚缺客户端代码；OS/多DPI/安装升级/生产身份/多端/长期/V10仍未放行。动态入口旧字节快照 `.runtime/g20-task-provider-doc-before`；不修改全局规则或记忆。
唯一串行后继01a0fb88-b6e6-7de2-ac09-af2d557396a8显式gpt-6.1-sol/medium创建；SQLite主线/本线程/后继actual一致，wait确认active/inProgress且开始配置与外发审阅闭环。前任停止源码/测试/构建。最终三动态入口已真正置首，历史原字节仍为.runtime/g20-task-provider-doc-before对应后缀；workflow hard_errors=[]，阶段context69.62%WARN。
