// Only local identity/ledger reads use this deadline. Never time out a user
// authentication prompt or a financial write through this presentation guard.
export async function assetRestoreDeadline<T>(read: Promise<T>, until: number): Promise<T> {
 let timer: ReturnType<typeof setTimeout> | undefined;
 try {
  return await Promise.race([read,new Promise<never>((_,reject)=>{
   timer=setTimeout(()=>reject(new Error('资产打开超时，请重新打开资产。原资料未删除。')),Math.max(0,until-Date.now()));
  })]);
 } finally {if(timer!==undefined)clearTimeout(timer);}
}
