import {useEffect,useState} from 'react';
/** Only bounded native-fetched raster bytes; no account URL requests in the WebView. */
export function isAccountAvatarSource(source:unknown):source is string{return typeof source==='string'&&source.length<=131072&&/^data:image\/(png|jpeg|webp);base64,[A-Za-z0-9+/]+=*$/.test(source);}
export function AccountAvatar({name,source,owner}:{name:string;source?:string|null;owner:string}){
 const identified=!!owner.trim()&&!!name.trim(),safe=identified&&isAccountAvatarSource(source)?source:null;
 const [ready,setReady]=useState({owner,source:safe}),[attempt,retry]=useState(0);
 useEffect(()=>{
  const resume=()=>{if(document.visibilityState==='visible')retry(v=>v+1)};
  window.addEventListener('online',resume);document.addEventListener('visibilitychange',resume);
  return()=>{window.removeEventListener('online',resume);document.removeEventListener('visibilitychange',resume)};
 },[]);
 useEffect(()=>{
  if(!identified||!safe){setReady(previous=>previous.owner===owner&&identified?previous:{owner,source:null});return;}
  let cancelled=false;const image=new window.Image();
  const loaded=()=>{if(!cancelled)setReady(previous=>previous.owner===owner&&previous.source===safe?previous:{owner,source:safe});};
  const failed=()=>{if(!cancelled)setReady(previous=>previous.owner===owner&&previous.source!==safe?previous:{owner,source:null});};
  image.src=safe;
  if(image.decode)void image.decode().then(loaded,failed);else{image.onload=loaded;image.onerror=failed;if(image.complete&&image.naturalWidth)loaded();}
  return()=>{cancelled=true;image.onload=null;image.onerror=null};
 },[owner,safe,identified,attempt]);
 const visible=identified&&ready.owner===owner?ready.source:null;
 return visible?<img src={visible} alt="" referrerPolicy="no-referrer" onError={()=>setReady(previous=>previous.owner===owner&&previous.source===visible?{owner,source:null}:previous)}/>:<span className="account-avatar-fallback" aria-hidden="true">{Array.from(name.trim())[0]||'访'}</span>;
}
