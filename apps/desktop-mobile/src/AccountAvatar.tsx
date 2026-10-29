import {useState} from 'react';
/** Only bounded, native-fetched raster bytes are accepted; never send account URLs from the WebView. */
export function AccountAvatar({name,source,owner}:{name:string;source?:string|null;owner:string}){
 const [failed,setFailed]=useState<string|null>(null);
 const key=owner+'\0'+source;
 const safe=source&&source.length<=131072&&/^data:image\/(png|jpeg|webp);base64,[A-Za-z0-9+/]+=*$/.test(source)?source:null;
 return safe&&failed!==key?<img src={safe} alt="" referrerPolicy="no-referrer" onError={()=>setFailed(key)}/>:<span className="account-avatar-fallback" aria-hidden="true">{Array.from(name.trim())[0]||'访'}</span>;
}
