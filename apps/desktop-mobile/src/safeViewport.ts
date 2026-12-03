/** Shared bounds for overlays; native has already consumed side/bottom insets. */
export function safeViewportBounds(){
 const viewport=window.visualViewport,left=viewport?.offsetLeft??0,visualTop=viewport?.offsetTop??0,width=viewport?.width??innerWidth,bottom=visualTop+(viewport?.height??innerHeight);
 const value=parseFloat(getComputedStyle(document.querySelector('.investment-workspace.workspace-product')??document.documentElement).getPropertyValue('--workspace-safe-top'));
 const top=Math.max(visualTop,Number.isFinite(value)?Math.max(0,value):0);
 return {left,top,width,height:Math.max(0,bottom-top)};
}
