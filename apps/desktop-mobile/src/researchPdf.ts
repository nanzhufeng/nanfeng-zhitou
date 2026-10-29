// Deliberately limited PDF grammar, not a PDF renderer. Unknown syntax never yields partial text.
import {sha256} from './researchDocx';
export type PdfExtraction={format:'pdf';parser_version:'pdf-basic-pages-v1';text:string;text_sha256:string;paragraphs:[];pages:{number:number;byte_start:number;byte_end:number}[]};
type Name={name:string};type Ref={ref:number};type Str={str:string};
type Value=number|Name|Ref|Str|Value[]|{[key:string]:Value};
type Dict={[key:string]:Value};
const MAX=1_048_576;
const fail=()=>new Error('PDF不是当前支持的基础文本格式、内容不完整或超出安全读取范围；扫描/OCR与复杂PDF未生成归档候选。');
const isName=(v:Value|undefined,name?:string):v is Name=>Boolean(v&&typeof v==='object'&&!Array.isArray(v)&&'name' in v&&typeof v.name==='string'&&(name===undefined||v.name===name));
const isRef=(v:Value|undefined):v is Ref=>Boolean(v&&typeof v==='object'&&!Array.isArray(v)&&'ref' in v&&Number.isInteger(v.ref));
const isStr=(v:Value|undefined):v is Str=>Boolean(v&&typeof v==='object'&&!Array.isArray(v)&&'str' in v&&typeof v.str==='string');
function dict(v:Value|undefined):Dict{if(!v||typeof v!=='object'||Array.isArray(v)||isName(v)||isRef(v)||isStr(v))throw fail();return v;}
function keys(d:Dict,allowed:string[]){if(Object.keys(d).some(k=>!allowed.includes(k)))throw fail();}
const ascii=(s:string)=>!/[\x00-\x08\x0b-\x1f\x7f-\uffff]/.test(s);
// Source strings retain one JS code unit per raw byte. Stream slicing always uses the raw bytes.
function binary(raw:Uint8Array){let s='';for(let i=0;i<raw.length;i+=8192)s+=String.fromCharCode(...raw.subarray(i,i+8192));return s;}
class Lexer{
 pos=0;count=0;
 readonly s:string;
 constructor(s:string){this.s=s;}
 skip(){while(this.pos<this.s.length){if(/[\x00\t\n\f\r ]/.test(this.s[this.pos])){this.pos++;continue;}if(this.s[this.pos]==='%'){while(this.pos<this.s.length&&!/[\r\n]/.test(this.s[this.pos]))this.pos++;continue;}break;}}
 word(){this.skip();const start=this.pos;while(this.pos<this.s.length&&!/[\x00\t\n\f\r ()<>\[\]{}/%]/.test(this.s[this.pos]))this.pos++;if(this.pos===start||this.pos-start>128)throw fail();return this.s.slice(start,this.pos);}
 expect(w:string){if(this.word()!==w)throw fail();}
 value(depth=0):Value{
  if(depth>16||++this.count>20000)throw fail();this.skip();const ch=this.s[this.pos++];
  if(ch==='/'){let name='';while(this.pos<this.s.length&&!/[\x00\t\n\f\r ()<>\[\]{}/%]/.test(this.s[this.pos])){const c=this.s[this.pos++];if(c==='#'){const h=this.s.slice(this.pos,this.pos+2);if(!/^[0-9a-f]{2}$/i.test(h))throw fail();name+=String.fromCharCode(parseInt(h,16));this.pos+=2;}else name+=c;if(name.length>128)throw fail();}if(!name||/[^\x21-\x7e]/.test(name))throw fail();return {name};}
  if(ch==='('){let str='',nest=1;while(this.pos<this.s.length){let c=this.s[this.pos++];if(c==='\\'){c=this.s[this.pos++];if(/[0-7]/.test(c??'')){let oct=c;for(let i=0;i<2&&/[0-7]/.test(this.s[this.pos]??'');i++)oct+=this.s[this.pos++];str+=String.fromCharCode(parseInt(oct,8)&255);}else if(c==='\r'||c==='\n'){if(c==='\r'&&this.s[this.pos]==='\n')this.pos++;}else{const escapes:Record<string,string>={n:'\n',r:'\n',t:'\t',b:'\b',f:'\f','(':'(',')':')','\\':'\\'};if(!c)throw fail();str+=escapes[c]??c;}}else if(c==='('){if(++nest>16)throw fail();str+=c;}else if(c===')'){if(--nest===0){if(!ascii(str))throw fail();return {str};}str+=c;}else if(c==='\r'){if(this.s[this.pos]==='\n')this.pos++;str+='\n';}else str+=c;if(str.length>MAX)throw fail();}throw fail();}
  if(ch==='<'&&this.s[this.pos]!=='<'){let h='';while(this.pos<this.s.length&&this.s[this.pos]!=='>'){const c=this.s[this.pos++];if(/[\x00\t\n\f\r ]/.test(c))continue;if(!/[0-9a-f]/i.test(c))throw fail();h+=c;if(h.length>2*MAX)throw fail();}if(this.s[this.pos++]!=='>')throw fail();if(h.length%2)h+='0';let str='';for(let i=0;i<h.length;i+=2)str+=String.fromCharCode(parseInt(h.slice(i,i+2),16));if(!ascii(str))throw fail();return {str};}
  if(ch==='<'&&this.s[this.pos++]==='<'){const d:Dict=Object.create(null);while(true){this.skip();if(this.s.slice(this.pos,this.pos+2)==='>>'){this.pos+=2;return d;}const k=this.value(depth+1);if(!isName(k)||Object.hasOwn(d,k.name))throw fail();d[k.name]=this.value(depth+1);}}
  if(ch==='['){const a:Value[]=[];while(true){this.skip();if(this.s[this.pos]===']'){this.pos++;return a;}a.push(this.value(depth+1));if(a.length>20000)throw fail();}}
  this.pos--;const w=this.word();if(!/^[+-]?(?:\d+\.?\d*|\.\d+)$/.test(w)||w.length>16)throw fail();const n=Number(w);if(!Number.isFinite(n)||Math.abs(n)>1e9)throw fail();
  // Only "integer 0 R" is an indirect reference. Lookahead must not eat ordinary array numbers.
  const after=this.pos;this.skip();if(Number.isInteger(n)&&n>0&&/^0[\x00\t\n\f\r ]+R(?=[\x00\t\n\f\r ()<>\[\]{}/%]|$)/.test(this.s.slice(this.pos,this.pos+64))){this.word();this.expect('R');return {ref:n};}this.pos=after;return n;
 }
}
type ObjectEntry={value:Value;stream?:Uint8Array;offset:number};
function structure(raw:Uint8Array){
 const s=binary(raw);if(!/^%PDF-1\.[0-7](?:\r\n|\r|\n)/.test(s))throw fail();const l=new Lexer(s),objects=new Map<number,ObjectEntry>();
 l.skip();while(!s.startsWith('xref',l.pos)){
  if(objects.size>=128)throw fail();const offset=l.pos,id=Number(l.word());l.expect('0');l.expect('obj');if(!Number.isInteger(id)||id!==objects.size+1)throw fail();const value=l.value();l.skip();let stream:Uint8Array|undefined;
  if(s.startsWith('stream',l.pos)){
   const d=dict(value);keys(d,['Length','Filter']);if(!Number.isInteger(d.Length)||typeof d.Length!=='number'||d.Length<0||d.Length>MAX)throw fail();
   l.expect('stream');if(s[l.pos]==='\r'&&s[l.pos+1]==='\n')l.pos+=2;else if(s[l.pos]==='\n')l.pos++;else throw fail();
   const end=l.pos+d.Length;if(end>raw.length)throw fail();stream=raw.slice(l.pos,end);l.pos=end;
   if(s[l.pos]==='\r')l.pos++;if(s[l.pos]==='\n')l.pos++;l.expect('endstream');
  }
  l.expect('endobj');objects.set(id,{value,stream,offset});l.skip();
 }
 const xref=l.pos;l.expect('xref');l.expect('0');if(Number(l.word())!==objects.size+1)throw fail();l.expect('0000000000');l.expect('65535');l.expect('f');
 for(let id=1;id<=objects.size;id++){if(Number(l.word())!==objects.get(id)!.offset)throw fail();l.expect('00000');l.expect('n');}
 l.expect('trailer');const trailer=dict(l.value());keys(trailer,['Size','Root']);if(trailer.Size!==objects.size+1||!isRef(trailer.Root))throw fail();l.expect('startxref');if(Number(l.word())!==xref)throw fail();
 // Unlike skip(), this final check cannot mistake arbitrary trailing comments for a second revision.
 if(!/^[\x00\t\n\f\r ]*%%EOF[\x00\t\n\f\r ]*$/.test(s.slice(l.pos)))throw fail();
 return {objects,root:trailer.Root.ref};
}
async function decode(raw:Uint8Array,filter:Value|undefined,budget:{used:number}){
 let bytes=raw;if(filter!==undefined){if(!isName(filter,'FlateDecode'))throw fail();const reader=new Blob([Uint8Array.from(raw)]).stream().pipeThrough(new DecompressionStream('deflate')).getReader(),parts:Uint8Array[]=[];let length=0;
  try{while(true){const n=await reader.read();if(n.done)break;length+=n.value.length;if(length>MAX||budget.used+length>4*MAX)throw fail();parts.push(n.value);}}finally{await reader.cancel();}
  bytes=new Uint8Array(length);let at=0;for(const p of parts){bytes.set(p,at);at+=p.length;}
 }
 if(bytes.length>MAX||(budget.used+=bytes.length)>4*MAX)throw fail();return binary(bytes);
}
function content(s:string,fonts:Set<string>){
 const l=new Lexer(s),lines:string[]=[],stack:Value[]=[];let text=false,font=false,operations=0,graphics=0,bytes=0;
 while(true){l.skip();if(l.pos===s.length)break;if(++operations>20000)throw fail();const c=s[l.pos];
  if('/([<+-.0123456789'.includes(c)){stack.push(l.value());if(stack.length>64)throw fail();continue;}
  const op=l.word(),numbers=(n:number)=>stack.length===n&&stack.every(v=>typeof v==='number');
  if(op==='BT'){if(text||stack.length)throw fail();text=true;font=false;}
  else if(op==='ET'){if(!text||stack.length)throw fail();text=false;}
  else if(op==='Tf'){if(!text||stack.length!==2||!isName(stack[0])||!fonts.has(stack[0].name)||typeof stack[1]!=='number'||stack[1]<=0)throw fail();font=true;}
  else if(op==='Tj'||op==='TJ'){
   if(!text||!font||stack.length!==1)throw fail();let line:string;
   if(op==='Tj'){if(!isStr(stack[0]))throw fail();line=stack[0].str;}
   else{if(!Array.isArray(stack[0])||stack[0].some(v=>!isStr(v)&&v!==0))throw fail();line=stack[0].map(v=>isStr(v)?v.str:'').join('');}
   bytes+=line.length+Number(lines.length>0);if(bytes>MAX)throw fail();lines.push(line);
  }
  else if(['Td','TD','Tm','TL','Tc','Tw','Tz','Tr','Ts','T*'].includes(op)){const n=op==='Tm'?6:op==='Td'||op==='TD'?2:op==='T*'?0:1;if(!text||!numbers(n)||(op==='Tr'&&stack[0]!==0))throw fail();}
  else if(op==='q'){if(text||stack.length||++graphics>16)throw fail();}
  else if(op==='Q'){if(text||stack.length||--graphics<0)throw fail();}
  else if(op==='cm'){if(text||!numbers(6))throw fail();}
  else throw fail();stack.length=0;
 }
 if(text||graphics||stack.length||!lines.join('\n').trim())throw fail();return lines.join('\n');
}
async function read(raw:Uint8Array):Promise<PdfExtraction>{
 if(!raw.length||raw.length>MAX)throw fail();const {objects,root}=structure(raw),used=new Set<number>(),seen=new Set<number>(),pageEntries:{d:Dict;fonts:Set<string>}[]=[];
 const get=(id:number)=>{const entry=objects.get(id);if(!entry)throw fail();used.add(id);return entry;};
 const getDict=(id:number)=>{const entry=get(id);if(entry.stream)throw fail();return dict(entry.value);};
 const catalog=getDict(root);keys(catalog,['Type','Pages']);if(!isName(catalog.Type,'Catalog')||!isRef(catalog.Pages))throw fail();
 function visit(id:number,parent?:number,depth=0){
  if(depth>16||seen.has(id))throw fail();seen.add(id);const d=getDict(id);
  if(parent===undefined?d.Parent!==undefined:!isRef(d.Parent)||d.Parent.ref!==parent)throw fail();
  if(isName(d.Type,'Pages')){keys(d,['Type','Parent','Kids','Count']);if(!Array.isArray(d.Kids)||!d.Kids.length||d.Kids.length>64||!Number.isInteger(d.Count))throw fail();const before=pageEntries.length;for(const kid of d.Kids){if(!isRef(kid))throw fail();visit(kid.ref,id,depth+1);}if(d.Count!==pageEntries.length-before)throw fail();}
  else if(isName(d.Type,'Page')){
   keys(d,['Type','Parent','MediaBox','Resources','Contents','Rotate']);if(pageEntries.length>=64||!Array.isArray(d.MediaBox)||d.MediaBox.length!==4||!d.MediaBox.every(n=>typeof n==='number')||(d.Rotate!==undefined&&![0,90,180,270].includes(d.Rotate as number)))throw fail();
   const resources=dict(d.Resources);keys(resources,['Font','ProcSet']);if(resources.ProcSet!==undefined&&(!Array.isArray(resources.ProcSet)||resources.ProcSet.some(v=>!isName(v)||!['PDF','Text'].includes(v.name))))throw fail();
   const fontDict=dict(resources.Font),fonts=new Set<string>();for(const [name,ref] of Object.entries(fontDict)){if(!isRef(ref))throw fail();const f=getDict(ref.ref);keys(f,['Type','Subtype','BaseFont','Encoding']);if(!isName(f.Type,'Font')||!isName(f.Subtype,'Type1')||!isName(f.BaseFont)||!['Helvetica','Helvetica-Bold','Helvetica-Oblique','Helvetica-BoldOblique','Times-Roman','Times-Bold','Times-Italic','Times-BoldItalic','Courier','Courier-Bold','Courier-Oblique','Courier-BoldOblique'].includes(f.BaseFont.name)||(f.Encoding!==undefined&&!isName(f.Encoding,'WinAnsiEncoding')))throw fail();fonts.add(name);}
   if(!fonts.size||!isRef(d.Contents))throw fail();pageEntries.push({d,fonts});
  }else throw fail();
 }
 visit(catalog.Pages.ref);if(!pageEntries.length)throw fail();const parts:string[]=[],pages:PdfExtraction['pages']=[],budget={used:0};let length=0;const streamIds=new Set<number>();
 for(const {d,fonts} of pageEntries){const ref=d.Contents as Ref;if(streamIds.has(ref.ref))throw fail();streamIds.add(ref.ref);const entry=get(ref.ref);if(entry.stream===undefined)throw fail();const streamDict=dict(entry.value),text=content(await decode(entry.stream,streamDict.Filter,budget),fonts);if(parts.length)length++;const start=length;length+=new TextEncoder().encode(text).length;if(length>MAX)throw fail();parts.push(text);pages.push({number:parts.length,byte_start:start,byte_end:length});}
 if(used.size!==objects.size)throw fail();const text=parts.join('\n');return {format:'pdf',parser_version:'pdf-basic-pages-v1',text,text_sha256:await sha256(new TextEncoder().encode(text)),paragraphs:[],pages};
}
export async function extractPdf(raw:Uint8Array):Promise<PdfExtraction>{try{return await read(raw);}catch{throw fail();}}
