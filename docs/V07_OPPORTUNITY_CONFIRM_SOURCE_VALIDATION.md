# 机会观察确认的来源重放验证（2026-09-12）

对应MC-06/12/13、ADR-108。此次修复存储确认边界，不新增财务计算、页面或交易入口。

## 红灯与根因

公开 `Ledger::valuation_observation_confirm` 原先只核验预览身份／期限和既有事实审计，然后写入观察。核心只能验证来源包格式与自身关系，不能证明金额来自该身份的冻结汇总。

`.runtime/validation/opportunity-source-confirm-red.log`：修改受控预览中的现金值后确认未拒绝，定向1 failed。`.runtime/validation/opportunity-source-substitution-red.log`：把来源包替换成手填金额，确认同样未拒绝，定向1 failed。均是可重复业务断言红灯，不是编译环境错误。Native持有自己的待确认对象，只让页面提交token，本段未证明页面可修改该对象。

## 实现与验证

- 确认前绑定报告中的原观察、查询scope／ID／时点；有来源则沿原冻结前缀重放整个来源包，分类金额不采信调用者提供值。
- 现金篡改、手填替换、伪造汇总ID／指纹、单证券金额、分类总额和分类行金额均拒绝；断言观察历史仍为空。合法来源随后仍能保存及恢复。
- 预览后再录入一笔合成1×12、交易日期回填旧日期的成交，原冻结单证券／类别仍为20；保存、加密恢复只读及重启合同维持一致。
- 身份存储全回归 **39 passed, 0 failed**，日志 `.runtime/validation/opportunity-source-confirm-regression.log`。有效手填预览、幂等确认、过期／未确认拒绝仍由同一合同覆盖。
- Native全包 **44 passed, 0 failed**，日志 `.runtime/validation/opportunity-source-confirm-native.log`；TypeScript／Vite及Windows debug/no-bundle构建通过，日志 `.runtime/validation/opportunity-source-confirm-build.log`。不是正式安装／发布或本段GUI验收。

## 边界

仅隔离合成来源，未使用真实账户、行情、付费API或设备。无UI改动，本段没有新增桌面交互验收；原来源表单证据不能冒充本段新EXE的实测。全量既有来源包的读取／恢复审计和真实来源证明仍需继续核验，不将存储确认修复称为整个V07完成。
