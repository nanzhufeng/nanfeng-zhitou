# V03 来源持仓与独立恢复工作区验收

2026-09-09；MC-03/04/09/12/13、ADR-059。单主代理负责实现及验收。本轮是 V03 与本地恢复增量，不关闭 V00–V10 任一完整阶段。

## 实现与边界

持仓采用独立 `ibkr-open-positions-flex-csv-v1` 来源文档与持仓集合核对报告，不改变原 cash reconciliation JSON。字段依据 [IBKR Open Positions 官方说明](https://www.ibkrguides.com/reportingreference/reportguide/open%20positionsfq.htm)，使用同结构合成 CSV，未验真实账号导出。保留账户、原币、资产类、Symbol/Conid、ReportDate、数量、成本及来源行。仅 SUMMARY 股票/ETF；LOT、错误和未映射行明确 unknown。来源日期与明确截止/固定偏移的本地日期必须一致。

用户确认账户范围、证券映射、成交或已交收数量口径；只有明确全量且解析映射完整，缺行才按零比较。来源有/本地无、本地有/来源无、未知映射分别展示。成本仅在用户确认移动平均与费税口径相同且使用成交口径时比较；否则成本 unknown。核对只追加报告，不补交易/修改持仓。Catalog v10 追加来源与核对表；旧 v1–9 SQL 和原算法不改写。

恢复以所选加密包、独立恢复码和当前已认证身份验证，完全不依赖原财务库或原密钥仓库。预览验证 identity 三元绑定、版本/完整性、所有账本投影、导入来源、现金/持仓历史的独立来源绑定；确认后发布随机新目录并打开只读工作区。可重启后列出、重新打开恢复库，查看账户、来源原始字段、冻结回执、历史现金与持仓核对。来源文件分页；持仓普通历史当前显示最近20条，恢复审计覆盖全部持仓记录。旧仅返回快照的快捷恢复按钮已从界面移除，兼容存储接口仍保留。

普通打开/Accounts/Read/返回当前账本不会隐式创建缺失主库；只有明确首次创建请求进入初始化。错误密钥、损坏或已知缺失库不得重建。恢复码不自动写盘/日志/浏览器存储，身份锁定丢弃恢复预览与工作区状态。

## 定向行为与真实 Windows 证据

- storage：identity_workspace 4、engineering_ledger 7、import_batches 7，共18项通过。扩展文件合同覆盖全量matched、部分unknown、全量缺仓difference、未映射缺行unknown、跨日报告拒绝、财务事实数不变、异身份/错码/损坏包/已有目标拒绝；原库移走、使用新的独立KeyRepository恢复，再次打开保留账本与5条核对记录。
- 持仓core解析1项通过；持仓报告自哈希合法但嵌套来源截止错配拒绝1项通过，正常查看与恢复共用 HoldingReader。原生既有16项回归和新增缺库门禁1项通过；首次显式创建、已有库打开、普通请求不新建、已知缺库及缺失密钥拒绝均有断言。
- 真实Tauri/WebView2：实际选择合成持仓CSV，AAPL数量2/成本201、0700数量10/成本3005，明确映射和完整口径后matched。
- Alice合成主库移到同级保留目录；关闭重启后实际选择备份、输入独立恢复码，错码拒绝，验证预览后确认到新只读库；读取来源字段、2条导入回执、历史matched/difference/unknown现金与持仓matched。再次重启后重新打开该恢复库，主库仍不存在，后端拒绝新增现金预览。
- 独立Node验收进程只在内存保管恢复码，没有把恢复材料写入验收文件。成功路径finally关闭原生进程并原位还原原主库。
- 最终EXE再次打开恢复库及原主库，Alice旧账户1093、新文件账户799 USD/6995 HKD及交易数2/1/1保持，原主库2个来源回执可读。

最终固定验收 EXE SHA-256：`d8a41cfe9554c734ab16d32316825ecd73af67c55bd1006d9cc2338dfd4e9f2e`。本机证据目录 `.runtime/validation/holdings-recovery/` 包含 ui.json、final.json、restored-holdings.png、storage-tests.log、native-tests.log、missing-main-test.log、core-tests.log、build-final.log、clippy.log。截图已目视核验。TS/Vite、离线Windows构建、Clippy、fmt及diff检查通过；构建仅有MSVC生成import库的linker提示。Bible53文件哈希不变。

## 发现的问题与保留事实

QA启动辅助管道持有、冷启动页面等待和读取恢复码时序曾中断脚本；已修正等待，不冒充产品成功。真实验收另发现并修复：身份响应缺目录标识、同级组件重复React key、来源回执切换归属，以及旧无ready标记主库缺失时被自动建空库。最后一项首次失败时finally拒绝覆盖原目录；新目录保留为原账户目录后缀 `.qa-created-during-recovery`，原库已还原，未删除任何保留目录。

SourceHistory 在途禁切换、请求代次和返回file_id绑定，读取失败区别于确实无回执。原生invoke不可覆写；尝试人为延迟/失败注入未生效，因此只将真实在途禁切换断言记为动态证据，不宣称人为故障注入通过。

全局context_gate仍缺codex_thread_token_audit.py，未假报通过。本次未涉及真实用户CSV/正式账号、发布或Android设备。恢复工作区目前只读，不激活替换当前主库；下一完整闭环应按总控推进恢复库经明确审阅后的正式切换/回退，以及更完整的券商持仓/公司行为与对账覆盖，生产身份和跨端范围仍保留。
