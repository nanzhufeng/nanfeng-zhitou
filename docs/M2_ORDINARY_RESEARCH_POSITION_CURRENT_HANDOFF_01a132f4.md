# M2 普通研究阅读位置：源码、页面合同与当前 QA 构建

2026-10-13；writer 01a132f4-99ef-7b72-82dc-4d078304c7c8，ROOT 01a08ba0-6c5c-7be1-939c-23b22d970eac 只读协调。完整 MASTER／G01–24／M0–M5仍Active。此为一个M2连续性增量，不恢复旧G03，不替代未保存正文、私有检查点或未知提交恢复。下一正常AVD层由ROOT唯一串行续派；本writer收口后停止源码/测试/构建/设备，不自建后继。

## 选择与实现

有界检查研究、资产和恢复：ResearchPanel已有索引/正文双栏及宽窄CSS；AssetOverview已有宽屏Grid，不重造。普通研究却只在重建后手动选证券和研究，PrivateResearchResume仅服务私有检查点。现有OrdinaryResearch消费者测试在移除手动重选后真实失败：rebuild must resume the selected ordinary security，实际空值。

MC14/15/18 M2：普通资料存储/应用阅读状态拥有位置索引；Research领域拥有已保存事实。普通页沿原证券/已有研究/筛选入口，OrdinaryResearchNavigationContext按namespace供给共享ResearchPanel；useOrdinaryResearchResume仅保存version、catalog/entity、Thesis/branch和两种筛选。key为nanfeng.ordinary-research-position.v1加编码namespace，不含正文、预览token、确认、授权或私人资料。

重建先核证券目录，再从当前namespace普通原生接口research_view重读，核catalog/entity及原Thesis/branch存在，才套位置。来源筛选失效回全部来源并说明；目标缺失、格式错误保留旧索引并说明。用户已选择/筛选/编辑时迟到回包不替换；namespace变化由既有ordinary请求generation再次拒绝。存储异常不阻断正常研究读写。未保存正文、预览和确认不会恢复；不自动保存、发布、AI请求或身份授权。

变化仅OrdinaryResearchResume.ts、新增consumer连接与ResearchPanel应用、原research功能审阅说明及现有OrdinaryResearch.interaction.mjs。没有新常驻入口、弹层、私有明文迁移、数据库/金融算法/原生授权规则变化。

## 当前证据

- red：m2-ordinary-resume-red-01a132f4.log，目标行为真实失败。
- 页面消费者和边界矩阵2/2、0skip，m2-ordinary-resume-matrix-verified-01a132f4.log：正式发布一次→重建自动同证券/分支/查询→同冻结正文，未重复发布或调用身份；另一namespace、证券缺失、分支缺失、version错误、迟到恢复与存储不可用均保守。测试读取已有Native合成响应，Native边界由夹具替代；不是本轮AVD操作。
- 相邻私有检查点/发布页面10/10、0skip，m2-ordinary-resume-adjacent-serial-01a132f4.log；Node每进程2048、明确test-concurrency=1。最初并发命令虽10/10但有Vite optimizer EPERM/端口告警，不能作为最终干净回归；串行重跑理由是这些诊断。
- TS exit0，m2-ordinary-resume-ts-verified-01a132f4.log。两次TS/前置文件读取路径误用root或module位置分别记录，随后显式正确路径复核，不称误命令通过。矩阵前两红为Happy DOM storage proxy夹具覆盖/清理错误，最终覆写Window可配置localStorage边界并finally恢复；原日志保留，不冒称产品修复。
- 当前x86_64 QA普通构建complete=true／exit0／37.24秒；m3-bound-m2-ordinary-resume-01a132f4.json及log、m2-ordinary-resume-build-wrapper-01a132f4.log。三sample17.208/17.216/17.223GB≥6.5GiB，minimum14,411,333,632B，原3.5GiB/600秒门禁、Node2048/Rust8MiB/单job/固定D缓存不变，原kernel Job完整、无残留/cleanupErrors，源码与monitor依赖稳定。

新APK572,825,702B，SHA **1ccdc2d623a6d7ab74d16ef679b3dcc0b25d1f654f51f5d537486c39042a963b**；SO **10320431d39339b5a08149c37a80cf6f5ac4f0f3f66990d75ee96b1d2959321a**；实际QA签名仍Android Debug／0f89bc92cb127895e6881cda9d3c3c641e0efc0f39a9728eedf2585f8e12fdf3，正常Gradle打包并验证同签名、APK内SO精确匹配。不是正式发行或用户交付。

新hook在818项声明生产输入内，SHA ac9e3d135799d847f2aa26919787f2921855ab8602d32d3831f5491eaa77a8ae；完整声明source checkpoint位于m2-ordinary-resume-01a132f4-source-checkpoint.json，声明库存不是执行依赖图。APK无独立assets/*.js，未用明文JS搜索阴性推定失败或伪造单文件包内定位；此层证据是实际Vite/Cargo、稳定声明输入与新APK/SO，不是完整compiler graph。

## 下一必须完成的设备层

本轮未启动AVD、未安装/操作设备，无live guardian或build helper。设备仍ee9764旧包；其whole-AVD cold/8owner/4KV证据按前轮M0_COLD_DEVICE_CURRENT_HANDOFF_01a132e3.md保留，不能替代本增量正常恢复。当前新APK的正常AVD研究位置恢复与原资料保真 **NOT RUN**，本增量未整体放行，整个M2/MASTER未完成。

ROOT下次优先将本源码增量的新QA包正常同签名保数据覆盖5580，与正常Appcold任务合并证明：原namespace已有研究→选择证券/分支/筛选→退出/重建→正常重读同保存研究；旧grant/正文不进位置索引，8owner/17collections及普通/AI/config/4KV范围按原基线比较，唯一新增阅读位置键按明确scope解释。缺已有普通研究时正常GUI建立合成普通研究，不预置DB/认证或新零基线；真实来源缺失只跳真实层。

资源/AVD完整规则沿ANDROID_QA_RUNTIME_POLICY，同原userdata／4096/576／无快照／独占5580；AVD12.5GiB、App5.5GiB不同门槛。不复测旧42/56/菜单Back，必要设备只为本新业务恢复。禁止connected*AndroidTest、主设备Debug/仪器/自动安装/清数据、真实凭据/外发。当前ee旧Crash和原两个Job PARTIAL保留，新完整构建不能洗掉旧故障。

## 保留和回滚

HEAD53fa319892676a462533cde44be0b2b1c0b68fde+DIRTY/codex/v00-foundation，开始1827all WIP全保。全局规则/技能/记忆不改，无reset/clean/stash/DB回退。构建保护的旧APK在m2-ordinary-resume-01a132f4-previous.apk，保留因设备仍运行该版且收据引用；不是第二编译缓存。

结束1829all WIP（原1827加hook/本交接2项）；PROJECT_STATUS4405B，原MOBILE_FIRST除首段路由外历史bytes精确。构建818项生产输入结束再次SHA核全部精确，qemu/cargo/rustc残留0；workflow前后HARD_ERRORS none，保留既有AGENTS软警告。最后阶段原JS/CLI门禁OK／context43.38%／effective208443，m2-ordinary-resume-final-budget-01a132f4.json；security_settings_changed=false，起止模型权限回读一致。当前源码/合同/构建层收口，设备层仍待完成，此后停止写测建/设备，交ROOT唯一续派。

动态文档快照m2-ordinary-resume-before-status-01a132f4。源码回滚仅撤新增hook、消费者provider/调用、research功能审阅增量和本轮测试差异，不撤此前WIP或业务记录；不得用Git整文件还原。状态摘要按PROJECT_STATUS_STANDARD维护，原长MOBILE_FIRST历史保持字节，只更新短路由。阶段预算用原JS/CLI、真官方父状态/时钟/archivehash，不改权限/阈值；结束模型权限再核与ROOT一致。所有上述runtime证据在.runtime/android-identity-qa。
