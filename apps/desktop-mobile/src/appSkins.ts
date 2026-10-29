import type {CSSProperties} from 'react';

// Appearance only: no account data, navigation or geometry in skin recipes.
export const appSkins=[
 {id:'copper',name:'浅金',description:'暖白 · 缎面',top:'#f3eee6',ink:'#39362f',art:'/skins/champagne.png'},
 {id:'jade',name:'青瓷',description:'浅青 · 柔光',top:'#edf3ef',ink:'#2e3e37',art:'/skins/celadon.png'},
 {id:'pearl',name:'素瓷',description:'珍珠白 · 微浮雕',top:'#f1f2f2',ink:'#30383b',art:'/skins/porcelain.png'},
 {id:'sky',name:'晴雾',description:'浅蓝 · 珠光',top:'#edf2f8',ink:'#303c4b',art:'/skins/sky.png'},
 {id:'blush',name:'藕雾',description:'浅藕 · 丝感',top:'#f5eef0',ink:'#46383e',art:'/skins/blush.png'},
 {id:'classic',name:'原版浅色',description:'中性灰白 · 简洁纯色',top:'#f7f7f7',ink:'#242424',art:''},
] as const;
export type AppSkinId=typeof appSkins[number]['id'];
export const defaultAppSkin:AppSkinId='copper';
export function appSkin(id?:string){return appSkins.find(s=>s.id===id)??appSkins[0]}
export function skinStyle(id?:string):CSSProperties {const s=appSkin(id);return {'--skin-top':s.top,'--skin-ink':s.ink,'--skin-art':s.art?`url("${s.art}")`:'none'} as CSSProperties}

declare global{interface Window{NanfengSkinHaptics?:{tick:()=>void}}}
export function skinSelectionTick(){window.NanfengSkinHaptics?.tick()}
