import type {featureReviewCatalog} from './featureReviewCatalog';
type Feature=typeof featureReviewCatalog[number];
// Product summaries only. The original capability/verification declarations stay in the catalog.
const summaries:Partial<Record<Feature['id'],string>>={
 alerts:'从首页、通知和个人中心查看提醒；普通观察提醒可按任务筛选，逐条核对冻结来源与本人处理历史。已读操作仍须预览，不自动执行金融动作。',
 ibkr_standard_source_audit:'按成交、持仓、现金流、分红、费用、利息、公司行为和净值分类核对活动报表来源；保留原币与原精度，缺项不补零。',
 ibkr_manual_activity_pdf:'手动归档官方活动报表，核对账户和完整月份后由本人确认；归档不代替真实性核实、数值校验或入账。',
 pil_security_source_attribution:'按冻结的证券、期间和原始来源核对股息替代款；无法精确对应的金额保持未核实。',
 ibkr_month_parsed_source:'逐类审阅月度报表。暂不支持的交易与持仓明确列出，不自动映射或入账，也不视为整月资料完整。',
 securities_watchlist:'从自选查看证券声明、公开研究、风险与来源缺口；报价、财报或资产资料不足时保持未知。',
 calendar_history_feedback_privacy:'审阅部分卖出、成交关联、卖后计划、区间复盘与月会记录；历史提示不携带原始字段内容。',
 portfolio_independent_distribution:'分别核对在途分红权益、实际费用和税款的独立原件；没有独立来源时不补造现金或收益。',
 portfolio_cross_date_reinvestment:'分列权益、费税和再投确认的业务日期；跨日收益须有对应来源和汇率，缺失时保持未知。',
 portfolio_fund_reinvestment_actual_costs:'核对分红毛权益、实际费用、税款与再投净额；按原始记录分别呈现，不重复计入收益。',
 portfolio_xirr_single_sign:'核对多日期现金流的收益率。仅在现金流和计算条件满足时提供结果，不支持或资料不足时明确说明。',
 fund_source_cost:'核对同币种、同份额截止的剩余账面成本；来源成本保留在原确认快照，差额沿原订单计算，缺失不补零。',
 archive_mapping_templates:'按当前身份保存机构列规则和最初样本依据；已有规则版本不被新设置覆盖。',
 research_pdf_rectification:'按页校正扫描文档的透视与图像，保留原页、处理参数和文字位置；本人核对后才保存候选。',
 research_image_rectification:'按本人选择的四角、尺寸、颜色和方向校正图片；保留原图及处理依据，不自动认可识别结果。',
 research_image_crop:'裁切、旋转或缩小图片，保留原图、处理范围与文字位置；识别候选仍须本人核对。',
 research_pdf_orientation:'对扫描页分别试读四个方向，由本人选择可定位的结果；未决页面不自动选定。',
 research_image_orientation:'依次试读图片四个方向，保留文字与位置；平局、少字或无字时保持未决，由本人选择。',
 research_pdf_scan:'识别扫描文档并保留真实页号、原文和文字位置；本人未核对不能保存，已有候选不会因再次查看而重跑。',
 portfolio_returns:'按冻结来源核对账户和证券的收益贡献；缺成本、价格或汇率时保持未知，不把不同口径的金额直接相加。',
 identity_runtime:'查看当前身份服务与资料库状态。正常锁定提示只出现在私人资料入口，公共页面仍可使用；真实失败与结果未知会明确显示。',
 fund_pending_source:'按精确原件、账户、币种与申请口径审阅待确认申购；缺少金额或业务截止时保持未知。',
};
function plain(text:string){return text.replace(/\bUnknown\b/g,'未知').replace(/\bpartial\b/g,'未完整').replace(/\breadonly\b/g,'只读').replace(/\bRaw\b/g,'原始来源').replace(/\bFrozen\b/g,'冻结记录').replace(/\bNAV\b/g,'净值').replace(/\bFX\b/g,'汇率').replace(/\bHash\b/g,'校验值').replace(/\bPIL\b/g,'股息替代款').replace(/\bRuntime\b/g,'本地服务').replace(/\bNative\b/g,'实际应用').replace(/\bRust\b/g,'本地计算').replace(/\bSDK\b/g,'系统支持').replace(/\bDTO\b/g,'数据字段').replace(/\bJob\b/g,'任务');}
export function featureReviewCopy(feature:Feature,engineering:boolean){
 if(engineering)return {description:feature.state,reason:feature.reason};
 return {description:plain(summaries[feature.id]??feature.state.split('。')[0]+'。'),reason:plain(feature.reason.split('。')[0]+'。')};
}
