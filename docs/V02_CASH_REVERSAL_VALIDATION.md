# V02 身份现金冲正可见链验收

## 结果

MC-04/12/13、ADR-072，本地合成增量完成。scope/ADR已先以 cd88794 提交。新增身份人工现金冲正输入，复用 core Journal::Reverse、storage events::append 和 Ledger 预览/确认/回执；无新表或平行金融所有者。完整 V02/V00–V10 不关闭。

现有表单增加冲正选择，候选由 Journal 当前有效头及同一人工source规则生成 reversible_cash_ids；UI只消费能力列表。精确目标和理由进入预览，复选确认追加冲正，原文原记录保留。只支持本入口人工现金；期初、交易交收、外部导入及非当前目标不通过。设置功能审阅已说明入口和去留理由，无新常驻按钮。工程入口复用相同实现并有独立公共路径契约。

## 红绿证据与历史口径

- `red.log`：旧身份输入拒绝 reverse_cash，确认用户入口缺失。
- 初轮 `storage.log` 原14项通过，新测试用了业务cutoff晚于known的无效组合而失败；修正测试时点。
- `replay-red.log`：有效过去已知时点，独立预期1030却得到1005，确认cash known_seq全日志末尾污染历史。
- project_snapshot 现在只取 recorded_ms≤known 的连续前缀；剩余序列若存在≤known记录，明确拒绝无法证明的历史，不用filter.last跨过未来记录。现金事件展示与余额使用同一前缀。
- 同一毫秒是包含该毫秒全部记录的边界，不声称毫秒内先后可按时间区分；核心仍按稳定seq重放。非单调时钟若目标时点不能构成前缀则拒绝，完整可见序列仍可读。
- Core算法、事件数据版本及既有不可变事实不变。过去冻结报告不改写。

## 验证层级

- 身份公开契约 **16/16**：新增1000→1025→取消→1030→冲正1005→冲正1000，原事件保留、重复确认幂等、重复目标/错账户/失效预览拒绝、过去known的1030、重启/恢复只读；另有共享工程入口冲正契约。既有身份隔离/主库切换/导入/基金/FX/研究/估值/AI/观察/同步契约均通过。
- 历史前缀定向单元 **2/2**：recorded时间120→100时known110拒绝，known130完整1030；同毫秒100在known99空、known100全部可见；外部source的Record可读但不列入人工冲正候选。
- TypeScript、前端构建通过；Native **29/29**；固定 Windows EXE 构建通过。
- 实际 Windows **9组**：设置说明和表单入口；合成+25使1093→1118；冲正预览1093且复选门禁；取消日志不变；确认追加Reverse且原文/原ID不变；重复确认和目标拒绝；历史与重启可见；新独立恢复可读且拒写；原现金/成交及其他领域事实比较一致。检查预览和历史两张截图，未出现Reverse无fact导致的页面异常。

本次在既有 Alice 合成账户追加一条人工+25和一条冲正，原1条现金事实保持原字节，新日志共3条。原三个账户最终现金1093/799/6995、成交2/1/1不变；基金、冻结FX、研究、估值、AI、观察、A端同步操作不变。并非宣称财务日志零新增。

## 绑定与产物

- EXE：`D:/CodexBuildCache/nanfeng-zhitou-target/debug/nanfeng-zhitou.exe`
- SHA-256：`ccc3b62512177e37510ee97e48f62b5f1fcbfc3b012119f93d28f81fae21bbee`
- 492源码清单 SHA-256：`f034571a922eceeaec307948367dc41b83d6cc1e492cc92b5e9a0446ff67aa6c`
- 合成原事件 `98ec28e5e16184d775565046bb8c7568`；冲正 `08324ea54fc3eb5baf55b99fcd0c0cb8`。
- 新恢复：`C:\Users\Administrator\AppData\Local\com.nanzhufeng.zhitou.poc\identity-finance-v1\recovered\bcc205ee0074f3e906dc54efc84d2a04-fcec56f282fc31a5d9afe3f5262771f8\1dae45778d9c0091eaea1434cf1de313`。
- `.runtime/validation/identity-cash-reversal/` 保存红绿/前端/Native/构建日志、Windows result.json、两张截图和 build-source/final-binding；runtime不提交。拥有的EXE/本地服务已退出，17365/9349监听0。

## 限制与回退

未操作真实账户、真实文件、API、外部网络或Android；不支持交易撤销、期初更正、外部导入冲正或完整账本收益。本轮实际Windows未模拟系统时钟回拨，该边界由确定输入的单元契约验证。context_gate仍因全局缺少token审计脚本失败，未修改全局。

无schema迁移，但已含Reverse的资料不能直接配回旧版现金历史渲染器（其假定每条都有fact）。代码回退必须保留冲正展示兼容，或在独立只读工作区审阅变更前备份；不得删除本次已确认事件或覆盖主库伪造回退。
