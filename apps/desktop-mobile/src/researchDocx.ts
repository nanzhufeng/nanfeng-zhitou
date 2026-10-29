// Local, bounded OPC ZIP reader. It never opens package URLs or executes document content.
export type DocxExtraction={format:'docx';parser_version:'docx-main-paragraphs-v1';text:string;text_sha256:string;paragraphs:{number:number;byte_start:number;byte_end:number}[]};
const MAX=1_048_576, W='http://schemas.openxmlformats.org/wordprocessingml/2006/main';
const fail=()=>new Error('DOCX格式不受支持、内容不完整或超出安全读取范围；未生成归档候选。');
const elements=(root:Document|Element,namespace:string,name:string)=>Array.from(root.getElementsByTagName('*')).filter(n=>n.namespaceURI===namespace&&n.localName===name);
export function crc32(bytes:Uint8Array){let crc=0xffffffff;for(const b of bytes){crc^=b;for(let i=0;i<8;i++)crc=(crc>>>1)^((crc&1)?0xedb88320:0);}return (crc^0xffffffff)>>>0;}
export async function sha256(bytes:Uint8Array){return Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',Uint8Array.from(bytes))),b=>b.toString(16).padStart(2,'0')).join('');}
async function inflate(bytes:Uint8Array,expected:number){
 const reader=new Blob([Uint8Array.from(bytes)]).stream().pipeThrough(new DecompressionStream('deflate-raw')).getReader();
 const parts:Uint8Array[]=[];let length=0;
 try{while(true){const next=await reader.read();if(next.done)break;length+=next.value.length;if(length>expected||length>MAX)throw fail();parts.push(next.value);}}
 finally{await reader.cancel();}
 if(length!==expected)throw fail();const result=new Uint8Array(length);let at=0;for(const part of parts){result.set(part,at);at+=part.length;}return result;
}
function xml(bytes:Uint8Array){
 const text=new TextDecoder('utf-8',{fatal:true}).decode(bytes);
 if(/<!DOCTYPE|<!ENTITY/i.test(text)||text.includes('\0'))throw fail();
 const document=new DOMParser().parseFromString(text,'application/xml');
 if(document.getElementsByTagName('parsererror').length||!document.documentElement)throw fail();
 const nodes=Array.from(document.getElementsByTagName('*'));if(nodes.length>20000)throw fail();
 for(const node of nodes){let depth=0,parent:Element|null=node;while(parent){if(++depth>64)throw fail();parent=parent.parentElement;}}
 return document;
}
export async function extractDocx(raw:Uint8Array):Promise<DocxExtraction>{
 try{return await readDocx(raw);}catch{throw fail();}
}
async function readDocx(raw:Uint8Array):Promise<DocxExtraction>{
 if(raw.length<22||raw.length>MAX)throw fail();
 const view=new DataView(raw.buffer,raw.byteOffset,raw.byteLength),u16=(at:number)=>view.getUint16(at,true),u32=(at:number)=>view.getUint32(at,true);
 let end=raw.length-22;while(end>=Math.max(0,raw.length-65557)&&u32(end)!==0x06054b50)end--;
 if(end<0||u32(end)!==0x06054b50||end+22+u16(end+20)!==raw.length||u16(end+4)||u16(end+6))throw fail();
 const count=u16(end+10),size=u32(end+12),start=u32(end+16);
 if(count<3||count>128||count!==u16(end+8)||start+size!==end)throw fail();
 const entries=new Map<string,Uint8Array>();let at=start,total=0;const ranges:{start:number;end:number}[]=[];
 for(let i=0;i<count;i++){
  if(at+46>end||u32(at)!==0x02014b50)throw fail();
  const flags=u16(at+8),method=u16(at+10),crc=u32(at+16),compressed=u32(at+20),expanded=u32(at+24),nameLength=u16(at+28),extra=u16(at+30),comment=u16(at+32),offset=u32(at+42);
  if(at+46+nameLength+extra+comment>end||u16(at+34)||flags&~0x0808||![0,8].includes(method)||expanded>MAX||compressed>MAX||(total+=expanded)>4*MAX)throw fail();
  const name=new TextDecoder('utf-8',{fatal:true}).decode(raw.slice(at+46,at+46+nameLength));
  if(!name||name.length>256||/[^\x20-\x7e]|\\|(^|\/)\.\.?($|\/)|^\//.test(name)||entries.has(name)||/vba|macro|embeddings|activeX|encryption|signature/i.test(name))throw fail();
  if(offset+30>start||u32(offset)!==0x04034b50||u16(offset+6)!==flags||u16(offset+8)!==method||u16(offset+26)!==nameLength)throw fail();
  if(new TextDecoder().decode(raw.slice(offset+30,offset+30+nameLength))!==name)throw fail();
  if(!(flags&8)&&(u32(offset+14)!==crc||u32(offset+18)!==compressed||u32(offset+22)!==expanded))throw fail();
  const data=offset+30+nameLength+u16(offset+28),finish=data+compressed;
  if(finish>start||ranges.some(r=>offset<r.end&&finish>r.start))throw fail();ranges.push({start:offset,end:finish});
  const bytes=method===0?raw.slice(data,finish):await inflate(raw.slice(data,finish),expanded);
  if(bytes.length!==expanded||crc32(bytes)!==crc)throw fail();entries.set(name,bytes);at+=46+nameLength+extra+comment;
 }
 if(at!==end)throw fail();
 const documents=new Map<string,Document>();
 for(const [name,bytes] of entries){if(name.endsWith('.xml')||name.endsWith('.rels'))documents.set(name,xml(bytes));}
 const types=documents.get('[Content_Types].xml'),rels=documents.get('_rels/.rels'),main=documents.get('word/document.xml');
 if(!types||!rels||!main)throw fail();
 const overrides=elements(types,'http://schemas.openxmlformats.org/package/2006/content-types','Override');
 if(!overrides.some(n=>n.getAttribute('PartName')==='/word/document.xml'&&n.getAttribute('ContentType')==='application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml')||overrides.some(n=>/macroEnabled|vba/i.test(n.getAttribute('ContentType')??'')))throw fail();
 const rootRelations=elements(rels,'http://schemas.openxmlformats.org/package/2006/relationships','Relationship');
 if(rootRelations.filter(n=>n.getAttribute('Type')==='http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument'&&n.getAttribute('Target')==='word/document.xml').length!==1)throw fail();
 for(const [name,doc] of documents){if(name.endsWith('.rels'))for(const node of Array.from(doc.getElementsByTagName('*'))){if(node.localName==='Relationship'&&(node.getAttribute('TargetMode')==='External'||/^[a-z][a-z0-9+.-]*:|^\/|\\|(^|\/)\.\.($|\/)/i.test(node.getAttribute('Target')??'')))throw fail();}}
 if(main.documentElement.namespaceURI!==W||main.documentElement.localName!=='document')throw fail();
 const bodies=elements(main,W,'body');if(bodies.length!==1)throw fail();const body=bodies[0];
 // Pages depend on Word layout. Only main-document paragraphs are offered; complex content fails visibly.
 const unsupported=['altChunk','instrText','fldSimple','fldChar','drawing','pict','object','del','ins','moveFrom','moveTo','sdt','hyperlink','vanish'];
 if(unsupported.some(tag=>elements(body,W,tag).length)||Array.from(body.getElementsByTagName('*')).some(n=>n.namespaceURI!==W))throw fail();
 const paragraphs=elements(body,W,'p');if(!paragraphs.length||paragraphs.length>4096)throw fail();
 const parts:string[]=[],positions:DocxExtraction['paragraphs']=[];let length=0;
 for(const [index,p] of paragraphs.entries()){
  if(elements(p,W,'p').length)throw fail();let text='';
  for(const node of Array.from(p.getElementsByTagName('*'))){if(node.localName==='t')text+=node.textContent??'';else if(node.localName==='tab')text+='\t';else if(node.localName==='br'||node.localName==='cr')text+='\n';}
  if(index)length++;const start=length;length+=new TextEncoder().encode(text).length;if(length>MAX)throw fail();parts.push(text);positions.push({number:index+1,byte_start:start,byte_end:length});
 }
 const text=parts.join('\n');if(!text.trim())throw fail();
 return {format:'docx',parser_version:'docx-main-paragraphs-v1',text,text_sha256:await sha256(new TextEncoder().encode(text)),paragraphs:positions};
}
