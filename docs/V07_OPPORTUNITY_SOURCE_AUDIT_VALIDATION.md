# 历史机会来源重放审计（2026-09-12）

对应MC-06/09/12/13、ADR-109。唯一来源重放函数由确认、身份估值历史审计和备份／恢复门禁复用；无新UI或财务算法。

## 红绿证据

身份工作区的独立临时加密库中，保留不可变触发器并直接插入一条模拟旧写入器的观察：编码、元数据和重新计算的内容哈希均有效，但原来源现金被写成981。不是随机损坏或哈希不匹配测试。

- `.runtime/validation/opportunity-source-audit-red.log`：读取错误地接受，定向1 failed。
- 首次修复后读取已拒绝，`opportunity-source-audit-green.log` 实际仍是1 failed，暴露备份入口未接同一审计；该文件名不代表绿灯。
- 最终 `.runtime/validation/opportunity-source-audit-regression.log`：**39 passed, 0 failed**。读取拒绝、备份拒绝；在已经合法恢复的独立工作区中加入同类合成记录后，恢复重开拒绝。此前合法来源、迟到旧日期成交不污染原20的来源、完整事实及价格比较的恢复回读仍通过。
- Native全包 **44 passed, 0 failed**，`opportunity-source-audit-native.log`。TypeScript／Vite及Windows debug/no-bundle构建通过，`opportunity-source-audit-build.log`。不等于新GUI流程、正式安装或发布验收。

## 实现与边界

`valuation::audit_facts` 返回已格式校验的来源观察供身份层重放，原canonical字节不变。`identity_valuation::audit` 在事实读取结束后验证独立财务来源，使用历史前缀，不用今日组合替代。财务备份在创建包前检查；旧恢复入口在发布恢复目标前检查；身份恢复导入／重开沿既有共同域审计检查。

没有删除、重写真实数据或自动补金额。故意不一致数据只存在Rust测试的临时目录。尚未单独制造并导入一份重新加密的坏来源包：导入路径调用同一审计已有代码证据，不能当作该负向流程实测。真实来源真实性及总控完整门禁未完成。

## 来源时间追加合同（ADR-110）

`opportunity-source-time-red.log`实测：汇总created_ms=83，但recorded_ms=82的观察仍可预览，1 failed。修复为来源内部生成时点≤观察记录时点，83=83边界允许；observed_ms=80不因此被改成83。定向合同也篡改预览recorded_ms至82后同步报告中的观察，确认仍明确因“尚未形成”拒绝，不能靠报告一致性绕过来源时间检查。历史来源审计复用同一检查；没有单独制造时点错误的加密导入包。

`opportunity-source-time-regression.log`：存储 **39 passed, 0 failed**，包括合法追溯、迟到成交、篡改来源及恢复拒绝回归。`opportunity-source-time-native.log`为本轮Native **44 passed, 0 failed**；`opportunity-source-time-build.log`为当前TypeScript／Vite及Windows debug/no-bundle构建通过。无新GUI验收或发布。
