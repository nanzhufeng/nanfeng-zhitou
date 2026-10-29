# G10 版本化净资产冻结：存储与 Native/DOM 检查点

2026-10-03；线程01a10246-fe6b-74a2-9139-c4b473bc19ee；MC-00/04/12/13；[ADR](ADR_G10_VERSIONED_NET_WORTH_FREEZE_20261003.md)。完整G01–G24与本主闭环均未全完成，普通Release及最终变更面回归交后继继续。

Frozen新增可选net_worth，None省略保持旧完整序列化bytes；financial_summary.sql/schema/migration未改。book-net-worth-prefix-v1保存原币本金/应计利息、FX精确IDs、资产绑定、业务/知识时间、全库负债/历史事件rowid前缀与canonical摘要。摘要不是可信锚。core投影/FX计算复用原实现；reporting_net_worth旧接口字节形状不变，新net_worth_preview在同一个Deferred读事务捕获资产和负债；freeze_net_worth在一个Immediate事务内重新计算完整两域来源、核对资产与负债审阅指纹并插入。旧freeze_summary仍资产-only兼容。summary_by_id全表审计后读取。

liabilities::sources先解码当前全库、检查canonical原bytes与全局owner/账户币种、完整历史链，再选保存rowid前缀并核canonical摘要。尾部recorded_ms不得早于冻结created_ms，同毫秒新增允许但不进入旧前缀。summary audit在读快照检查资产重放及可选净资产版本/前缀/完整payload。独立全库自洽替换仍可重写同库摘要，可信锚缺口不关闭。

最终公开存储`.runtime/g10-frozen-net-worth-storage-final.log` Release2/2、零ignored、exit0/0.82秒：USD1000*.9→EUR900，(100+10)*.9→99，净801；同毫秒追加USD5利息时资产指纹不变、负债身份变化/净796.5，旧预览拒冻结；冲销后当前净801，旧冻结ById/完整bytes及legacy资产bytes不变；正常与认证readonly恢复重开。readonly恢复先获取当时有效current_q预览，匹配指纹调用冻结明确拒“恢复工作区只读”，前后完整history bytes不变。Unknown负债/FX专项冻结与重开保持None，不冒零。最初公开1/1/0.54秒成功，但其readonly断言用stale指纹，最终已加强，不能用初次单独证明该门禁。

全局前缀`.runtime/g10-frozen-net-worth-prefix-final.log` Release2/2、零ignored、exit0/0.01秒：当前尾部损坏、foreign、早于floor尾部拒绝；正文/自身SHA全自洽改变可通过当前解码但不匹配保存prefix拒重放。初次1/2 exit101是foreign夹具没有对应foreign账户，被外键提前拒绝；补合法foreign账户后验证领域拒绝，初次日志保留。最后加入严格原canonical bytes检查，后继须针对最终生产变更面重跑Native专项，不把之前Native当最终源码完整证明。

Native Request::SummaryFreeze新增可选expected_net_worth，旧缺字段仍资产-only；SummaryRead返回同快照net_worth与summary_net_worth_preview。真实JSON专项`.runtime/g10-frozen-net-worth-native-initial.log` Release1/1、零ignored、exit0/0.36秒：未明确确认拒绝，确认保存801/900/99与preview相同payload，锁定拒history、正常离线重开完整history bytes和现金1000一致。合成Keys/Runtime，不冒Windows新Key或本人GUI；该日志生成后负债canonical严格检查增加，最终Native回归仍待。

前端沿原冻结按钮提交额外净资产指纹，缺同源预览拒绝；独立历史区仅读保存payload，旧记录明确“没有冻结净资产”，不重算。功能审阅新增portfolio_net_worth_freeze行，无新常驻按钮。`.runtime/g10-frozen-net-worth-frontend-initial.log`实际NativeDTO 1/1、零skip、exit0/61.19ms业务/3128.5367ms总，断言真实提交指纹与保存801/900/99及FX来源；TypeScript Node2048 exit0。首次Node日志路径误写../../../，重定向失败且Node未执行；修../../后上述真实结果，不冒产品red。workflow第一次无--json的文本存.json保留，最终--json另文件。DOM不是OS输入、截图或DPI证据。

阶段58.77%停止产品操作后仅静态交接。25protected/330正式零差；新三入口983093/153346/155932bytes完整suffix与旧各代必须保留。`.runtime/g10-frozen-net-worth-audit.py`绑定20文件与suffix；旧21SHA/31SHA/core25中financial_summary/ledger/identity/UI/catalog/net_worth contract等有本次有意变化，不重capture旧收据，旧日志/核心算法/其他历史文件须仍零差。前任1366041F/resourcesE63BE639/767inputs是此前普通EXE，本次未新构建，不能冒当前新源码。

下一步：ready后动态自身模型门禁、新20SHA/suffix/protection；检查现WIP，先最终Native、旧跨币/直接FX/summary冻结及必要冻结/恢复相邻Release（单jobs/固定D/stack8388608/testthreads1），补负债历史事件损坏和canonical原bytes负向等真实未测面，避免无预算扩张；更新实际NativeDTO frontend验证。然后唯一app.ps1 -Mode release新普通构建、inputs前后零差和新隔离窗口/隐藏helper/finally listener0；保留日志失败与旧bytes。继续全24行，不重跑31配置5480.31秒/已闭合XIRR或G15 HTTP/G21有限重试。readonly/可信锚/独立未到账/真实许可准确率/本人金融GUI/发行receipt/新KeyP0/签名发布等边界保持；禁provider外发、正式数据凭据系统干预、所有connectedAndroidTest，手工apply_patch、唯一串行全WIP保留。
