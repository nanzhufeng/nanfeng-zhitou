# V04 失败行情证据追加审阅验收

2026-09-09；MC-08/09/12 V04/13，ADR-062。单主代理，仅本机合成身份与行情协议证据。本增量完成ADR-061遗留的失败输入审阅闭环，不关闭完整V04或V00–V10。

## 实现与边界

终端逐条展示输入ID、原始SHA、解析issues、保留原文、当前参与状态和全部决定历史/原因/Human。用户说明原因，准备排除或保留预览，核对精确ID/SHA并复选确认，提交后重读终端；可取消。追加keep用于保留或撤销排除，后续再次exclude仍追加记录。

身份catalog v12增加实际使用的market_input_decisions表，原始market_intake_facts完全不修改。决定包含版本、精确input ID/SHA、owner/confirmed_by、前一决定ID、选择、原因、时点；UPDATE/DELETE/REPLACE被拒绝。只有Human且身份与金融库authority/principal一致的授权可确认，自动Actor/异用户、错误ID/SHA、旧前决定和过期预览拒绝。重复token返回原决定，不新增。

查询按known_at之前决定链中的最新项筛选参与输入；无决定默认保留。共享市场快照确认与历史重放使用同样筛选，新的决定不得回填到已知输入/快照之前；之后keep不会改变过去exclude时确认的历史快照。显示历史仍包含被排除原文和原因，排除本身不制造价格或官方值；其余报价、市场状态、覆盖与时效仍须通过。恢复审计与active事实指纹包含完整决定链。

Runtime关闭/锁定/切换身份或恢复workspace时丢弃预览。只读恢复候选可查看历史但不能准备/确认决定。没有金融写入、自动排除、真实账号/API或东方财富接入。

## 已执行定向验证

- storage：原identity_workspace_contract 6项、market_intake_contract原6项、进程合同1项通过；另新增历史快照重放/决定不可更新删除1项通过，共14项独立测试。
- 新行为覆盖：坏文件导致blocked；错SHA、自动/异用户Actor拒绝；exclude后估值240，keep后再次blocked，再exclude恢复；幂等不增；旧前决定拒绝；决定前时间截点仍blocked；原字节/SHA不变；备份恢复后全部三条决定及估值/现金/交易一致。
- native --lib 21项通过，新增错ID、过期、取消无决定、只读拒绝、重复确认与锁定清预览；现有身份/主库/恢复边界一并通过。
- TypeScript/Vite及固定Windows EXE构建通过。Bible53/53、diff check通过。context_gate仍因全局审计脚本缺失无法运行，未修改全局文件。

## 真实Windows合成闭环

对上个增量保留的坏HK行情输入，补充本地合成有效报价310与市场状态。实际UI完成取消（零决定）→明确exclude（10股估算3100HKD）→keep（再次失败/Unknown）→exclude（恢复3100），全部决定由复选确认提交并自动重读。

重启后仍为三条追加决定；备份恢复后的原生读取与只读UI显示相同3100和完整原文/决定链；只读UI不提供审阅写按钮，native写入也被拒绝。最后返回当前主库，原现金1093USD/799USD/6995HKD及交易不变。坏输入ID：`c2eeffe88cc3c60592776cb3ee9d4b16`，SHA：`5fcbcf039fb6e43cfe595ed2c8a645a3adcfd488aacc7377354ce73f6646f9af`。

首次脚本在最后只读UI断言超时：已通过恢复API断言，但脚本在workspace组件重建完成前选择了旧页面账户，页面实际显示Alice。诊断后增加等待只读workspace提示，续测通过；没有修改业务数据来消除失败，也未把超时当通过。

本地证据`.runtime/validation/market-review/`：result.json、reviewed-estimate.png、readonly-diagnostic.png、ui-run.log、resume.log、storage-test.log、replay-test.log、native-test.log、typescript-build.log、build.log。最终EXE SHA-256：`9a3b6840a07bc510e1e7cb10d7f02d114fec972dac590b919c96a4ac9b3c8a31`。测试应用/服务按自有PID关闭，所有原始证据、候选与历史目录保留。

## 尚未完成

真实供应商字段/权限、东方财富实际适配、官方账户快照、跨币总值和完整V04继续。当前选择影响精确输入，不按名称/时间模糊批量排除；不自动修复坏数据。自动化不获得Human决定权限。未正式发布或操作真实设备/投资账户。
