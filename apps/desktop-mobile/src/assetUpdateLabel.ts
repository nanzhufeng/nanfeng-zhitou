/** Compact source dates only; never manufacture a clock time for a daily NAV. */
export function assetUpdateLabel(source:string){
 const currentYear=String(new Date().getFullYear());
 const dates=[...source.matchAll(/\b(?:(\d{4})[-/])?(0[1-9]|1[0-2])[-/](0[1-9]|[12]\d|3[01])(?:[ T]([01]\d|2[0-3]):([0-5]\d)(?::[0-5]\d)?)?/g)].map(([,year,month,day,hour,minute])=>
  `${year&&year!==currentYear?year+'/':''}${month}/${day}${hour?` ${hour}:${minute}`:''}`);
 if(dates.length)return `更新 ${[...new Set(dates)].join(' — ')}`;
 const time=source.match(/\b([01]\d|2[0-3]):[0-5]\d\b/);
 if(time)return `更新 ${time[0]}`;
 const month=source.match(/^\d{4}[-/]\d{2}$/);
 return month?`更新 ${month[0].replace('-','/')}`:'';
}
