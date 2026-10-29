export const marketSourceCatalog=[
 {id:'vix',group:'波动',name:'VIX',description:'标普500隐含波动率',scope:'指数值、变化、历史分位与日序列'},
 {id:'vxn',group:'波动',name:'VXN',description:'纳斯达克100隐含波动率',scope:'指数值、变化、历史分位与日序列'},
 {id:'sp500',group:'指数',name:'标普500',description:'美股市场',scope:'指数点位、涨跌幅、报价时点与交易时段'},
 {id:'nasdaq',group:'指数',name:'纳斯达克综合指数',description:'美股市场',scope:'指数点位、涨跌幅、报价时点与交易时段'},
 {id:'dow',group:'指数',name:'道琼斯工业指数',description:'美股市场',scope:'指数点位、涨跌幅、报价时点与交易时段'},
 {id:'hsi',group:'指数',name:'恒生指数',description:'港股市场',scope:'指数点位、涨跌幅、报价时点与交易时段'},
 {id:'hscei',group:'指数',name:'恒生中国企业指数',description:'港股市场',scope:'指数点位、涨跌幅、报价时点与交易时段'},
 {id:'hstech',group:'指数',name:'恒生科技指数',description:'港股市场',scope:'指数点位、涨跌幅、报价时点与交易时段'},
 {id:'csi300',group:'指数',name:'沪深300',description:'A股市场',scope:'指数点位、涨跌幅、报价时点与交易时段'},
 {id:'sse',group:'指数',name:'上证指数',description:'A股市场',scope:'指数点位、涨跌幅、报价时点与交易时段'},
 {id:'szse',group:'指数',name:'深证成指',description:'A股市场',scope:'指数点位、涨跌幅、报价时点与交易时段'},
 {id:'ust2y',group:'宏观',name:'美债2年期',description:'短端利率',scope:'到期收益率、期限、报价时间、单位与日变化'},
 {id:'ust10y',group:'宏观',name:'美债10年期',description:'长端利率',scope:'到期收益率、期限、报价时间、单位与日变化'},
 {id:'move',group:'宏观',name:'MOVE',description:'债券市场隐含波动率',scope:'指数值、成分口径、历史与报价日期'},
 {id:'credit',group:'宏观',name:'信用利差',description:'美国高收益债 OAS',scope:'评级、期限、基准利率、利差与单位'},
 {id:'dxy',group:'宏观',name:'美元指数',description:'汇率环境',scope:'指数篮子、指数值、变化与报价时间'},
 {id:'breadth',group:'宏观',name:'市场宽度',description:'涨跌覆盖',scope:'市场范围、上涨与下跌家数、样本日期及停牌处理'},
 {id:'put-call',group:'宏观',name:'Put / Call',description:'Cboe期权成交量比率',scope:'成交量或持仓量、市场范围、比率与观察日期'},
] as const;
export type MarketSourceId=typeof marketSourceCatalog[number]['id'];
export const marketSourceById=(id:MarketSourceId)=>marketSourceCatalog.find(item=>item.id===id)!;
