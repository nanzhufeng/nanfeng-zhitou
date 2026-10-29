import {valuationMoney} from './brokerQuoteValuation';
export const rawNumber=(value?:string|null)=>value?.replaceAll(',','').match(/[-+]?\d+(?:\.\d+)?/)?.[0]?.replace(/^\+/,'');
function dec(value?:string|null){const v=rawNumber(value);if(v===undefined||v.length>90)throw Error('invalid amount');const [w,f='']=v.replace(/^[-+]/,'').split('.');return {n:BigInt(w+f)*(v.startsWith('-')?-1n:1n),s:f.length};}
function text(n:bigint,s:number){const v=(n<0n?-n:n).toString().padStart(s+1,'0');return (n<0n?'-':'')+(s?v.slice(0,-s)+'.'+v.slice(-s):v);}
export function quotient(value?:string|null,divisor?:string|null,percent=false,places=2){try{const a=dec(value),b=dec(divisor);if(b.n<=0n)return undefined;const n=a.n*10n**BigInt(b.s+places+2)*(percent?100n:1n)/(b.n*10n**BigInt(a.s));return valuationMoney(text(n,places+2),places)}catch{return undefined}}
export function convertAmount(value:string|undefined|null,rate:string){try{if(value==null)return value;const a=dec(value),b=dec(rate);return valuationMoney(text(a.n*b.n,a.s+b.s))}catch{return undefined}}
/** Aggregate before rounding so independently converted rows do not lose cents. */
export function convertAmountExact(value:string,rate:string){try{const a=dec(value),b=dec(rate);return text(a.n*b.n,a.s+b.s)}catch{return undefined}}
