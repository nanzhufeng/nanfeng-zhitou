# G05/G07 普通 Release 最小窗口多状态与嵌套控件收据

唯一后继01a0f551-ae8a-7b30-9b2b-cdd4c0a00818已创建，显式model=gpt-6.1-sol / thinking=medium。创建后SQLite只读核原主线与后继实际相同；wait_threads确认active/inProgress且后继已开始模型/契约/G11现有能力核验。本聊天停止源码/测试/构建，仅此派发回核补记；唯一编码链与825WIP保留。

2026-10-01。MC-00/03/09/12/13；UI拥有导航与控件状态，Security拥有身份、Ledger拥有金融模型。本聊天01a0f544-cd9d-79f0-ad0a-45e058b7158e，原主线01a08ba0-6c5c-7be1-939c-23b22d970eac；SQLite只读核原主线/前继/当前实际均gpt-6.1-sol / medium。起始823WIP保留，单一编码执行者，无子代理/worktree/reset/clean。

## 用户结果和范围

旧G07_SIGNED_IN_MIN_WINDOW_NORMAL_RECEIPT_20261001.md为隔离Debug probe，不能替代普通Release。本轮仅扩展apps/identity-service/test/ordinary-candidate-native.test.mjs并新增ordinary-multistate-ui.mjs，显式NANFENG_NATIVE_MULTISTATE_UI=1。无认证/金融/布局产品源码变化，无新编译或安装。复用普通Release BD8CE31D7CC28F400C85BB996D8F8DD76638E5973A2D706F3711DD4A23AB76B3，资源6193DE99472F58B006FC38209C4594924D7360CD78EDEDD381F94FD2FF36FCF3；schema2、全部probe false、HEAD53fa319+dirty。

复用.runtime/g06-candidate-native-gZQYlJ/data / port5962，A本人73afa16fa57bc14536fa39203b377ee2现有库；normalActivation=false，受保护更新合成密码由驱动自动读回。没有新身份/新金融主密钥，未触及B初始化路径。驱动仍调用既有邀请辅助为同A生成可丢弃合成邀请，不是本轮激活或生产发送。

## 普通原生完整绿链

Node每子进程2048MiB、串行。最终1/1、0 skip，33.5717115秒；Node总33.6761571秒，外层总33.7919065秒。.runtime/g07-ordinary-multistate-native.log、g07-ordinary-multistate-native-receipt.json及.session.json。

- MoveWindow实际外窗(80,80)-(680,580)，600×500；GetClientRect584×461，WebView584×461，DPI96/DPR1，窗口响应。未修改系统DPI。
- 访客→设置正常密码登录→本人→未保存账户草稿→设置明确注销丢弃→锁定访客壳→正常本人密码重登→正常关窗停止子服务→同根同身份密码重登。访客、本人、本人草稿、锁定各遍历11模块；普通紧凑select/change导航，不冒称OS点击。
- 136次可达性边界记录：scrollIntoView后检查视口、溢出裁剪祖先、页面水平溢出。23个功能审阅选择控件逐个可达且可聚焦；未修改或保存审阅偏好。未修改隐私或报告币偏好。
- 设置email焦点→WebView Input.dispatchKeyEvent Tab到password；summary焦点→Enter字符事件正常展开/折叠密码恢复与已确认期初来源。恢复请求未填邮箱时禁用且拒绝focus，折叠后输入不可见；未请求恢复材料或重置密码。
- 正常展开原账本来源显示G03 synthetic opening source。创建未保存账户名称草稿，5个账户控件（名称/原币/期初/时点/来源）跨模块所有值精确保持并逐个聚焦；没有生成预览、确认或新增账户。
- 注销丢弃确认两按钮可达可聚焦；锁定各业务页不挂载workspace-ledger，已知离线入口禁用。本人重登不出现该未保存草稿。
- 合成原账本期初/现金1234.56及独立来源明确核对；仅snapshot.as_of_ms按读取时钟排除，其余持久账户/来源/事件、库位置与计算字段精确一致。正常重登、关窗重开模型SHA a98dddd01748fae2b0a519120569917044dcc38133fd7bfd61baad3410d830e4。

## 红轮与修正事实

四轮红灯保留，不称零红；均未修改产品代码：

1. 21.0980994秒 / 总21.3581453秒：summary Enter仅rawKeyDown没有keypress字符，details未打开。增加Chromium char事件后同检查通过。.runtime/g07-ordinary-multistate-keypress-red.log。
2. 14.3053766秒 / 总14.5785279秒：旧样本期待第二个来源p，但当前无现金事件只有一个期初p；按实际Ledger源码修正索引0。.runtime/g07-ordinary-multistate-source-index-red.log。
3. 17.5635202秒 / 总17.7527144秒：宽.ledger-form包含其他导入表单，误要求禁用控件聚焦。曾判断读取未完成，加入就绪等待。.runtime/g07-ordinary-multistate-focus-readiness-red.log。
4. 30.5537257秒 / 总30.7673156秒：就绪等待在宽选择器索引8失败，否定仅busy解释。回查WorkspacePanel保留隐藏模块和多个复用ledger-form的组件；限定含账户名称maxlength40的单个创建表单，明确仅5可见控件。保留busy就绪等待，未去掉焦点断言。.runtime/g07-ordinary-multistate-form-scope-red.log。

## 保留、回滚与限制

默认资料330项metadata摘要5526ca84f32b4fa50a95bbfb25a9b4c1693f9ac6999252507f5dfde185273f96前后不变；受保护旧Release129372/SHA4F78184B、Node2244/17365前后相同且响应。候选正常关窗停止，最终候选App残留0。合成密码/会话令牌/密钥不入收据或外部日志，不上传.runtime。

这证明普通Release所列正常控件的DOM可达、WebView焦点/键盘事件与多状态行为；没有截图、真实OS鼠标键盘、多系统DPI、全表单/全嵌套控件、长期试用、安装升级、生产身份或业务原件证据。G05/G07/G01–G24整体未放行。B仍已激活但系统CredWriteW错误8阻塞，原库仅initializing无DB；不清现有凭据、不扩分页文件、不明文fallback、不重新激活/换root。

回滚仅撤本轮驱动multistate分支、新模块和key辅助；动态入口快照.runtime/g07-multistate-before-doc-sync。保留全部原823WIP、A原模型、B现场、红绿运行证据，不能清凭据或还原数据库。当前825WIP（原823+模块1+本收据1）；全局规则/Skills/记忆未改。

下一从最新源码/收据选择不需新密钥的其他主要能力，优先检查G11正常PDF/Office原件到本人研究证据的支持边界，若已有绿收据则转更大实际缺口。不重复已绿多状态、密码恢复、撤销、G06或基金收益边角；缺真实资料/凭据暂跳不称完成。阶段变化按持续授权仅唯一显式同模型串行接续；本聊天停止源码/测试/构建，只派发回核。
 
收口workflow审计exit0 / hard_errors为空。精确按当前聊天rollout_path执行context_gate，45.68% OK；先前目录latest曾指向其他聊天，已纠正，不能用其他聊天门禁替代本线程。只读SQLite再次确认主线和当前实际sol/medium。阶段切换因本主能力限定完成，原始累计Token只作诊断。
