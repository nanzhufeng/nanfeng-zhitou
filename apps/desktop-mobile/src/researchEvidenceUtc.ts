/** Explicit UTC, lossless to milliseconds; never accept calendar rollover. */
export function parseEvidenceUtc(value:string):number {
 const match=/^(\d{4}-\d{2}-\d{2}T\d{2}:\d{2})(?::(\d{2})(?:\.(\d{1,3}))?)?$/.exec(value);
 if(!match)throw new Error('请填写有效UTC日期时间。');
 const iso=`${match[1]}:${match[2]??'00'}.${(match[3]??'').padEnd(3,'0')}Z`;
 const ms=Date.parse(iso);
 if(!Number.isSafeInteger(ms)||ms<0||new Date(ms).toISOString()!==iso)throw new Error('请填写有效UTC日期时间。');
 return ms;
}

/** Textareas normalize CR/CRLF to LF; map DOM offsets back to archived text. */
export function archivedSelectionOffset(text:string,offset:number):number {
 if(!Number.isSafeInteger(offset)||offset<0)throw new Error('原文选区无效。');
 let dom=0,index=0;
 while(index<text.length&&dom<offset){
  if(text[index]==='\r'&&text[index+1]==='\n')index++;
  index++;dom++;
 }
 if(dom!==offset)throw new Error('原文选区超出范围。');
 return index;
}
