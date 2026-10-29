export async function sourceFileSha256(bytes:ArrayBuffer):Promise<string>{
  if(!globalThis.crypto?.subtle)throw new Error("当前运行环境无法校验来源原文哈希");
  const digest=new Uint8Array(await globalThis.crypto.subtle.digest("SHA-256",bytes));
  return Array.from(digest,byte=>byte.toString(16).padStart(2,"0")).join("");
}
