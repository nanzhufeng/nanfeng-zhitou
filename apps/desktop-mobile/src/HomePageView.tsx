import {ResearchToolSection} from './ResearchToolSection';
import {IndexQuote,type IndexQuoteData} from './IndexQuote';
import type {ReactNode} from 'react';
import {WorkspaceIcon} from './WorkspaceIcon';
import {CompanyName} from './ResearchIndexView';
import './home-confirmed.css';

export type HomeCompany={id:string;name:string;symbol:string;onOpen:()=>void;research?:boolean};
export type HomeResearch={id:string;name:string;symbol:string;topic:string;onOpen:()=>void};
export type HomeReminder={id:string;title:string;icon:'file'|'book';onOpen:()=>void};
export type HomeMetric=IndexQuoteData;
export function HomeReminderRows({items}:{items:HomeReminder[]}){
 return <>{items.map(item=><button type="button" className="home-reminder-row" data-home-reminder-id={item.id} key={item.id} onClick={item.onOpen}><WorkspaceIcon name={item.icon}/><span>{item.title}</span><WorkspaceIcon name="arrow"/></button>)}</>;
}
export function HomeResearchRows({items}:{items:HomeResearch[]}){
 return <>{items.map(item=><button type="button" className="home-today-row" data-home-company-id={item.id} key={item.id} aria-label={`查看${item.name}研究`} onClick={item.onOpen}><CompanyName name={item.name} symbol={item.symbol}/><span className="home-research-topic">{item.topic}</span><WorkspaceIcon name="arrow"/></button>)}</>;
}
export type HomeTool={id:string;name:string;icon:'trend'|'home'|'file'|'holdings'|'asset'|'review'|'book'|'building'|'calculator';onOpen:()=>void};
export function HomePageView({metrics,tools,reminders=[],reminderSlot,marketSlot,error,marketRetry}:{metrics:HomeMetric[];tools:HomeTool[];reminders?:HomeReminder[];reminderSlot?:ReactNode;marketSlot?:ReactNode;error?:string;marketRetry?:()=>void}){
 return <div className="mobile-home home-confirmed-page">
  <section className="home-market-overview" aria-label="市场概览"><header><h2><WorkspaceIcon name="holdings"/>市场概览</h2>{marketRetry&&<button className="home-market-retry" type="button" aria-label="重试读取行情" onClick={marketRetry}><WorkspaceIcon name="sync"/></button>}</header><div className="home-market-values">{metrics.map(metric=><div key={metric.name}><IndexQuote quote={metric}/></div>)}</div>{marketSlot}</section>
  <div className="home-research-stack">
   <ResearchToolSection tools={tools}/>{error&&<p role="alert">{error}</p>}
   <section className="home-todo-reminders" aria-label="待办提醒"><header><h2><WorkspaceIcon name="bell"/>待办提醒</h2></header><HomeReminderRows items={reminders}/>{reminderSlot??(!reminders.length&&<p className="home-unavailable">提醒记录待读取。</p>)}</section>
  </div>
 </div>;
}
