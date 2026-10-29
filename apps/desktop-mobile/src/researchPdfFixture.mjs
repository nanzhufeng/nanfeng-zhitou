// Independent synthetic PDF writer for acceptance; never used by product code.
import {deflateSync} from 'node:zlib';
export function assemblePdf(objects){
 const chunks=[Buffer.from('%PDF-1.4\n% synthetic fixture\n')],offsets=[0];let size=chunks[0].length;
 for(const [i,body] of objects.entries()){offsets.push(size);const object=Buffer.concat([Buffer.from(`${i+1} 0 obj\n`),Buffer.isBuffer(body)?body:Buffer.from(body),Buffer.from('\nendobj\n')]);chunks.push(object);size+=object.length;}
 const xref=size;chunks.push(Buffer.from(`xref\n0 ${objects.length+1}\n0000000000 65535 f \n${offsets.slice(1).map(n=>`${String(n).padStart(10,'0')} 00000 n \n`).join('')}trailer\n<< /Size ${objects.length+1} /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`));return Buffer.concat(chunks);
}
export function pdfFixture({texts=['Synthetic PDF original','Profit & risk: isolated test only.'],compressed=true,mutate=()=>{}}={}){
 const objects=['<< /Type /Catalog /Pages 2 0 R >>',`<< /Type /Pages /Kids [${texts.map((_,i)=>`${4+i*2} 0 R`).join(' ')}] /Count ${texts.length} >>`,'<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>'];
 for(const [i,text] of texts.entries()){
  objects.push(`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> /Contents ${5+i*2} 0 R >>`);
  const bytes=Buffer.from(`BT /F1 12 Tf 72 720 Td (${text.replaceAll('\\','\\\\').replaceAll('(','\\(').replaceAll(')','\\)')}) Tj ET`),stream=compressed?deflateSync(bytes):bytes;
  objects.push(Buffer.concat([Buffer.from(`<< /Length ${stream.length}${compressed?' /Filter /FlateDecode':''} >>\nstream\n`),stream,Buffer.from('\nendstream')]));
 }
 mutate(objects);return assemblePdf(objects);
}
