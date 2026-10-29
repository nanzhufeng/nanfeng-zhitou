# M3当前失败指引UI：唯一x86 QA App构建与绑定限定通过

2026-10-12；ROOT01a08ba0只读、writer01a12e64。当前小绑定.runtime/android-identity-qa/m3-ui-current-x86-final-binding-01a12e64.json，SHA73b0bb6e0a0fe80b0cb15f2ac139f9b4d61cc02791a3ca8cbc6d1773514e1829。仅当前x86内部Debug QA App更新，完整MASTER/M3保持Active；没有设备/真实IBKR/正式发行或用户交付。

## 必要映射与完整保留

前继子阶段实际build0：旧m3-job-x86-app-build-01a12dc6.py的binding line16拒绝，因为历史23输入只有QA entry与runtime-contracts/Cargo.toml变更，而包装器仍限定仅EUR增量。旧wrapper/receipt/绑定不改。

ROOT授权后唯一新小wrapper m3-ui-current-x86-build-01a12e64.py复用旧main与底层m3-bound-qa-build.py；只有历史/当前映射更新，底层资源/checkpoint/Job/签名/保包检查未修改。历史23项中21项逐字hash当前一致；旧2a6 EXE、oldentry、4adf DTO、receipt及immutable binding精确保留。当前entry仅机械精确加入public fixture/NAV模块与NAV/旧EUR分支，混合原main调用/断言/提示原字节不变；当前manifest剥离NAV-only和generic fee两个QA target后hash精确等历史，deps/features不变。不删除检查或接受其它未知差异。

新增QA target各自当前完成证据ef550 NAV/2edc DTO和793b genericFee/103a DTO及其source/monitor/binary/receipt独立回核；不称它们证明全部旧case，不重跑Native。原genericFee Native26/9当前不变；旧UI仅catalog一项变更，明确为历史UI。

新wrapper首轮预检因机械替换漏保留main后的换行被字节检查拒绝；修正模板后全通过，未将它当产品红灯或实际构建重试。Cargo metadata经scripts/cargo.ps1离线exit0，所有当前target文件存在，正常nanfeng-zhitou-app bin无required-feature门槛；原Android内部QA渠道仍用既有foundation-probe，不新增feature。忽略.runtime QA entry/生成器在本机存在，不证明干净clone/CI可复现；债务仅记录。

## 唯一实际构建与真实绑定

tag month-failure-ui-job-app-01a12e64-x86-64：原Vite→Cargo→SO→Gradle渠道仅一次x86实际启动，exit0/49.04秒/complete=true/sourceStable/monitorSourcesStable。固定D:/CodexBuildCache/nanfeng-zhitou-target、offline/jobs1/Node2048/8MiB；原三采样6.5GiB启动/3.5GiB停止/600秒不变。启动GMS12650758144/12641845248/12606472192B，最低9972977664B；不是手机资格采样。

kernel-job authority，uncertain=false，excluded/residual/Win32/cleanup均空。809声明源码/595测试输入前后稳定且当前0diff，11监控输入当前0diff；checkpoint、原底层、旧wrapper、新wrapper与before/after inventory均绑定。清单不是完整compiler deps图。

当前BrokerMonthSettings源码66a6…、catalog282e…从最终组件证据精确纳入before/after真实App源清单，实际Vite/Cargo trace已核。原binder独立检查当前compiler depfile的3个实际dist输入（JS/CSS/index.html）、APK内SO流hash、ZIP范围/CRC路径、manifest及apksigner；未独立重构SO内前台字节，不读minified内容，不冒完整依赖图。

APK571908742B，SHA8d703bd28237ea1f21920d8bba63c1d82ae9c1b9a086395f7a53c897ac2d988e；SO SHA4f7993669400f6b754ee268739a24a419f435345d780fefcbfd13dfd77af668e，APK SO精确。实际manifest com.nanzhufeng.zhitou.poc.debug/version0.1.0/code1000/x86_64/debuggable；实际Android Debug cert0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3，不是正式发行签名。最大未引用ZIP间隙4096B。

旧76ef包已在.runtime/android-identity-qa/month-failure-ui-job-app-01a12e64-x86-64-previous.apk精确保留；原generated app-x86_64-debug.apk现在是新8d70，不能拿原路径再称76ef。ARM未重建，原旧ARM/x86 PARTIAL/失败/Raw/EXE收据不回写洗白。原11监控/3dist与APK/来源新小绑定互核。

## 收口与下一步

已接受用户最新Windows默认未签名规则；本轮Android内部QA范围不变，没有全局文件/签名策略变更。fullguard同sol/medium/never/disabled/d127…；原JS启动55.45% OK，构建及绑定后60.94% WARN/effective342865。只完成已开阶段，不扩case、不自建线程。workflow前置HARD_ERRORS none，AGENTS软警告保留。

状态改前快照.runtime/android-identity-qa/m3-ui-current-x86-before-doc-01a12e64；回滚仅撤本次小wrapper/binder与状态增量，原1799WIP、已绿UI、历史资产/失败、固定缓存与新收据保留。必要时原76ef只能从本轮previous路径取回，不能覆盖正在使用的资产。

App字节层已包含当前源码构建，但实际手机入口/失败提示/正常用户链、两屏/8owner/折叠、真实Query/官方原件对账、其它资产范围和正式交付仍未放行。此后停止源码/测试/构建及设备资格采样，官方terminal交ROOT独立核当前绑定后再派下一阶段；完整M3不改成完成。

最终收口：fullguard全部匹配，实际ROOT turn01a12e86、本turn01a12eaa同sol/medium/never/danger-full-access；原JS WARN62.97%/effective358545。workflow后HARD_ERRORS none，AGENTS软警告保留；809/595/11与实际3dist回读当前全0diff。1800WIP（1799原有加本交接1项）保留。停止扩大本聊天，后续唯一接续由ROOT派发，不自行新建。
