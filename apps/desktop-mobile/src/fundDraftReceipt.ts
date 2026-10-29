// Equality at the saved public seam: object key order is irrelevant; arrays and
// every field remain strict. Callers explicitly select the public submitted seam
// when saved records additionally contain generated metadata.
export function sameFundDraft(actual:unknown,expected:unknown):boolean {
 if(actual===expected)return true;
 if(actual===null||expected===null||typeof actual!=="object"||typeof expected!=="object")return false;
 if(Array.isArray(expected))return Array.isArray(actual)&&actual.length===expected.length&&expected.every((value,index)=>sameFundDraft(actual[index],value));
 if(Array.isArray(actual))return false;
 if(Object.keys(actual).length!==Object.keys(expected).length)return false;
 return Object.entries(expected as Record<string,unknown>).every(([key,value])=>Object.prototype.hasOwnProperty.call(actual,key)&&sameFundDraft((actual as Record<string,unknown>)[key],value));
}
export function uniqueFundReceipt<T>(rows:T[],matches:(row:T)=>boolean):T|null {
 const found=rows.filter(matches);return found.length===1?found[0]:null;
}
