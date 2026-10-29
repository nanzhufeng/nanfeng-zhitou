import {sha256} from './researchDocx';
import {validateImage,imageDimensions,PNG_AUTO_VERSION,JPEG_AUTO_VERSION,type ImageExtraction} from './researchImage';
export type OrientationTrial={rotation_quarters:number;angle_millidegrees:number|null;outcome:'text'|'empty'|'unaligned';text:string;text_sha256:string;readable_characters:number;extraction:ImageExtraction|null};
export type Orientation={policy:'four-turn-readable-v1';original_sha256:string;scale_divisor:number;trials:OrientationTrial[];recommended_rotation:number|null;selected_rotation:number|null;selection_confirmed:boolean};
const exact=(x:object,fields:string[])=>Object.keys(x).every(k=>fields.includes(k));
const fail=()=>new Error('方向试读快照或本人选择不完整；禁止核对归档。');
export const readableCharacters=(text:string)=>[...text].filter(c=>/[A-Za-z0-9\u4e00-\u9fff]/.test(c)).length;
export function orientationWinner(trials:OrientationTrial[]):number|null{
 const scores=trials.map(t=>t.outcome==='text'&&(t.angle_millidegrees===null||Math.abs(t.angle_millidegrees)<=100)?t.readable_characters:0);
 const n=Math.max(...scores),q=scores.indexOf(n),runner=Math.max(...scores.filter((_,i)=>i!==q));
 return n>=12&&n>=runner+12&&n>=runner*2?q:null;
}
function same(a:unknown,b:unknown):boolean{
 if(a===b)return true;if(!a||!b||typeof a!=='object'||typeof b!=='object'||Array.isArray(a)!==Array.isArray(b))return false;
 const aa=a as Record<string,unknown>,bb=b as Record<string,unknown>,ka=Object.keys(aa).sort(),kb=Object.keys(bb).sort();
 return ka.length===kb.length&&ka.every((k,i)=>k===kb[i]&&same(aa[k],bb[k]));
}
export async function validateOrientation(raw:Uint8Array,x:ImageExtraction,reviewed:boolean):Promise<ImageExtraction>{
 const i=x.image_ocr,o=i.orientation!;const [w,h]=imageDimensions(raw,x.format);
 if(!exact(x,['format','parser_version','text','text_sha256','paragraphs','pages','image_ocr'])||!exact(i,['candidate_id','width','height','language','reviewed','words','processing','orientation'])||!o||!exact(o,['policy','original_sha256','scale_divisor','trials','recommended_rotation','selected_rotation','selection_confirmed'])
  ||x.parser_version!==(x.format==='png'?PNG_AUTO_VERSION:JPEG_AUTO_VERSION)||!/^[0-9a-f]{32}$/.test(i.candidate_id)||i.width!==w||i.height!==h||!['zh-Hans-CN','en-US'].includes(i.language)||i.reviewed!==reviewed||typeof o.selection_confirmed!=='boolean'||o.policy!=='four-turn-readable-v1'||!Array.isArray(o.trials)||o.trials.length!==4||(x.pages!==undefined&&(!Array.isArray(x.pages)||x.pages.length)))throw fail();
 if(o.original_sha256!==await sha256(raw)||![1,2].includes(o.scale_divisor))throw fail();
 let divisor:number|undefined;
 for(const [q,t] of o.trials.entries()){
  if(!t||!exact(t,['rotation_quarters','angle_millidegrees','outcome','text','text_sha256','readable_characters','extraction'])||t.rotation_quarters!==q||typeof t.text!=='string'||t.text.includes('\0')||new TextEncoder().encode(t.text).length>200_000||await sha256(new TextEncoder().encode(t.text))!==t.text_sha256||t.readable_characters!==readableCharacters(t.text)||(t.angle_millidegrees!==null&&(!Number.isSafeInteger(t.angle_millidegrees)||Math.abs(t.angle_millidegrees)>360_000)))throw fail();
  if(t.outcome==='text'){
   if(!t.extraction||t.extraction.image_ocr?.orientation!==undefined)throw fail();const e=await validateImage(raw,t.extraction,false),p=e.image_ocr.processing;
   if(e.format!==x.format||e.text!==t.text||e.image_ocr.language!==i.language||!p||p.crop_bounds!==undefined||p.rectification!==undefined||p.rotation_quarters!==q||p.scale_divisor!==o.scale_divisor||(t.angle_millidegrees!==null&&Math.abs(t.angle_millidegrees)>100)||(divisor!==undefined&&divisor!==p.scale_divisor))throw fail();divisor=p.scale_divisor;
  }else if(t.outcome==='empty'){
   if(t.extraction!==null||t.text!==''||(t.angle_millidegrees!==null&&Math.abs(t.angle_millidegrees)>100))throw fail();
  }else if(t.outcome==='unaligned'){
   if(t.extraction!==null||t.angle_millidegrees===null||Math.abs(t.angle_millidegrees)<=100)throw fail();
  }else throw fail();
 }
 if(o.recommended_rotation!==orientationWinner(o.trials))throw fail();
 if(o.selected_rotation===null){
  if(o.selection_confirmed||i.reviewed||x.text!==''||x.text_sha256!==await sha256(new Uint8Array())||!Array.isArray(x.paragraphs)||x.paragraphs.length||!Array.isArray(i.words)||i.words.length||i.processing!==undefined)throw fail();
 }else{
  if(!Number.isInteger(o.selected_rotation)||o.selected_rotation<0||o.selected_rotation>3||(!o.selection_confirmed&&i.reviewed))throw fail();
  const selected=o.trials[o.selected_rotation].extraction;if(!selected)throw fail();
  const expected=structuredClone(selected);expected.parser_version=x.parser_version;expected.image_ocr.candidate_id=i.candidate_id;expected.image_ocr.reviewed=i.reviewed;expected.image_ocr.orientation=structuredClone(o);
  if(!same(expected,x))throw fail();
 }
 return structuredClone(x);
}
