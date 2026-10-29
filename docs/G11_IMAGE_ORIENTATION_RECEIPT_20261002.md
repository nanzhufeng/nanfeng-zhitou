**接续前置收尾：当前5A2165FC明确为diagnostic构建，research_orientation.rs的临时ORIENTATION_TRIAL stderr诊断尚未移除；后继先移除临时worker诊断，普通Release重建并绑定新SHA实际Native/保护核验，再推进扫描PDF自动方向。前任已停止产品源码/测试/构建，未宣称已去诊断。**

# G11 单图四方向试读与本人选择限定收据

2026-10-02；MC-06/07/09/12/13、Bible10 §7–8。原主线01a08ba0-6c5c-7be1-939c-23b22d970eac，本轮01a0fca0-2a6b-78d0-b369-28087fccbb14；启动及阶段实时model/thinking一致、targetVerified=true，不宣称历史回合已切换。唯一local checkout，起始932/tracked205 WIP全保，无子代理。

**本轮完成单张PNG/JPEG的四方向冻结试读、未决展示、本人选择、全文核对、Native精确保存与SQLCipher重开限定合同。扫描PDF自动方向、完整Bible10 OCR及G01–G24仍未完成。** 方案与负责边界归[方向ADR](ADR_G11_IMAGE_ORIENTATION_20261002.md)。

## 实现

- orientation-v3独立于旧PNG/JPEG v1、手动transform-v2和扫描PDF v1。可选orientation为空不序列化，旧JSON/指纹保持，无SQLCipher迁移；旧扫描版明确拒绝嵌入新方向子版本，避免扩宽历史合同。
- 同一个普通App EXE的early无GUI worker串行四次，复用既有Windows Job：256MiB、CPU5秒、总墙钟15秒、三根管道、单进程、kill-on-close。四次不各自续期；12秒软截止与父端总截止分别执行。未完成四次/真正失败/超限无部分候选。
- 冻结原件SHA、实际语言和缩小比例、四份原文/摘要、实际角度（缺失仍null）、成功有定位文字/成功零字/角度不适合、字符统计及完整transform坐标快照。字符量不是质量或准确率。推荐固定要求≥12字、较次高多≥12字且≥其两倍；平局/不足保持未决，不自动选择。
- 本人选任一可定位冻结方向而不重跑引擎；选择后reviewed仍false。未选不能核对归档，选择不等于全文核对。Read/Choose绑定同owner/key/lease/scope/精确candidate_id，锁前授权→锁外试读→锁后复核；首次Save仅reviewed可变，其余Native完整快照与原SHA精确相等且明确授权。历史仅核冻结。
- 原报告既有低频表单显式选择，默认旧手动方式；选项/范围变化清候选授权并拒迟到，保留既有同scope模块草稿合同。四次原文可展开，本人明确选方向才生成可归档正文。设置独立功能审阅条目，不新增常驻按钮，不自动Evidence/Thesis/金融写入。

## 分层验证

1. `.runtime/g11-orientation-domain-final.log`：新领域2/2，受影响旧归档8/8、transform2/2、扫描冻结2/2，共14/14；编译15.32秒。独立四旋转黄金框、selected/confirmed但reviewed=false在require_review及正式Original追加入口均拒绝、统计/顺序/框/推荐/子页review伪造拒绝、旧独立指纹保持。这是核心合成合同，非真实解码。
2. `.runtime/g11-orientation-native-complete-actual.log`：新普通EXE实际2/2、零ignored，编译18.55秒、运行5.79秒。四个已知PNG朝向及一个JPEG朝向完整四试读→本人选择正确逆旋转→未核对拒保存→原件/统计/框/未授权/跨owner/旧令牌拒绝→SQLCipher关闭重开原件和全部冻结快照精确相等。五份快照在`g11-orientation-native-snapshots.json`；这些短中文均None，不能计作推荐阳性。
3. 同份最终Native日志：独立顺时针90°中文金标，counts `[3,5,6,43]`、推荐Some(3)，正确逆方向正文含独立原文；英文实际 `[20,68,0,80]`保持None，不能把倒置产生的字数当正确识别。白底/少字均四次empty `[0,0,0,0]`，180°对称样例真实平局 `[29,0,29,0]`保持None。另四种迟到拒绝及旧nonce、非法协议拒绝、零等待强制回收后新Job成功。零等待不是实际OCR中取消或人为15秒超时；没有全样本方向准确率。
4. `.runtime/g11-orientation-ui-complete.log`：新3项+受影响旧方向1项，4/4、零skip、6936.6987ms；未选/选后未核对拒绝、本人选择清核对、scope迟到不回填、真实原件摘要与冻结历史读不调用引擎、伪造拒绝、明确auto参数及功能审阅条目。`g11-orientation-ts-complete.log` exit0。HappyDOM并非真实WebView图像像素/登录OCR GUI验收。
5. 普通Release最终`g11-orientation-ordinary-release-diagnostic.log` exit0、Rust2分04秒；schema2收据EXE `5A2165FCD07DBEFE5F13C1AB8A96AAC65FA241C1DFCBC0AA7E46590F5CF9DE08`、59348992B，resources `EBD67A550B63FF61E8BFA5C41EAA3BE3390BC654C196B5811F8407A78DEC64AC`。源码commit仍53fa319892676a462533cde44be0b2b1c0b68fde/dirty；后续只改测试夹具/注释及文档，产品源码已包含在此构建。直接无Job最终worker exit2，`g11-orientation-unprotected-worker-final.json`；旧7C2B无Job证明单独保留。
6. 普通GUI `g11-orientation-guest-smoke.log/window.json/page.json`：新自有空guest、initialFiles0，无登录/激活/probe；PID152852/HWND52175296，准确标题“南枫智投 · 普通候选”、响应正常，助手159836/helperWindow0；960×760、11导航顺序、设置可见、owner审阅隐藏。own回收/listeners0。不是登录后OCR、真实Canvas、截图/DPI或安装发布。
7. `g11-orientation-protection-check.json`：25项逐path/bytes/SHA零差异，正式四存储目录330项逐path/bytes/UTCticks零差异（metadata）。无正式数据、凭据、OS新Key、设备或真实Provider外发操作；最终无Cargo/普通GUI/worker遗留。

## 首红与限界

首前端log为Node24只读crypto赋值夹具错误；second传了Original外包装而非fact.fact。均修夹具并保留日志，未放松原件/哈希门禁。

Native first/diagnostic明确en-US引擎缺失，首方向exit2、timed_out=false、pipe_limit=false、peak2240512B；非超时/内存原因，没有安装语言或产品fallback。测试改成明确选本机已有zh-Hans-CN读取英文。原英文Some3断言不成立，因为倒置方向同样产大量字符；保留为真实模糊回归，策略阈值未动。另一英文token字面子串断言失败，不证明具体缺字原因，分词/转写准确性尚未独立审计；此样例用于冻结几何和模糊而非精确转写金标。额外独立中文金标仍强制Some(3)，最终通过。first/final/complete及diagnostic失败均保留。

G01/G03新Key P0、旧A禁复开、B不盲激活、G15首GUI未证、正式数据/真实凭据/设备边界继续。缺真实Endpoint/金融来源仅阻断来源验收，不阻断客户端代码。

下一唯一主要：扫描PDF自动方向逐页冻结/本人选择与完整OCR，保持原页→渲染→处理三框、空页/成功零字、全局job/候选与既有硬限；然后裁切/透视/增强、表格/机构字段及金额逻辑，沿G24总矩阵继续。不能把本轮单图启发式或一次推荐阳性称全部OCR完成。
