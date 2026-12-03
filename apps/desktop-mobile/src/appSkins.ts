import type {CSSProperties} from 'react';

// Appearance only: no account data, navigation or geometry in skin recipes.
export const appSkins=[
 {id:'copper',name:'浅金',description:'暖金 · 缎面',top:'#f3eee6',ink:'#39362f',art:'/skins/champagne.png'},
 {id:'jade',name:'青瓷',description:'青玉 · 柔光',top:'#edf3ef',ink:'#2e3e37',art:'/skins/celadon.png'},
 {id:'pearl',name:'素瓷',description:'珍珠白 · 微浮雕',top:'#f1f2f2',ink:'#30383b',art:'/skins/porcelain.png'},
 {id:'sky',name:'晴雾',description:'浅蓝 · 珠光',top:'#edf2f8',ink:'#303c4b',art:'/skins/sky.png'},
 {id:'blush',name:'藕雾',description:'浅藕 · 丝感',top:'#f5eef0',ink:'#46383e',art:'/skins/blush.png'},
 {id:'classic',name:'原版浅色',description:'中性灰白 · 简洁纯色',top:'#f7f7f7',ink:'#242424',art:''},
 {id:'dark',name:'原版暗色',description:'中性炭灰 · 柔和层次',top:'#1e1e1e',ink:'#f2f2f2',art:''},
] as const;
export type AppSkinId=typeof appSkins[number]['id'];
export const defaultAppSkin:AppSkinId='copper';
export function appSkin(id?:string){return appSkins.find(s=>s.id===id)??appSkins[0]}
// Color only decorative artwork; typography and opaque content cards keep their own tokens.
const artworkTint:Record<string,string>={copper:'rgb(242 172 70 / 24%)',jade:'rgb(70 194 150 / 24%)',sky:'rgb(89 161 235 / 24%)',blush:'rgb(247 128 165 / 24%)',pearl:'transparent'};
const artworkShade = 'linear-gradient(rgb(0 0 0 / 4%),rgb(0 0 0 / 4%))';
export function skinStyle(id?:string):CSSProperties {const s=appSkin(id);return {'--skin-top':s.top,'--skin-ink':s.ink,'--skin-art':s.art?`linear-gradient(${artworkTint[s.id]},${artworkTint[s.id]}),${artworkShade},url("${s.art}")`:'none'} as CSSProperties}

declare global{interface Window{NanfengSkinHaptics?:{tick:()=>void}}}
export function skinSelectionTick(){window.NanfengSkinHaptics?.tick()}
