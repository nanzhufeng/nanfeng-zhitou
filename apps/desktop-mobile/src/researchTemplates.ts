import type {CandidateInput} from './researchCandidateDraft';

export type ResearchTemplate={key:string;company:string;metrics:string[]};
export const researchTemplates:readonly ResearchTemplate[]=[
 {key:'microsoft',company:'Microsoft',metrics:['Azure收入','Azure同比增速','商业剩余履约义务','AI产品货币化','资本开支','折旧与摊销','云业务营业利润','自由现金流','资本开支效率']},
 {key:'nvidia',company:'NVIDIA',metrics:['数据中心收入','数据中心同比增速','毛利率','加速计算供给','客户集中度','库存与渠道','研发投入','出口限制影响','自由现金流']},
 {key:'alphabet',company:'Alphabet',metrics:['Google Cloud收入','Google Cloud同比增速','云服务剩余履约义务','AI产品货币化','搜索业务收入','流量获取成本','资本开支','折旧与摊销','自由现金流']},
 {key:'amazon',company:'Amazon',metrics:['AWS收入','AWS同比增速','AWS剩余履约义务','AI服务货币化','零售业务营业利润','履约与物流成本','资本开支','折旧与摊销','自由现金流']},
 {key:'tsmc',company:'TSMC',metrics:['先进制程收入占比','晶圆平均售价','产能利用率','制程良率','资本开支','折旧与摊销','毛利率','客户集中度','地域产能进度','自由现金流']},
 {key:'apple',company:'Apple',metrics:['产品收入结构','服务收入','服务毛利率','硬件毛利率','活跃设备规模','区域收入结构','研发投入','资本开支','稀释后股份变化','自由现金流']},
 {key:'tesla',company:'Tesla',metrics:['汽车交付量','汽车平均售价','汽车毛利率扣除监管积分','能源部署规模','能源业务收入','能源业务毛利率','库存周转天数','资本开支','研发投入','自由现金流']},
];

export function applyResearchTemplate(input:CandidateInput,key:string):CandidateInput{
 const template=researchTemplates.find(item=>item.key===key);
 if(!template)throw new Error('请选择受支持的研究指标模板。');
 if(input.monitoringMetrics.trim())throw new Error('已有本人监控指标；为防覆盖，请先自行清空再采用模板。');
 return {...input,monitoringMetrics:template.metrics.join('\n')};
}
