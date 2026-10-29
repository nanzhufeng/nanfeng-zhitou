/** Shared HTTPS source check; no URL is fetched or rewritten here. */
export function marketEventSourceUrl(value:string):string|null {
 if(value.length>2048||/\s|[\u0000-\u001f\u007f]/.test(value))return null;
 try{const url=new URL(value);return url.protocol==='https:'&&!url.username&&!url.password?url.href:null;}catch{return null;}
}
